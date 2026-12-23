import os
import pty
import re
import subprocess
import threading
import time
from collections import deque
from typing import Any


MAC_RE = re.compile(
    r"^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$"
)

ANSI_RE = re.compile(
    r"\x1b\[[0-9;?]*[A-Za-z]"
)

PROPERTY_PREFIXES = (
    "RSSI:",
    "TxPower:",
    "Class:",
    "Icon:",
    "UUIDs:",
    "ManufacturerData",
    "ServiceData",
    "AdvertisingFlags:",
    "Appearance:",
    "Alias:",
    "Name:",
    "ServicesResolved:",
    "Connected:",
    "Paired:",
    "Bonded:",
    "Trusted:",
    "Blocked:",
    "WakeAllowed:",
    "LegacyPairing:",
)


def run(
    args: list[str],
    timeout: int = 15,
) -> tuple[int, str, str]:

    try:

        proc = subprocess.run(
            args,
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
        )

        return (
            proc.returncode,
            proc.stdout.strip(),
            proc.stderr.strip(),
        )

    except subprocess.TimeoutExpired:

        return (
            124,
            "",
            "Command timed out",
        )

    except Exception as exc:

        return (
            1,
            "",
            str(exc),
        )


def valid_mac(mac: str) -> bool:

    return bool(
        MAC_RE.fullmatch(
            mac.strip()
        )
    )


def controller_info() -> dict[str, Any]:

    _, output, _ = run(
        [
            "bluetoothctl",
            "show",
        ],
        timeout=8,
    )

    return {
        "powered":
            "Powered: yes" in output,

        "pairable":
            "Pairable: yes" in output,

        "discoverable":
            "Discoverable: yes" in output,

        "discovering":
            "Discovering: yes" in output,
    }


def device_info(
    mac: str,
) -> dict[str, Any]:

    _, output, _ = run(
        [
            "bluetoothctl",
            "info",
            mac,
        ],
        timeout=8,
    )

    name = None
    icon = None

    for raw in output.splitlines():

        line = raw.strip()

        if line.startswith("Name:"):

            name = (
                line
                .split(":", 1)[1]
                .strip()
            )

        elif line.startswith("Icon:"):

            icon = (
                line
                .split(":", 1)[1]
                .strip()
            )


    return {
        "mac": mac.upper(),
        "name": name,
        "icon": icon,

        "paired":
            "Paired: yes" in output,

        "bonded":
            "Bonded: yes" in output,

        "trusted":
            "Trusted: yes" in output,

        "connected":
            "Connected: yes" in output,
    }


def paired_devices() -> list[dict[str, Any]]:

    #
    # These are persistent BlueZ devices/bonds.
    # This has NOTHING to do with our scan results.
    #

    _, output, _ = run(
        ["bluetoothctl", "devices"],
        timeout=8,
    )

    devices = []

    for raw in output.splitlines():

        match = re.match(
            r"^Device\s+"
            r"([0-9A-Fa-f:]{17})"
            r"\s+(.+)$",
            raw.strip(),
        )

        if not match:
            continue

        mac = match.group(1).upper()
        fallback_name = match.group(2).strip()

        item = device_info(mac)

        if not item["name"]:
            item["name"] = fallback_name

        #
        # Show only devices that actually matter after discovery:
        # paired, bonded or currently connected.
        #
        if not (
            item["paired"]
            or item["bonded"]
            or item["connected"]
        ):
            continue

        item["rssi"] = None

        devices.append(item)

    devices.sort(
        key=lambda item: (
            not item["connected"],
            not item["paired"],
            item.get("name") or "",
        )
    )

    return devices


class LiveBluetoothSession:

    def __init__(self):

        self.lock = threading.RLock()

        self.condition = threading.Condition(
            self.lock
        )

        self.process = None
        self.master_fd = None
        self.reader = None

        self.partial = ""

        self.devices = {}

        self.log = deque(
            maxlen=2500
        )

        self.seq = 0

        self.stop_timer = None

        self.pair_pending = False


    # --------------------------------------------------------
    # PROCESS
    # --------------------------------------------------------

    def alive(self) -> bool:

        return (
            self.process is not None
            and
            self.process.poll() is None
            and
            self.master_fd is not None
        )


    def _spawn(self):

        master_fd, slave_fd = (
            pty.openpty()
        )

        process = subprocess.Popen(
            [
                "sudo",
                "-n",
                "/usr/local/sbin/"
                "nyx-bluetooth-session",
            ],

            stdin=slave_fd,
            stdout=slave_fd,
            stderr=slave_fd,

            close_fds=True,
            start_new_session=True,
        )

        os.close(slave_fd)

        self.master_fd = master_fd
        self.process = process

        self.partial = ""
        self.devices = {}

        self.log.clear()
        self.seq = 0

        self.reader = threading.Thread(
            target=self._reader_loop,
            daemon=True,
            name="nyx-bluetooth-reader",
        )

        self.reader.start()


    def _write(self, command: str):

        if not self.alive():
            raise RuntimeError(
                "Bluetooth discovery session is not active"
            )

        os.write(
            self.master_fd,
            (
                command.rstrip()
                + "\n"
            ).encode(),
        )


    # --------------------------------------------------------
    # OUTPUT READER
    # --------------------------------------------------------

    def _reader_loop(self):

        while True:

            try:

                chunk = os.read(
                    self.master_fd,
                    4096,
                )

            except OSError:

                break


            if not chunk:
                break


            text = chunk.decode(
                "utf-8",
                errors="replace",
            )


            with self.condition:

                self.partial += text

                while "\n" in self.partial:

                    line, self.partial = (
                        self.partial.split(
                            "\n",
                            1,
                        )
                    )

                    self._handle_line(
                        line
                    )


    def _clean_line(self, line: str) -> str:

        line = ANSI_RE.sub(
            "",
            line,
        )

        line = line.replace(
            "\r",
            "",
        )

        return line.strip()


    def _handle_line(self, raw: str):

        line = self._clean_line(
            raw
        )

        if not line:
            return


        self.seq += 1

        self.log.append(
            (
                self.seq,
                line,
            )
        )


        self._parse_device_line(
            line
        )


        #
        # The pairing was initiated by the user
        # from our own web UI for this exact MAC.
        #
        # Handle common bluetoothctl confirmation prompts.
        #

        lower = line.lower()


        if self.pair_pending:

            if (
                "confirm passkey" in lower
                and
                "yes/no" in lower
            ):

                try:
                    self._write("yes")
                except Exception:
                    pass


            elif (
                "authorize service" in lower
                and
                "yes/no" in lower
            ):

                try:
                    self._write("yes")
                except Exception:
                    pass


        self.condition.notify_all()


    # --------------------------------------------------------
    # DEVICE PARSER
    # --------------------------------------------------------

    def _parse_device_line(
        self,
        line: str,
    ):

        rssi_match = re.search(
            r"Device\s+"
            r"([0-9A-Fa-f:]{17})"
            r".*RSSI:"
            r".*?\((-?\d+)\)",
            line,
        )


        if rssi_match:

            mac = (
                rssi_match
                .group(1)
                .upper()
            )

            rssi = int(
                rssi_match.group(2)
            )


            self.devices.setdefault(
                mac,
                {
                    "mac": mac,
                    "name": None,
                    "rssi": None,
                },
            )


            self.devices[
                mac
            ]["rssi"] = rssi

            return


        match = re.search(
            r"Device\s+"
            r"([0-9A-Fa-f:]{17})"
            r"\s+(.+)$",
            line,
        )


        if not match:
            return


        mac = (
            match
            .group(1)
            .upper()
        )

        value = (
            match
            .group(2)
            .strip()
        )


        self.devices.setdefault(
            mac,
            {
                "mac": mac,
                "name": None,
                "rssi": None,
            },
        )


        if any(
            value.startswith(prefix)
            for prefix in PROPERTY_PREFIXES
        ):
            return


        if value == mac.replace(
            ":",
            "-"
        ):
            return


        self.devices[
            mac
        ]["name"] = value


    # --------------------------------------------------------
    # TIMER
    # --------------------------------------------------------

    def _cancel_timer(self):

        if self.stop_timer:

            self.stop_timer.cancel()
            self.stop_timer = None


    def _schedule_stop(
        self,
        seconds: int = 90,
    ):

        self._cancel_timer()

        timer = threading.Timer(
            seconds,
            self.stop,
        )

        timer.daemon = True

        self.stop_timer = timer

        timer.start()


    # --------------------------------------------------------
    # SCAN
    # --------------------------------------------------------

    def start_scan(
        self,
        seconds: int = 10,
    ) -> list[dict[str, Any]]:

        #
        # Start from a completely new live session.
        #
        self.stop()


        with self.lock:

            self._spawn()


        time.sleep(0.6)


        commands = (
            "power on",
            "pairable on",
            "agent on",
            "default-agent",
            "scan on",
        )


        for command in commands:

            with self.lock:

                if not self.alive():
                    break

                self._write(
                    command
                )

            time.sleep(0.25)


        #
        # Let advertisements arrive.
        #
        time.sleep(seconds)


        #
        # DO NOT stop scanning here.
        #
        # This is the entire reason this architecture exists.
        #
        with self.lock:

            self._schedule_stop(
                90
            )


        return self.snapshot()


    # --------------------------------------------------------
    # SNAPSHOT OF CURRENT LIVE SESSION
    # --------------------------------------------------------

    def snapshot(
        self,
    ) -> list[dict[str, Any]]:

        with self.lock:

            base = [
                dict(item)
                for item
                in self.devices.values()
            ]


        result = []


        for item in base:

            info = device_info(
                item["mac"]
            )


            if (
                not item.get("name")
                and
                info.get("name")
            ):

                item["name"] = (
                    info["name"]
                )


            item.update(
                {
                    "icon":
                        info["icon"],

                    "paired":
                        info["paired"],

                    "bonded":
                        info["bonded"],

                    "trusted":
                        info["trusted"],

                    "connected":
                        info["connected"],
                }
            )


            result.append(
                item
            )


        result.sort(
            key=lambda item: (
                not item["connected"],
                not item["paired"],
                item["name"] is None,
                -(
                    item["rssi"]
                    if item["rssi"]
                    is not None
                    else -999
                ),
            )
        )


        return result


    # --------------------------------------------------------
    # PAIR
    # --------------------------------------------------------

    def pair(
        self,
        mac: str,
        timeout: int = 35,
    ) -> tuple[int, str, str]:

        mac = (
            mac
            .strip()
            .upper()
        )


        if not valid_mac(mac):

            return (
                2,
                "",
                "Invalid Bluetooth MAC address",
            )


        with self.condition:

            if not self.alive():

                return (
                    1,
                    "",
                    "The live Bluetooth scan expired. "
                    "Scan again and then press Pair.",
                )


            #
            # MAC must belong to THIS active scan.
            #
            if mac not in self.devices:

                return (
                    1,
                    "",
                    "That device is not part of the "
                    "current live Bluetooth scan.",
                )


            self._cancel_timer()

            start_seq = self.seq

            self.pair_pending = True


            #
            # SAME bluetoothctl session.
            #
            self._write(
                f"pair {mac}"
            )


            deadline = (
                time.monotonic()
                + timeout
            )


            success = False
            failure = None


            while (
                time.monotonic()
                < deadline
            ):

                recent = [
                    line
                    for seq, line
                    in self.log
                    if seq > start_seq
                ]


                text = "\n".join(
                    recent
                )


                if (
                    "Pairing successful"
                    in text
                ):

                    success = True
                    break


                failure_markers = (
                    "Failed to pair:",
                    "AuthenticationFailed",
                    "AuthenticationCanceled",
                    "AuthenticationRejected",
                    "DeviceSet not available",
                    "not available",
                )


                matched = next(
                    (
                        marker
                        for marker
                        in failure_markers
                        if marker in text
                    ),
                    None,
                )


                if matched:

                    failure = text
                    break


                remaining = (
                    deadline
                    - time.monotonic()
                )


                if remaining <= 0:
                    break


                self.condition.wait(
                    timeout=min(
                        0.5,
                        remaining,
                    )
                )


            self.pair_pending = False


            recent = [
                line
                for seq, line
                in self.log
                if seq > start_seq
            ]


            output = "\n".join(
                recent
            )


            if success:

                #
                # pair already performs trust/connect on
                # modern bluetoothctl, but explicitly
                # enforce both while the same session lives.
                #

                self._write(
                    f"trust {mac}"
                )

                time.sleep(0.5)

                self._write(
                    f"connect {mac}"
                )

                time.sleep(1.5)

                self._write(
                    "scan off"
                )


                #
                # Once paired it is persistent in BlueZ.
                # We no longer need discovery.
                #
                self._schedule_stop(
                    3
                )


                return (
                    0,
                    output,
                    "",
                )


            #
            # Leave scanning active briefly so the
            # user can re-enter pairing mode and retry
            # the same live device.
            #
            self._schedule_stop(
                60
            )


            if failure:

                return (
                    1,
                    output,
                    "Bluetooth rejected the pairing request.",
                )


            return (
                1,
                output,
                "Bluetooth pairing timed out.",
            )


    # --------------------------------------------------------
    # SIMPLE ACTIONS FOR ALREADY-KNOWN DEVICES
    # --------------------------------------------------------

    def command(
        self,
        command: str,
    ) -> tuple[int, str, str]:

        #
        # These operations are for paired devices,
        # therefore they don't require discovery.
        #
        return run(
            [
                "sudo",
                "-n",
                "/usr/local/sbin/"
                "nyx-bluetooth-command",
                command,
            ],
            timeout=20,
        )


    # --------------------------------------------------------
    # STOP
    # --------------------------------------------------------

    def stop(self):

        with self.lock:

            self._cancel_timer()

            process = self.process
            master_fd = self.master_fd

            self.process = None
            self.master_fd = None

            self.pair_pending = False


        if (
            process is None
            or
            master_fd is None
        ):
            return


        try:

            os.write(
                master_fd,
                b"scan off\nquit\n",
            )

        except OSError:
            pass


        try:

            process.wait(
                timeout=2
            )

        except subprocess.TimeoutExpired:

            try:
                process.terminate()
                process.wait(
                    timeout=1
                )

            except Exception:

                try:
                    process.kill()
                except Exception:
                    pass


        try:
            os.close(
                master_fd
            )
        except OSError:
            pass


SESSION = LiveBluetoothSession()


def scan_live(
    seconds: int = 10,
) -> list[dict[str, Any]]:

    return SESSION.start_scan(
        seconds
    )


def pair(
    mac: str,
) -> tuple[int, str, str]:

    return SESSION.pair(
        mac
    )


def connect(
    mac: str,
) -> tuple[int, str, str]:

    mac = mac.strip().upper()

    if not valid_mac(mac):
        return 2, "", "Invalid Bluetooth MAC address"

    return run(
        [
            "sudo",
            "-n",
            "/usr/local/sbin/"
            "nyx-bluetooth-command",
            "connect",
            mac,
        ],
        timeout=20,
    )


def disconnect(
    mac: str,
) -> tuple[int, str, str]:

    mac = mac.strip().upper()

    if not valid_mac(mac):
        return 2, "", "Invalid Bluetooth MAC address"

    return run(
        [
            "sudo",
            "-n",
            "/usr/local/sbin/"
            "nyx-bluetooth-command",
            "disconnect",
            mac,
        ],
        timeout=20,
    )


def forget(
    mac: str,
) -> tuple[int, str, str]:

    mac = mac.strip().upper()

    if not valid_mac(mac):
        return 2, "", "Invalid Bluetooth MAC address"

    return run(
        [
            "sudo",
            "-n",
            "/usr/local/sbin/"
            "nyx-bluetooth-command",
            "remove",
            mac,
        ],
        timeout=20,
    )
