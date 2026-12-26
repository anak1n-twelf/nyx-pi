#!/usr/bin/env bash
# Installs screenless Wi-Fi onboarding on a Raspberry Pi with NetworkManager.
# Safe to run online: it never leaves the current Wi-Fi. Re-running updates in place.
#
#   sudo ./install.sh             install or update
#   sudo ./install.sh uninstall   remove it (keeps the hotspot name and password)
#   sudo nyx-onboard open         open the hotspot now, staying on the current Wi-Fi
#   sudo nyx-onboard label        print its name and QR code
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SBIN=/usr/local/sbin
LIB=/usr/local/lib/nyx-onboard
UNIT=/etc/systemd/system/nyx-onboard.service
ENV_FILE=/etc/nyx-manager/setup.env
LAND_NETS=(10.42.0.0/24)

[[ $EUID -eq 0 ]] || { echo "Run it with sudo." >&2; exit 1; }

# Rules are added even while ufw is off, so turning it on later doesn't cut the hotspot off.
firewall() {
    local action=("$@") spec
    command -v ufw >/dev/null 2>&1 || return 0
    # A phone asking for its first address has none yet, so this can't be limited to a network.
    ufw "${action[@]}" proto udp from any port 68 to any port 67 >/dev/null
    for spec in 53/udp 53/tcp 80/tcp; do
        ufw "${action[@]}" proto "${spec#*/}" from 10.42.0.0/24 to any port "${spec%/*}" >/dev/null
    done
}

if [[ "${1:-}" == uninstall ]]; then
    systemctl disable --now nyx-onboard.service 2>/dev/null || true
    rm -f "$UNIT" "$SBIN/nyx-onboard"
    systemctl daemon-reload
    network="$(command -v nmcli >/dev/null 2>&1 && nmcli -t -f NAME connection show 2>/dev/null | grep -x nyx-setup || true)"
    [[ -n "$network" ]] && nmcli connection delete nyx-setup >/dev/null 2>&1 || true
    command -v iw >/dev/null 2>&1 && iw dev nyxap0 del 2>/dev/null || true
    firewall delete allow || true
    rm -rf "$LIB"
    command -v nft >/dev/null 2>&1 && nft delete table inet nyx_onboard 2>/dev/null || true
    echo "Removed. The hotspot name stays in $ENV_FILE. The web manager is untouched."
    exit 0
fi

[[ "${1:-}" == "" || "${1:-}" == install ]] || { echo "Unknown option: $1" >&2; exit 2; }

missing=()
for bin in python3 nmcli iw ip dnsmasq; do command -v "$bin" >/dev/null 2>&1 || missing+=("$bin"); done
if ((${#missing[@]})); then
    echo "Missing commands: ${missing[*]}" >&2
    if command -v apt-get >/dev/null 2>&1; then
        echo "Run: sudo apt-get update && sudo apt-get install -y dnsmasq-base iproute2 iw" >&2
    elif command -v pacman >/dev/null 2>&1; then
        echo "Run: sudo pacman -S --needed python dnsmasq iproute2 iw" >&2
    fi
    exit 1
fi

WIFI=""
for name in wlan0 wlan1; do
    if [[ -d "/sys/class/net/$name" ]]; then WIFI="$name"; break; fi
done
[[ -n "$WIFI" ]] || { echo "No Wi-Fi interface named wlan0 or wlan1 was found." >&2; exit 1; }
[[ "$(nmcli -g WIFI-PROPERTIES.AP device show "$WIFI" 2>/dev/null)" == "yes" ]] || { echo "$WIFI cannot run an access point." >&2; exit 1; }

install -d -m 755 "$LIB" /etc/nyx-manager
install -m 755 "$HERE/nyx-onboard" "$LIB/nyx-onboard"
install -m 755 "$HERE/nyx-onboard" "$SBIN/nyx-onboard"
install -m 644 "$HERE/index.html" "$LIB/index.html"
install -m 644 "$HERE/nyx-onboard.service" "$UNIT"
firewall allow
systemctl daemon-reload
systemctl enable nyx-onboard.service
systemctl restart nyx-onboard.service
sleep 2
systemctl --no-pager --lines=0 status nyx-onboard.service | sed -n '1,6p'

echo
echo "Ready. The hotspot opens until the Nyx-Pi password is chosen, and later when the internet is lost."
echo "Print its name and QR code with: sudo nyx-onboard label"
echo "Installed in $LIB. The Wi-Fi manager on port 8443 is unchanged."
