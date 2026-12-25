#!/usr/bin/env python3
"""End-to-end check of nyx-onboard with simulated radios: a router, the Pi and a phone.

Needs a throwaway Linux machine (root, systemd, NetworkManager, hostapd, wpa_supplicant, dnsmasq,
busybox, iw and the mac80211_hwsim module). NEVER run it on the Pi: it takes over its Wi-Fi.
"""

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
LIB = Path("/usr/local/lib/nyx-onboard")
TMP = Path("/run/nyxlab")
ENV = Path("/etc/nyx-manager/setup.env")
PASSWORD = "lab app password"
APP_PASSWORD = TMP / "app-password"
DROP = Path("/etc/systemd/system/nyx-onboard.service.d/lab.conf")

# The three calls of the web app that the onboarding uses.
FAKE_APP = '''
import json, sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
saved = Path(sys.argv[1])

class App(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def answer(self, status, body):
        self.send_response(status)
        self.end_headers()
        self.wfile.write(json.dumps(body).encode())

    def do_GET(self):
        self.answer(200, {"configured": saved.exists()})

    def do_POST(self):
        password = json.loads(self.rfile.read(int(self.headers["Content-Length"])))["password"]
        if self.path == "/api/setup":
            if saved.exists():
                return self.answer(409, {})
            saved.write_text(password)
            return self.answer(200, {})
        self.answer(200 if saved.exists() and saved.read_text() == password else 401, {})

ThreadingHTTPServer(("127.0.0.1", 8090), App).serve_forever()
'''
STARTED = time.time()


def sh(command, check=False, timeout=60):
    done = subprocess.run(command, shell=True, capture_output=True, text=True, timeout=timeout, check=False)
    if check and done.returncode:
        raise SystemExit(f"{command}\n{done.stdout}{done.stderr}")
    return done.stdout.strip()


def wait(what, probe, seconds):
    start = time.time()
    while time.time() - start < seconds:
        value = probe()
        if value:
            print(f"  ok   {what} ({time.time() - start:.1f} s)", flush=True)
            return value
        time.sleep(0.5)
    print(f"  FAIL {what} (after {seconds} s)\n" + sh("journalctl -u nyx-onboard -n 40 --no-pager -o cat"), flush=True)
    print("NM:\n" + sh("journalctl -u NetworkManager --no-pager -o cat -n 40")[-4000:], flush=True)
    print("devices:\n" + sh("nmcli device status 2>&1; iw dev | grep -E 'Interface|type|channel'"), flush=True)
    raise SystemExit(1)


def expect(what, truth):
    print(f"  {'ok  ' if truth else 'FAIL'} {what}", flush=True)
    if not truth:
        print(sh("journalctl -u nyx-onboard -n 40 --no-pager -o cat"))
        raise SystemExit(1)


def router(channel=6, password="correct horse"):
    router_off()
    mode = "g" if channel < 15 else "a"
    (TMP / "hostapd.conf").write_text(
        f"interface=wlan0\ndriver=nl80211\nssid=Ana's café\nutf8_ssid=1\nhw_mode={mode}\nchannel={channel}\n"
        f"country_code=US\nwpa=2\nwpa_key_mgmt=WPA-PSK\nrsn_pairwise=CCMP\nwpa_passphrase={password}\n")
    sh(f"ip netns exec router hostapd -B -P {TMP}/hostapd.pid {TMP}/hostapd.conf", check=True)
    sh("ip -n router addr replace 192.168.50.1/24 dev wlan0")
    uplink(True)
    sh(f"ip netns exec router dnsmasq --conf-file=/dev/null --port=0 --interface=wlan0 --bind-interfaces "
       f"--dhcp-range=192.168.50.10,192.168.50.99,1h --leasefile-ro --pid-file={TMP}/dhcp.pid", check=True)


def uplink(on):
    """The "internet" behind the router: one address that answers, or doesn't."""
    if (TMP / "web.pid").exists():
        sh(f"kill $(cat {TMP}/web.pid); rm -f {TMP}/web.pid")
    if on:
        sh(f"ip netns exec router busybox httpd -f -p 192.168.50.1:80 -h {TMP} >/dev/null 2>&1 & echo $! > {TMP}/web.pid")


def router_off():
    uplink(False)
    for name in ("hostapd.pid", "dhcp.pid"):
        if (TMP / name).exists():
            sh(f"kill $(cat {TMP / name}); rm -f {TMP / name}")
    time.sleep(1)


class Phone:
    """wpa_supplicant and DHCP, like a phone that remembers the hotspot."""

    def __init__(self):
        login = dict(line.split("=", 1) for line in ENV.read_text().splitlines())
        (TMP / "phone.conf").write_text(
            f"ctrl_interface={TMP}/wpa\nnetwork={{\nssid=\"{login['SETUP_SSID']}\"\nkey_mgmt=NONE\nscan_ssid=1\n}}\n")
        sh(f"ip netns exec phone wpa_supplicant -B -i wlan2 -c {TMP}/phone.conf -P {TMP}/phone.pid", check=True)
        (TMP / "dhcp.sh").write_text(
            "#!/bin/sh\n[ \"$1\" = bound ] || [ \"$1\" = renew ] || exit 0\n"
            f"ip addr flush dev $interface; ip addr add $ip/24 dev $interface; echo \"$router $dns\" > {TMP}/lease\n")
        os.chmod(TMP / "dhcp.sh", 0o755)
        # Keep asking for a lease forever: the simulated phone loses carrier whenever the Pi leaves
        # the hotspot, as a real phone does, and must come back on its own later.
        subprocess.Popen(["ip", "netns", "exec", "phone", "busybox", "udhcpc", "-f", "-q", "-t", "0", "-T", "1",
                          "-i", "wlan2", "-s", str(TMP / "dhcp.sh")], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def http(self, path="/", body=None, host="10.42.0.1", extra=""):
        data = f"-H 'Content-Type: application/json' --data-binary @{TMP}/body" if body is not None else ""
        if body is not None:
            (TMP / "body").write_text(json.dumps(body))
        out = sh(f"ip netns exec phone curl -s -m 3 -H 'Host: {host}' {extra} {data} "
                 f"-c {TMP}/jar -b {TMP}/jar -w '\\n%{{http_code}} %{{redirect_url}}' http://10.42.0.1{path}")
        text, _, tail = out.rpartition("\n")
        code, _, where = tail.partition(" ")
        return int(code or 0), text, where

    def status(self):
        code, text, _ = self.http("/api/status")
        return json.loads(text) if code == 200 else {}


def hotspot():
    return "nyx-setup" in sh("nmcli -t -f NAME connection show --active").splitlines()


def pi_wifi():
    return "Ana" in sh("iw dev wlan1 link") and "192.168.50." in sh("ip -4 -br addr show wlan1")


def setup():
    expect("this is not a Raspberry Pi", "Raspberry" not in sh("cat /proc/device-tree/model 2>/dev/null"))
    sh("systemctl stop nyx-onboard; pkill hostapd; pkill udhcpc; ip netns pids phone | xargs -r kill; ip netns pids router | xargs -r kill")
    sh("ip netns del router; ip netns del phone; systemctl stop NetworkManager; modprobe -r mac80211_hwsim")
    shutil.rmtree(TMP, ignore_errors=True)
    TMP.mkdir()
    for old in Path("/etc/NetworkManager/system-connections").glob("nyx-*"):
        old.unlink()
    shutil.rmtree(ENV.parent, ignore_errors=True)
    ENV.parent.mkdir(parents=True)
    sh("modprobe mac80211_hwsim radios=3", check=True)
    time.sleep(1)
    sh("iw reg set US; ip netns add router; ip netns add phone", check=True)
    for name, space in (("wlan0", "router"), ("wlan2", "phone")):
        phy = Path(f"/sys/class/net/{name}/phy80211/name").read_text().strip()
        sh(f"iw phy {phy} set netns name {space}", check=True)
        sh(f"ip -n {space} link set lo up; ip -n {space} link set {name} up")
    sh("systemctl start NetworkManager", check=True)
    for _ in range(40):
        if sh("nmcli -t general status"):
            break
        time.sleep(0.5)
    LIB.mkdir(parents=True, exist_ok=True)
    for name in ("nyx-onboard", "index.html"):
        shutil.copy(HERE / name, LIB / name)
    shutil.copy(HERE / "nyx-onboard.service", "/etc/systemd/system/")
    DROP.parent.mkdir(exist_ok=True)
    DROP.write_text("[Service]\nEnvironment=NYX_IGNORE_IFACES=eth0 NYX_PROBE=192.168.50.1:80\n")
    (TMP / "app.py").write_text(FAKE_APP)
    sh("pkill -f nyxlab/app.py")
    subprocess.Popen([sys.executable, str(TMP / "app.py"), str(APP_PASSWORD)],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    # Stands for SSH: listens everywhere, and must be out of reach from the open hotspot.
    subprocess.Popen(["busybox", "httpd", "-f", "-p", "2222", "-h", str(TMP)],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    sh("systemctl daemon-reload; journalctl --rotate; journalctl --vacuum-time=1s", check=True)


def main():
    setup()
    print("1. First start, nothing saved")
    router(channel=1)
    sh("systemctl start nyx-onboard", check=True)
    wait("the hotspot opens", hotspot, 40)
    phone = Phone()
    first = wait("the phone sees the page", phone.status, 40)
    expect("the network is in the list", "Ana's café" in [n["ssid"] for n in first["networks"]])
    expect("the hotspot stays while joining", first["stays"])
    expect("any other address leads to the page", phone.http("/generate_204", host="connectivitycheck.gstatic.com")[::2] == (302, "http://10.42.0.1/"))
    expect("the page loads", "<title>Nyx-Pi" in phone.http("/")[1])
    expect("it asks to choose the password", first["needs_password"] and first["phase"] == "choose")
    expect("nothing else on the Pi is reachable", sh("ip netns exec phone curl -s -m 3 http://10.42.0.1:2222/ >/dev/null; echo $?") != "0")
    expect("a request from another page is refused", phone.http("/api/scan", {}, extra="-H 'Origin: http://evil.example'")[0] == 403)
    key = next(n["id"] for n in first["networks"] if n["ssid"] == "Ana's café")
    expect("a short password is refused", phone.http("/api/join", {"id": key, "password": "short"})[0] == 400)

    print("2. Wrong password")
    expect("the join starts", phone.http("/api/join", {"id": key, "password": "wrong password"})[0] == 202)
    failed = wait("the phone sees the failure", lambda: (lambda s: s if s.get("phase") == "failed" else None)(phone.status()), 90)
    expect(f"the reason is the password ({failed['error']})", failed["error"] == "password")
    expect("the bad profile is gone", not list(Path("/etc/NetworkManager/system-connections").glob("nyx-wifi-*")))

    print("3. Right password")
    expect("the join starts", phone.http("/api/join", {"id": key, "password": "correct horse"})[0] == 202)
    done = wait("the phone sees the result", lambda: (lambda s: s if s.get("phase") == "joined" else None)(phone.status()), 90)
    expect(f"it says where the Pi is ({done['ip']}, internet: {done['internet']})", done["ip"].startswith("192.168.50."))
    expect("the Pi really is on that Wi-Fi", pi_wifi())
    phone.http("/api/finish", {})
    time.sleep(8)
    expect("it stays open until there is a password", hotspot())
    expect("the password is saved", phone.http("/api/password", {"password": PASSWORD})[0] == 200)
    expect("finishing is accepted", phone.http("/api/finish", {})[0] == 202)
    wait("the hotspot closes", lambda: not hotspot(), 20)
    expect("the Pi is still on the Wi-Fi", pi_wifi())

    print("4. Restart with a saved network")
    sh("systemctl restart nyx-onboard")
    time.sleep(15)
    expect("no hotspot", not hotspot() and pi_wifi())

    print("5. The router goes away and comes back on another channel")
    router_off()
    wait("the hotspot opens", hotspot, 120)
    wait("the phone is asked for the password", lambda: phone.status().get("phase") == "login", 60)
    expect("nothing can be changed without it", phone.http("/api/scan", {})[0] == 401)
    expect("a wrong password is refused", phone.http("/api/login", {"password": "not it at all"})[0] == 401)
    expect("the right one gets in", phone.http("/api/login", {"password": PASSWORD})[0] == 200 and "networks" in phone.status())
    router(channel=11)
    wait("the Pi goes back by itself", pi_wifi, 420)
    wait("the hotspot closes", lambda: not hotspot(), 20)

    print("6. The router changes its password and channel")
    router(channel=1, password="another secret")
    wait("the hotspot opens", hotspot, 120)
    wait("the phone is asked for the password", lambda: phone.status().get("phase") == "login", 60)
    expect("it gets in", phone.http("/api/login", {"password": PASSWORD})[0] == 200)
    wait("the network is listed", lambda: key in [n["id"] for n in phone.status().get("networks", [])], 90)
    expect("the join starts", phone.http("/api/join", {"id": key, "password": "another secret"})[0] == 202)
    wait("the phone sees the result", lambda: phone.status().get("phase") == "joined", 90)
    expect("the Pi really is on that Wi-Fi", pi_wifi())

    print("7. The service is killed with the hotspot open")
    sh("systemctl kill -s KILL nyx-onboard")
    wait("it starts again and cleans up", lambda: sh("systemctl is-active nyx-onboard") == "active" and not hotspot(), 40)
    wait("the Pi is back on the Wi-Fi", pi_wifi, 30)
    expect("the Pi is still on the Wi-Fi", pi_wifi())

    print("8. Hotspot on request, without leaving the Wi-Fi")
    sh(f"{LIB}/nyx-onboard open", check=True)
    wait("the hotspot opens", hotspot, 40)
    wait("the phone sees the page", phone.status, 60)
    expect("the Pi is still on the Wi-Fi", pi_wifi())
    print("9. The internet goes away, the router stays")
    sh("systemctl restart nyx-onboard")
    wait("online again", lambda: pi_wifi() and not hotspot(), 60)
    time.sleep(10)
    expect("no hotspot while there is internet", not hotspot())
    uplink(False)
    wait("the hotspot opens", hotspot, 90)
    expect("the Pi stays on the router", pi_wifi())
    wait("the phone is asked for the password", lambda: phone.status().get("phase") == "login", 60)
    expect("it gets in", phone.http("/api/login", {"password": PASSWORD})[0] == 200)
    expect("the page says there is no internet", phone.status()["online"] is False)
    expect("finishing is accepted", phone.http("/api/finish", {})[0] == 202)
    wait("the hotspot closes", lambda: not hotspot(), 20)
    time.sleep(35)
    expect("it does not reopen after Finish", not hotspot())
    uplink(True)

    print("10. First start with a cable")
    APP_PASSWORD.unlink()
    DROP.write_text("[Service]\nEnvironment=NYX_PROBE=192.168.50.1:80\n")
    sh("systemctl daemon-reload; systemctl restart nyx-onboard", check=True)
    wait("the hotspot opens", hotspot, 60)
    cable = wait("the phone sees the page", lambda: (lambda s: s if s.get("addresses") else None)(phone.status()), 60)
    expect(f"it shows the cable's address ({cable['addresses'][0]['ip']})", cable["addresses"][0]["wired"])
    expect("it asks to choose the password", cable["needs_password"] and cable["app"] == 8443)
    print(f"All good in {time.time() - STARTED:.0f} s")


if __name__ == "__main__":
    if os.geteuid() or len(sys.argv) != 2 or sys.argv[1] != "--throwaway-machine":
        raise SystemExit(__doc__ + "\n  sudo python3 lab.py --throwaway-machine")
    main()
