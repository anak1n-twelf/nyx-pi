import json
#!/usr/bin/env python3

import socket
import subprocess
import time
from pathlib import Path

import qrcode
from PIL import Image, ImageDraw, ImageFont, ImageFilter


REFRESH_SECONDS = 3

BG = (237, 239, 243)
CARD = (249, 250, 252)
TEXT = (26, 30, 36)
MUTED = (105, 114, 127)
BORDER = (211, 217, 224)

GREEN = (18, 168, 131)
BLUE = (60, 118, 220)
PURPLE = (139, 98, 206)
ORANGE = (220, 148, 40)
ROSE = (211, 84, 126)


def run(args, timeout=4):
    try:
        result = subprocess.run(
            args,
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )
        return result.stdout.strip()
    except Exception:
        return ""


def read(path):
    try:
        return Path(path).read_text().strip()
    except Exception:
        return ""


def find_lcd():
    for sysfb in sorted(Path("/sys/class/graphics").glob("fb[0-9]*")):
        name = read(sysfb / "name")

        if "ili9486" not in name.lower():
            continue

        number = sysfb.name[2:]
        device = Path(f"/dev/fb{number}")

        if not device.exists():
            continue

        width, height = map(
            int,
            read(sysfb / "virtual_size").split(","),
        )

        return {
            "device": device,
            "name": name,
            "width": width,
            "height": height,
            "bpp": int(read(sysfb / "bits_per_pixel")),
            "stride": int(read(sysfb / "stride")),
        }

    raise RuntimeError("ILI9486 DRM framebuffer not found")


def get_ip():
    output = run([
        "ip", "-4", "-o",
        "addr", "show", "dev", "wlan0"
    ])

    for line in output.splitlines():
        parts = line.split()

        if "inet" in parts:
            try:
                return parts[parts.index("inet") + 1].split("/")[0]
            except Exception:
                pass

    return "No IP"


def get_wifi():
    output = run([
        "iw", "dev", "wlan0", "link"
    ])

    ssid = "Disconnected"
    signal = "—"

    for line in output.splitlines():
        line = line.strip()

        if line.startswith("SSID:"):
            ssid = line.split(":", 1)[1].strip()

        elif line.startswith("signal:"):
            signal = line.split(":", 1)[1].strip()

    return ssid, signal


def get_temperature():
    try:
        value = int(
            read("/sys/class/thermal/thermal_zone0/temp")
        )
        return f"{value / 1000:.0f}°C"
    except Exception:
        return "—"


def get_memory():
    try:
        values = {}

        for line in Path("/proc/meminfo").read_text().splitlines():
            if ":" not in line:
                continue

            key, value = line.split(":", 1)
            values[key] = int(value.strip().split()[0])

        used = values["MemTotal"] - values["MemAvailable"]
        pct = used / values["MemTotal"] * 100

        return f"{pct:.0f}%"

    except Exception:
        return "—"


def service_active(name):
    return run([
        "systemctl", "is-active", name
    ]) == "active"


def get_bluetooth():
    output = run([
        "bluetoothctl", "devices", "Connected"
    ], timeout=5)

    names = []

    for line in output.splitlines():
        if not line.startswith("Device "):
            continue

        parts = line.split(" ", 2)

        if len(parts) == 3:
            name = parts[2]
            name = name.replace(" 5.0 KB", "")
            name = name.replace(" 3.0 KB", "")
            names.append(name)

    if not names:
        return "Ready"

    if len(names) > 1:
        return f"{len(names)} devices"

    name = names[0]

    if len(name) > 11:
        name = name[:10] + "…"

    return name


def get_recovery():
    output = run([
        "nmcli", "-t", "-f", "NAME",
        "connection", "show", "--active"
    ])

    if "nyx-setup" in output.splitlines():
        return "ACTIVE"

    if service_active("nyx-wifi-watchdog"):
        return "Ready"

    return "Off"


FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")


def font(filename, size):
    path = FONT_DIR / filename

    if not path.exists():
        raise FileNotFoundError(
            f"Missing NYX font: {path}"
        )

    return ImageFont.truetype(
        str(path),
        size,
    )


def fit_font(value, max_size, min_size, max_width):
    """
    Return the largest real TrueType font that fits.
    """

    for size in range(max_size, min_size - 1, -1):

        candidate = font(
            "DejaVuSans-Bold.ttf",
            size,
        )

        box = candidate.getbbox(value)
        width = box[2] - box[0]

        if width <= max_width:
            return candidate

    return font(
        "DejaVuSans-Bold.ttf",
        min_size,
    )


F_BRAND = font("DejaVuSans-Bold.ttf", 28)
F_IP = font("DejaVuSansMono-Bold.ttf", 52)
F_HOST = font("DejaVuSans-Bold.ttf", 30)
F_TITLE = font("DejaVuSans-Bold.ttf", 20)
F_ONLINE = font("DejaVuSans-Bold.ttf", 15)
F_VALUE = font("DejaVuSans-Bold.ttf", 20)
F_LABEL = font("DejaVuSans-Bold.ttf", 13)
F_SMALL = font("DejaVuSans.ttf", 13)
F_MONO = font("DejaVuSansMono.ttf", 11)


def card(draw, x, y, w, h, title, value, accent):
    draw.rounded_rectangle(
        (x, y, x + w, y + h),
        radius=11,
        fill=CARD,
        outline=BORDER,
        width=1,
    )

    draw.rounded_rectangle(
        (x, y, x + w, y + 4),
        radius=2,
        fill=accent,
    )

    draw.text(
        (x + 12, y + 10),
        title.upper(),
        font=F_LABEL,
        fill=MUTED,
    )

    draw.text(
        (x + 12, y + 33),
        value,
        font=F_VALUE,
        fill=TEXT,
    )

def make_qr(value):
    qr = qrcode.QRCode(
        box_size=3,
        border=1,
    )

    qr.add_data(value)
    qr.make(fit=True)

    return qr.make_image(
        fill_color=TEXT,
        back_color=CARD,
    ).convert("RGB")




def get_recovery_display_info():
    """
    Recovery credentials are returned only while the
    nyx-setup NetworkManager profile is actually active.
    """

    try:

        result = subprocess.run(
            [
                "sudo",
                "-n",
                "/usr/local/sbin/"
                "nyx-recovery-display-info",
            ],
            capture_output=True,
            text=True,
            timeout=5,
            check=False,
        )

        if result.returncode != 0:
            return {
                "active": False,
                "ssid": "",
                "password": "",
                "ip": "",
            }


        payload = json.loads(
            result.stdout
        )


        return {
            "active":
                bool(
                    payload.get(
                        "active"
                    )
                ),

            "ssid":
                str(
                    payload.get(
                        "ssid",
                        ""
                    )
                ),

            "password":
                str(
                    payload.get(
                        "password",
                        ""
                    )
                ),

            "ip":
                str(
                    payload.get(
                        "ip",
                        ""
                    )
                ),
        }


    except Exception:

        return {
            "active": False,
            "ssid": "",
            "password": "",
            "ip": "",
        }


def render(width, height):

    # ========================================================
    # Fonts — tuned for a real 3.5" / 480x320 panel
    # ========================================================

    f_brand = font(
        "DejaVuSans-Bold.ttf",
        20,
    )

    f_online = font(
        "DejaVuSans-Bold.ttf",
        12,
    )

    f_ip = font(
        "DejaVuSans-Bold.ttf",
        27,
    )

    f_wifi = font(
        "DejaVuSans-Bold.ttf",
        14,
    )

    f_meta = font(
        "DejaVuSans.ttf",
        11,
    )

    f_label = font(
        "DejaVuSans-Bold.ttf",
        11,
    )

    f_value = font(
        "DejaVuSans-Bold.ttf",
        17,
    )

    f_footer = font(
        "DejaVuSans.ttf",
        10,
    )


    # ========================================================
    # Glass background
    # ========================================================

    image = Image.new(
        "RGBA",
        (width, height),
        (233,236,241,255),
    )


    blobs = Image.new(
        "RGBA",
        (width, height),
        (0,0,0,0),
    )

    bd = ImageDraw.Draw(blobs)


    bd.ellipse(
        (-120,-100,235,190),
        fill=(10,132,255,92),
    )

    bd.ellipse(
        (300,-100,620,175),
        fill=(94,92,230,74),
    )

    bd.ellipse(
        (-110,215,230,470),
        fill=(255,149,0,54),
    )

    bd.ellipse(
        (310,205,650,470),
        fill=(48,209,88,58),
    )


    blobs = blobs.filter(
        ImageFilter.GaussianBlur(36)
    )

    image = Image.alpha_composite(
        image,
        blobs,
    )


    draw = ImageDraw.Draw(image)


    def glass_box(
        xy,
        radius=17,
        fill=(255,255,255,112),
    ):

        layer = Image.new(
            "RGBA",
            image.size,
            (0,0,0,0),
        )

        ld = ImageDraw.Draw(layer)

        ld.rounded_rectangle(
            xy,
            radius=radius,
            fill=fill,
            outline=(255,255,255,185),
            width=1,
        )

        x1, y1, x2, y2 = xy

        ld.line(
            (
                x1 + radius,
                y1 + 1,
                x2 - radius,
                y1 + 1,
            ),
            fill=(255,255,255,205),
            width=1,
        )

        image.alpha_composite(layer)


    # ========================================================
    # Live values
    # ========================================================

    ip = get_ip()

    ssid, signal = get_wifi()

    online = (
        bool(ip)
        and ip != "No IP"
    )


    bt_value = str(
        get_bluetooth()
    )

    if len(bt_value) > 15:
        bt_value = (
            bt_value[:14]
            + "…"
        )


    # ========================================================
    # CARD 1
    # Device + Network + QR
    # ========================================================

    glass_box(
        (8, 8, 472, 145),
        radius=18,
    )


    # Logo
    draw.rounded_rectangle(
        (17,17,53,53),
        radius=10,
        fill=(10,132,255,255),
    )


    # Chip square
    draw.rounded_rectangle(
        (27,27,43,43),
        radius=2,
        outline=(255,255,255,255),
        width=2,
    )


    for x in (30,40):

        draw.line(
            (x,23,x,27),
            fill=(255,255,255,255),
            width=2,
        )

        draw.line(
            (x,43,x,47),
            fill=(255,255,255,255),
            width=2,
        )


    for y in (30,40):

        draw.line(
            (23,y,27,y),
            fill=(255,255,255,255),
            width=2,
        )

        draw.line(
            (43,y,47,y),
            fill=(255,255,255,255),
            width=2,
        )


    draw.text(
        (64,23),
        "Nyx-Pi",
        font=f_brand,
        fill=(16,17,20,255),
    )


    # ONLINE
    if online:

        dot_color = (
            48,209,88,255
        )

        online_color = (
            29,138,70,255
        )

        state_text = "ONLINE"

    else:

        dot_color = (
            135,136,142,255
        )

        online_color = (
            85,86,92,255
        )

        state_text = "OFFLINE"


    draw.ellipse(
        (379,29,388,38),
        fill=dot_color,
    )


    draw.text(
        (396,24),
        state_text,
        font=f_online,
        fill=online_color,
    )


    # IP
    draw.text(
        (18,68),
        ip,
        font=f_ip,
        fill=(16,17,20,255),
    )


    # Wi-Fi under IP
    display_ssid = str(ssid)

    if len(display_ssid) > 21:
        display_ssid = (
            display_ssid[:20]
            + "…"
        )


    draw.text(
        (20,106),
        display_ssid,
        font=f_wifi,
        fill=(29,29,31,255),
    )


    draw.text(
        (20,126),
        f"Wi-Fi · {signal}",
        font=f_meta,
        fill=(85,86,92,255),
    )


    # QR
    if online:

        qr = make_qr(
            f"http://{ip}"
        )

        qr = qr.resize(
            (65,65),
            Image.Resampling.NEAREST,
        )


        draw.rounded_rectangle(
            (394,66,465,137),
            radius=10,
            fill=(255,255,255,230),
        )


        image.paste(
            qr,
            (397,69),
        )


    # ========================================================
    # CARD 2
    # ONE card containing all 4 services
    # ========================================================

    glass_box(
        (8,153,472,286),
        radius=18,
    )


    # Internal dividers
    draw.line(
        (240,164,240,275),
        fill=(255,255,255,145),
        width=1,
    )


    draw.line(
        (19,220,461,220),
        fill=(255,255,255,145),
        width=1,
    )


    def service_cell(
        x,
        y,
        label,
        value,
        accent,
    ):

        # tiny category bar
        draw.rounded_rectangle(
            (
                x,
                y + 3,
                x + 5,
                y + 43,
            ),
            radius=2,
            fill=accent,
        )


        draw.text(
            (x + 15,y),
            label,
            font=f_label,
            fill=(85,86,92,255),
        )


        value = str(value)

        if len(value) > 16:
            value = (
                value[:15]
                + "…"
            )


        draw.text(
            (x + 15,y + 20),
            value,
            font=f_value,
            fill=(16,17,20,255),
        )


    service_cell(
        21,
        168,
        "SSH",
        (
            "Ready"
            if service_active("ssh")
            else "Offline"
        ),
        (10,132,255,255),
    )


    service_cell(
        254,
        168,
        "BLUETOOTH",
        bt_value,
        (94,92,230,255),
    )


    service_cell(
        21,
        228,
        "TEMP",
        get_temperature(),
        (255,149,0,255),
    )


    service_cell(
        254,
        228,
        "MEMORY",
        get_memory(),
        (48,176,199,255),
    )


    # ========================================================
    # FOOTER / RECOVERY CREDENTIALS
    # ========================================================

    recovery_info = (
        get_recovery_display_info()
    )


    if recovery_info["active"]:

        # Recovery becomes the most important information
        # on the appliance whenever the normal network is lost.

        draw.rounded_rectangle(
            (8, 290, 472, 318),
            radius=9,
            fill=(255,149,0,48),
            outline=(255,255,255,155),
            width=1,
        )


        recovery_font = font(
            "DejaVuSans-Bold.ttf",
            10,
        )

        recovery_value_font = font(
            "DejaVuSans-Bold.ttf",
            11,
        )


        # Row 1
        draw.text(
            (15, 292),
            "RECOVERY",
            font=recovery_font,
            fill=(184,100,0,255),
        )


        ssid = (
            recovery_info["ssid"]
            or "NYX-SETUP"
        )


        if len(ssid) > 22:
            ssid = (
                ssid[:21]
                + "…"
            )


        draw.text(
            (82, 291),
            ssid,
            font=recovery_value_font,
            fill=(16,17,20,255),
        )


        recovery_ip = (
            recovery_info["ip"]
            or "10.42.0.1"
        )


        ip_box = draw.textbbox(
            (0,0),
            recovery_ip,
            font=recovery_font,
        )

        ip_width = (
            ip_box[2]
            - ip_box[0]
        )


        draw.text(
            (
                width
                - 15
                - ip_width,
                292,
            ),
            recovery_ip,
            font=recovery_font,
            fill=(85,86,92,255),
        )


        # Row 2
        draw.text(
            (15, 305),
            "PASS",
            font=recovery_font,
            fill=(184,100,0,255),
        )


        password = (
            recovery_info["password"]
            or "Not configured"
        )


        if len(password) > 27:
            password = (
                password[:26]
                + "…"
            )


        draw.text(
            (52, 304),
            password,
            font=recovery_value_font,
            fill=(16,17,20,255),
        )


    else:

        # Normal unobtrusive footer.

        recovery = str(
            get_recovery()
        )


        draw.text(
            (15,300),
            f"Recovery {recovery}",
            font=f_footer,
            fill=(85,86,92,255),
        )


        clock = time.strftime(
            "%H:%M"
        )


        box = draw.textbbox(
            (0,0),
            clock,
            font=f_footer,
        )


        clock_width = (
            box[2]
            - box[0]
        )


        draw.text(
            (
                width
                - 15
                - clock_width,
                300,
            ),
            clock,
            font=f_footer,
            fill=(85,86,92,255),
        )


    return image.convert("RGB")

def rgb565_bytes(image, stride):
    image = image.convert("RGB")

    width, height = image.size
    pixels = image.load()

    output = bytearray(stride * height)

    for y in range(height):
        base = y * stride

        for x in range(width):
            r, g, b = pixels[x, y]

            value = (
                ((r >> 3) << 11)
                | ((g >> 2) << 5)
                | (b >> 3)
            )

            pos = base + x * 2

            output[pos] = value & 0xFF
            output[pos + 1] = value >> 8

    return output


def main():
    while True:
        try:
            lcd = find_lcd()

            if lcd["bpp"] != 16:
                raise RuntimeError(
                    f"Expected 16-bit framebuffer, got {lcd['bpp']}"
                )

            image = render(
                lcd["width"],
                lcd["height"],
            )

            frame = rgb565_bytes(
                image,
                lcd["stride"],
            )

            with lcd["device"].open(
                "r+b",
                buffering=0,
            ) as fb:
                fb.seek(0)
                fb.write(frame)

        except Exception as exc:
            print(
                f"NYX display error: {exc}",
                flush=True,
            )

        time.sleep(REFRESH_SECONDS)


if __name__ == "__main__":
    main()
