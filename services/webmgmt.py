import json
import os
import re
import shutil
import socket
import subprocess
import time
from pathlib import Path

import psutil


def run(args, timeout=6, input_text=None):
    try:
        result = subprocess.run(
            args,
            input=input_text,
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )

        return (
            result.returncode,
            result.stdout.strip(),
            result.stderr.strip(),
        )

    except Exception as exc:
        return 1, "", str(exc)


def read(path):
    try:
        return Path(path).read_text().strip()
    except Exception:
        return ""


def service_active(name):
    code, output, _ = run(
        ["systemctl", "is-active", name]
    )

    return code == 0 and output == "active"


def uptime_human():
    seconds = int(time.monotonic())

    days, seconds = divmod(seconds, 86400)
    hours, seconds = divmod(seconds, 3600)
    minutes, _ = divmod(seconds, 60)

    if days:
        return f"{days}d {hours}h"

    if hours:
        return f"{hours}h {minutes}m"

    return f"{minutes}m"


def os_info():
    values = {}

    try:
        for line in Path("/etc/os-release").read_text().splitlines():
            if "=" not in line:
                continue

            key, value = line.split("=", 1)
            values[key] = value.strip().strip('"')

    except Exception:
        pass

    return {
        "name": values.get("PRETTY_NAME", "Linux"),
        "version": values.get("VERSION_ID", ""),
        "kernel": os.uname().release,
    }


def channel_from_frequency(freq):
    if not freq:
        return None

    try:
        freq = int(float(freq))
    except Exception:
        return None

    if freq == 2484:
        return 14

    if 2412 <= freq <= 2472:
        return (freq - 2407) // 5

    if 5000 <= freq <= 5895:
        return (freq - 5000) // 5

    if 5955 <= freq <= 7115:
        return (freq - 5950) // 5

    return None


def network_status():
    interface = "wlan0"

    _, iw, _ = run(
        ["iw", "dev", interface, "link"]
    )

    connected = (
        bool(iw)
        and "Not connected" not in iw
    )

    ssid = ""
    signal = None
    frequency = None
    bitrate = ""

    for raw in iw.splitlines():
        line = raw.strip()

        if line.startswith("SSID:"):
            ssid = line.split(":", 1)[1].strip()

        elif line.startswith("signal:"):
            match = re.search(r"(-?\d+(?:\.\d+)?)", line)
            if match:
                signal = float(match.group(1))

        elif line.startswith("freq:"):
            match = re.search(r"(\d+)", line)
            if match:
                frequency = int(match.group(1))

        elif "bitrate:" in line:
            bitrate = line.split("bitrate:", 1)[1].strip()

    _, ip_out, _ = run(
        [
            "ip", "-4", "-o",
            "addr", "show", "dev", interface,
        ]
    )

    ipv4 = ""

    for line in ip_out.splitlines():
        parts = line.split()

        if "inet" in parts:
            try:
                ipv4 = parts[
                    parts.index("inet") + 1
                ].split("/")[0]
                break
            except Exception:
                pass

    _, route, _ = run(
        [
            "ip", "route", "show",
            "default", "dev", interface,
        ]
    )

    gateway = ""

    match = re.search(r"\bvia\s+(\S+)", route)
    if match:
        gateway = match.group(1)

    dns = []

    _, resolvectl, _ = run(
        ["resolvectl", "dns", interface]
    )

    if ":" in resolvectl:
        values = resolvectl.split(":", 1)[1].strip().split()
        dns.extend(values)

    if not dns:
        try:
            for line in Path("/etc/resolv.conf").read_text().splitlines():
                if line.startswith("nameserver "):
                    dns.append(line.split()[1])
        except Exception:
            pass

    mac = read(
        f"/sys/class/net/{interface}/address"
    )

    percent = None

    if signal is not None:
        percent = round(
            max(
                0,
                min(
                    100,
                    2 * (signal + 100),
                ),
            )
        )

    return {
        "connected": connected,
        "interface": interface,
        "ssid": ssid or "Disconnected",
        "ipv4": ipv4 or "No IP",
        "gateway": gateway or "Unknown",
        "dns": ", ".join(dns) if dns else "Unknown",
        "mac": mac or "Unknown",
        "signal_dbm": signal,
        "signal_percent": percent,
        "frequency_mhz": frequency,
        "channel": channel_from_frequency(frequency),
        "bitrate": bitrate or "Unknown",
    }


def bluetooth_status():
    _, show, _ = run(
        ["bluetoothctl", "show"]
    )

    powered = "Powered: yes" in show

    _, paired, _ = run(
        ["bluetoothctl", "devices", "Paired"]
    )

    _, connected, _ = run(
        ["bluetoothctl", "devices", "Connected"]
    )

    def names(output):
        found = []

        for line in output.splitlines():
            if not line.startswith("Device "):
                continue

            parts = line.split(" ", 2)

            if len(parts) == 3:
                name = (
                    parts[2]
                    .replace(" 5.0 KB", "")
                    .replace(" 3.0 KB", "")
                )

                found.append(name)

        return found

    paired_names = names(paired)
    connected_names = names(connected)

    return {
        "powered": powered,
        "paired_count": len(paired_names),
        "connected_count": len(connected_names),
        "paired_names": paired_names,
        "connected_names": connected_names,
    }


def display_status():
    found = None

    for fb in sorted(
        Path("/sys/class/graphics").glob("fb[0-9]*")
    ):
        name = read(fb / "name")

        if not name:
            continue

        if "ili9486" in name.lower():
            found = {
                "name": name,
                "resolution": (
                    read(fb / "virtual_size")
                    .replace(",", " × ")
                ),
                "bpp": read(fb / "bits_per_pixel"),
                "framebuffer": f"/dev/{fb.name}",
            }
            break

    return {
        "active": service_active("nyx-display.service"),
        "found": found is not None,
        **(
            found
            or {
                "name": "Not detected",
                "resolution": "—",
                "bpp": "",
                "framebuffer": "—",
            }
        ),
    }


def recovery_status():
    env = {}

    try:
        for line in Path(
            "/etc/nyx-manager/setup.env"
        ).read_text().splitlines():

            if "=" not in line:
                continue

            key, value = line.split("=", 1)
            env[key.strip()] = value.strip().strip('"')

    except Exception:
        pass

    _, active_connections, _ = run(
        [
            "nmcli", "-t",
            "-f", "NAME",
            "connection", "show", "--active",
        ]
    )

    active = (
        "nyx-setup"
        in active_connections.splitlines()
    )

    return {
        "ready": service_active(
            "nyx-wifi-watchdog.service"
        ),
        "active": active,
        "ssid": env.get(
            "SETUP_SSID",
            "NYX Setup",
        ),
        "ip": env.get(
            "SETUP_IP",
            "10.42.0.1",
        ),
    }


def overview():
    net = network_status()
    bt = bluetooth_status()
    display = display_status()
    recovery = recovery_status()
    osi = os_info()

    memory = psutil.virtual_memory()
    disk = shutil.disk_usage("/")

    try:
        temperature = (
            int(
                read(
                    "/sys/class/thermal/"
                    "thermal_zone0/temp"
                )
            )
            / 1000
        )
    except Exception:
        temperature = None

    cpu = psutil.cpu_percent(
        interval=0.10
    )

    model = read(
        "/proc/device-tree/model"
    ).replace("\x00", "")

    hostname = socket.gethostname()

    return {
        "device": {
            "hostname": hostname,
            "display_name": (
                "Nyx-Pi"
                if hostname.lower() == "nyx-pi"
                else hostname
            ),
            "model": model or "Raspberry Pi",
            "uptime": uptime_human(),
        },

        "system": {
            "temperature_c": (
                round(temperature, 1)
                if temperature is not None
                else None
            ),
            "cpu_percent": round(cpu),
            "ram_used_gb": round(
                (memory.total - memory.available)
                / 1024**3,
                1,
            ),
            "ram_total_gb": round(
                memory.total / 1024**3,
                1,
            ),
            "ram_percent": round(
                memory.percent
            ),
            "disk_used_gb": round(
                disk.used / 1024**3,
                1,
            ),
            "disk_total_gb": round(
                disk.total / 1024**3,
                1,
            ),
            "disk_percent": round(
                disk.used / disk.total * 100
            ),
            "load": round(
                os.getloadavg()[0],
                2,
            ),
            **osi,
        },

        "network": net,
        "bluetooth": bt,
        "display": display,
        "recovery": recovery,

        "services": {
            "ssh": (
                service_active("sshd")
                or service_active("ssh")
            ),
            "manager": service_active(
                "nyx-manager.service"
            ),
            "display": display["active"],
            "recovery": recovery["ready"],
        },
    }


def live_scan():
    payload = json.dumps({
        "action": "scan"
    })

    code, output, error = run(
        [
            "sudo",
            "-n",
            "/usr/local/sbin/"
            "nyx-network-live",
        ],
        timeout=25,
        input_text=payload,
    )

    if code != 0:
        return {
            "ok": False,
            "error": error or output,
            "networks": [],
        }

    try:
        return json.loads(output)
    except Exception:
        return {
            "ok": False,
            "error": "Invalid scan response",
            "networks": [],
        }


def connect_wifi(ssid, password=None):
    payload = json.dumps({
        "action": "connect",
        "ssid": ssid,
        "password": password or "",
    })

    code, output, error = run(
        [
            "sudo",
            "-n",
            "/usr/local/sbin/"
            "nyx-network-live",
        ],
        timeout=30,
        input_text=payload,
    )

    if code != 0:
        return {
            "ok": False,
            "error": error or output,
        }

    try:
        return json.loads(output)

    except Exception:
        return {
            "ok": False,
            "error": "Invalid connection response",
        }
