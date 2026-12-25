import json
import socket
import subprocess
import time
from pathlib import Path
from urllib.parse import urlparse

import psutil

from fastapi import FastAPI, BackgroundTasks, HTTPException, Request
from fastapi.staticfiles import StaticFiles
from routes.bluetooth import router as bluetooth_router
from routes.terminal import router as terminal_router
from routes.webmgmt import router as webmgmt_router
from routes.display_panel import router as display_panel_router
from fastapi.responses import HTMLResponse, JSONResponse
from pydantic import BaseModel


app = FastAPI(title="NYX Manager")


@app.middleware("http")
async def reject_cross_site_writes(request: Request, call_next):
    if request.method.upper() in {"POST", "PUT", "PATCH", "DELETE"}:
        host = request.headers.get("host", "")
        origin = request.headers.get("origin")
        referer = request.headers.get("referer")
        fetch_site = request.headers.get("sec-fetch-site")

        if fetch_site in {"cross-site", "same-site"}:
            return JSONResponse(
                status_code=403,
                content={"detail": "Cross-site request rejected"},
            )

        source = origin or referer
        if source and urlparse(source).netloc != host:
            return JSONResponse(
                status_code=403,
                content={"detail": "Cross-site request rejected"},
            )

    return await call_next(request)


BASE_DIR = Path(__file__).resolve().parent

app.mount(
    "/static",
    StaticFiles(directory=BASE_DIR / "static"),
    name="static",
)

app.include_router(bluetooth_router)
app.include_router(terminal_router)
app.include_router(webmgmt_router)
app.include_router(display_panel_router)

SCAN_CACHE = Path("/var/lib/nyx-manager/wifi-scan.json")
AP_CONNECTION = "nyx-setup"


# ============================================================
# Helpers
# ============================================================

def cmd(args, timeout=10):
    try:
        return subprocess.check_output(
            args,
            text=True,
            stderr=subprocess.DEVNULL,
            timeout=timeout,
        ).strip()
    except Exception:
        return ""


def connection_name():
    return cmd([
        "nmcli",
        "-g",
        "GENERAL.CONNECTION",
        "device",
        "show",
        "wlan0",
    ])


def recovery_mode():
    return connection_name() == AP_CONNECTION


def ipv4():
    return cmd([
        "bash",
        "-c",
        "ip -4 -o addr show wlan0 | awk '{print $4}' | cut -d/ -f1",
    ]) or "Not connected"


def cpu_temp():
    try:
        value = Path(
            "/sys/class/thermal/thermal_zone0/temp"
        ).read_text().strip()

        return round(int(value) / 1000, 1)

    except Exception:
        return None


def uptime_text():
    total = int(time.time() - psutil.boot_time())

    days, total = divmod(total, 86400)
    hours, total = divmod(total, 3600)
    minutes, _ = divmod(total, 60)

    if days:
        return f"{days}d {hours}h {minutes}m"

    return f"{hours}h {minutes}m"


def cached_networks():
    try:
        data = json.loads(SCAN_CACHE.read_text())

        if isinstance(data, list):
            return [
                {
                    "ssid": item["ssid"],
                    "signal": item.get("signal_percent", 0),
                    "security": item.get("security") or "Open",
                    "active": False,
                }
                for item in data
            ]

    except Exception:
        pass

    return []


# ============================================================
# API
# ============================================================

@app.get("/api/status")
def api_status():

    memory = psutil.virtual_memory()
    disk = psutil.disk_usage("/")

    bt = cmd(["bluetoothctl", "show"])

    conn = connection_name()

    return {
        "hostname": socket.gethostname(),
        "ip": ipv4(),
        "connection": conn or "Not connected",
        "recovery": conn == AP_CONNECTION,
        "ssh": (
            cmd(["systemctl", "is-active", "sshd"]) == "active"
            or cmd(["systemctl", "is-active", "ssh"]) == "active"
        ),
        "bluetooth": "Powered: yes" in bt,
        "cpu": round(psutil.cpu_percent(interval=0.05), 1),
        "temperature": cpu_temp(),
        "memory": round(memory.percent, 1),
        "memory_used": round(memory.used / 1024**3, 2),
        "memory_total": round(memory.total / 1024**3, 2),
        "disk": round(disk.percent, 1),
        "disk_free": round(disk.free / 1024**3, 1),
        "uptime": uptime_text(),
    }


@app.get("/api/wifi")
def api_wifi():

    # In Recovery AP mode we use the scan cached before
    # wlan0 was converted into an access point.
    if recovery_mode():
        return {
            "source": "cache",
            "networks": cached_networks(),
        }

    output = cmd([
        "nmcli",
        "-t",
        "--escape",
        "no",
        "-f",
        "IN-USE,SSID,SIGNAL,SECURITY",
        "device",
        "wifi",
        "list",
        "ifname",
        "wlan0",
    ])

    networks = {}

    for line in output.splitlines():

        parts = line.split(":", 3)

        if len(parts) != 4:
            continue

        active, ssid, signal, security = parts

        if not ssid or ssid == "--":
            continue

        try:
            strength = int(signal)
        except ValueError:
            strength = 0

        item = {
            "ssid": ssid,
            "signal": strength,
            "security": security or "Open",
            "active": active == "*",
        }

        old = networks.get(ssid)

        if old is None or strength > old["signal"]:
            networks[ssid] = item

        if active == "*" and ssid in networks:
            networks[ssid]["active"] = True

    return {
        "source": "networkmanager",
        "networks": sorted(
            networks.values(),
            key=lambda x: (
                not x.get("active", False),
                -x.get("signal", 0),
            ),
        ),
    }


@app.post("/api/wifi/rescan")
def api_rescan():

    if recovery_mode():
        return {
            "ok": False,
            "message": "Scanning is unavailable while NYX Setup AP is active.",
        }

    try:
        result = subprocess.run(
            [
                "sudo",
                "/usr/local/sbin/nyx-wifi-scan",
            ],
            timeout=20,
            check=False,
            capture_output=True,
            text=True,
        )

        return {
            "ok": result.returncode == 0,
            "message": (
                ""
                if result.returncode == 0
                else result.stderr.strip() or "Wi-Fi scan failed"
            ),
        }

    except Exception as exc:
        return {
            "ok": False,
            "message": str(exc),
        }


class WifiConnect(BaseModel):
    ssid: str
    password: str = ""
    hidden: bool = False


def start_wifi_connection(ssid, password, hidden):

    # Give the browser enough time to receive our response
    # before wlan0 stops being the NYX Setup AP.
    time.sleep(3)

    try:
        subprocess.run(
            [
                "sudo",
                "-n",
                "/usr/local/sbin/nyx-wifi-connect",
            ],
            # By stdin: arguments end up in the process list and sudo's log.
            input=json.dumps({
                "ssid": ssid,
                "password": password,
                "hidden": hidden,
            }),
            text=True,
            timeout=180,
            check=False,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )

    except Exception:
        pass


@app.post("/api/wifi/connect")
def api_connect(
    req: WifiConnect,
    background_tasks: BackgroundTasks,
):

    # Until authentication is added, provisioning is only
    # allowed while we're actually inside Recovery Mode.
    if not recovery_mode():
        raise HTTPException(
            status_code=403,
            detail="WiFi provisioning is only available in NYX Setup mode.",
        )

    ssid = req.ssid.strip()

    if not ssid:
        raise HTTPException(
            status_code=400,
            detail="SSID is required.",
        )

    if len(ssid.encode("utf-8")) > 32:
        raise HTTPException(
            status_code=400,
            detail="SSID is too long.",
        )

    if req.password and not 8 <= len(req.password) <= 64:
        raise HTTPException(
            status_code=400,
            detail="A Wi-Fi password has at least 8 characters.",
        )

    background_tasks.add_task(
        start_wifi_connection,
        ssid,
        req.password,
        req.hidden,
    )

    return {
        "ok": True,
        "ssid": ssid,
    }



@app.get("/api/system-details")
def api_system_details():
    def read_file(path):
        try:
            return Path(path).read_text().strip()
        except Exception:
            return ""

    cpu_model = ""

    try:
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.lower().startswith("model name"):
                cpu_model = line.split(":", 1)[1].strip()
                break
            if line.lower().startswith("model"):
                cpu_model = line.split(":", 1)[1].strip()
    except Exception:
        pass

    load1, load5, load15 = psutil.getloadavg()

    return {
        "hostname": socket.gethostname(),
        "kernel": cmd(["uname", "-r"]),
        "architecture": cmd(["uname", "-m"]),
        "os": cmd(["bash", "-c", ". /etc/os-release && echo $PRETTY_NAME"]),
        "cpu_model": cpu_model or "Raspberry Pi",
        "cpu_count": psutil.cpu_count(logical=True),
        "load": {
            "1m": round(load1, 2),
            "5m": round(load5, 2),
            "15m": round(load15, 2),
        },
        "uptime": uptime_text(),
    }


@app.get("/api/network-details")
def api_network_details():

    ssid = cmd([
        "iwgetid",
        "-r",
    ])

    link = cmd([
        "iw",
        "dev",
        "wlan0",
        "link",
    ])

    signal = ""
    freq = ""
    bitrate = ""

    for line in link.splitlines():
        line = line.strip()

        if line.startswith("signal:"):
            signal = line.replace("signal:", "").strip()

        elif line.startswith("freq:"):
            freq = line.replace("freq:", "").strip()

        elif line.startswith("tx bitrate:"):
            bitrate = line.replace("tx bitrate:", "").strip()

    gateway = cmd([
        "bash",
        "-c",
        "ip route | awk '/default/ {print $3; exit}'",
    ])

    dns = cmd([
        "bash",
        "-c",
        "resolvectl dns wlan0 2>/dev/null | sed 's/^.*: //'",
    ])

    mac = cmd([
        "cat",
        "/sys/class/net/wlan0/address",
    ])

    channel = cmd([
        "bash",
        "-c",
        "iw dev wlan0 info | awk '/channel/ {print $2; exit}'",
    ])

    return {
        "interface": "wlan0",
        "ssid": ssid or "Not connected",
        "ip": ipv4(),
        "gateway": gateway or "Unknown",
        "dns": dns or "Unknown",
        "mac": mac or "Unknown",
        "signal": signal or "Unknown",
        "frequency": freq or "Unknown",
        "channel": channel or "Unknown",
        "bitrate": bitrate or "Unknown",
        "connection": connection_name() or "Not connected",
        "recovery": recovery_mode(),
    }


@app.get("/api/services")
def api_services():

    names = [
        "ssh",
        "nginx",
        "NetworkManager",
        "bluetooth",
        "nyx-manager",
        "nyx-wifi-watchdog",
    ]

    result = {}

    for name in names:

        state = cmd([
            "systemctl",
            "is-active",
            name,
        ])

        result[name] = state or "unknown"

    return result


@app.get("/api/bluetooth/details")
def api_bluetooth_details():

    controller = cmd([
        "bluetoothctl",
        "show",
    ])

    devices_output = cmd([
        "bluetoothctl",
        "devices",
    ])

    devices = []

    for line in devices_output.splitlines():

        if not line.startswith("Device "):
            continue

        parts = line.split(" ", 2)

        if len(parts) < 3:
            continue

        mac = parts[1]
        name = parts[2]

        info = cmd([
            "bluetoothctl",
            "info",
            mac,
        ])

        devices.append({
            "mac": mac,
            "name": name,
            "paired": "Paired: yes" in info,
            "trusted": "Trusted: yes" in info,
            "connected": "Connected: yes" in info,
        })

    return {
        "powered": "Powered: yes" in controller,
        "pairable": "Pairable: yes" in controller,
        "discoverable": "Discoverable: yes" in controller,
        "devices": devices,
    }


# ============================================================
# Pages
# ============================================================

@app.get("/", response_class=HTMLResponse)
def dashboard():
    return DASHBOARD_HTML


@app.get("/setup", response_class=HTMLResponse)
def setup():
    return SETUP_HTML


# ============================================================
# Dashboard UI
# ============================================================

DASHBOARD_HTML = (BASE_DIR / "templates" / "index.html").read_text()


# ============================================================
# Captive Setup UI
# ============================================================

SETUP_HTML = (BASE_DIR / "templates" / "setup.html").read_text()
