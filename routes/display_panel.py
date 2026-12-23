from pathlib import Path
import subprocess

from fastapi import APIRouter
from pydantic import BaseModel


router = APIRouter(
    prefix="/api/display",
    tags=["display-panel"],
)


def read(path):
    try:
        return Path(path).read_text().strip()
    except Exception:
        return ""


def service_active():
    result = subprocess.run(
        [
            "systemctl",
            "is-active",
            "nyx-display.service",
        ],
        capture_output=True,
        text=True,
        timeout=4,
        check=False,
    )

    return (
        result.returncode == 0
        and result.stdout.strip() == "active"
    )


def framebuffer_info():
    selected = None

    root = Path("/sys/class/graphics")

    if root.exists():
        for fb in sorted(root.glob("fb[0-9]*")):
            name = read(fb / "name")

            item = {
                "framebuffer": f"/dev/{fb.name}",
                "driver": name or "Unknown",
                "resolution": (
                    read(fb / "virtual_size")
                    .replace(",", " × ")
                    or "Unknown"
                ),
                "bpp": (
                    read(fb / "bits_per_pixel")
                    or "Unknown"
                ),
                "stride": (
                    read(fb / "stride")
                    or "Unknown"
                ),
            }

            if "ili9486" in name.lower():
                selected = item
                break

            if selected is None:
                selected = item

    return selected or {
        "framebuffer": "Not detected",
        "driver": "Not detected",
        "resolution": "Unknown",
        "bpp": "Unknown",
        "stride": "Unknown",
    }


def boot_overlay():
    for candidate in (
        Path("/boot/firmware/config.txt"),
        Path("/boot/config.txt"),
    ):
        if not candidate.exists():
            continue

        try:
            for line in candidate.read_text().splitlines():
                line = line.strip()

                if (
                    line.startswith("dtoverlay=piscreen")
                    and not line.startswith("#")
                ):
                    return line

        except Exception:
            pass

    return "Not configured"


@router.get("/info")
def display_info():
    fb = framebuffer_info()

    driver = fb["driver"]

    if "ili9486" in driver.lower():
        panel = '3.5" SPI TFT · ILI9486'
        transport = "SPI / GPIO"
    else:
        panel = "Linux framebuffer display"
        transport = "Framebuffer"

    return {
        "active": service_active(),
        "panel": panel,
        "transport": transport,
        "overlay": boot_overlay(),
        **fb,
    }


class DisplayAction(BaseModel):
    action: str


@router.post("/control")
def display_control(
    request: DisplayAction,
):
    if request.action not in {
        "start",
        "stop",
        "restart",
    }:
        return {
            "ok": False,
            "error": "Unsupported action",
        }

    result = subprocess.run(
        [
            "sudo",
            "-n",
            "/usr/local/sbin/nyx-display-control",
            request.action,
        ],
        capture_output=True,
        text=True,
        timeout=12,
        check=False,
    )

    return {
        "ok": result.returncode == 0,
        "action": request.action,
        "output": result.stdout.strip(),
        "error": result.stderr.strip(),
    }
