#!/usr/bin/env bash
# Installs the Blood server, the web terminal and the Rune web app on the Pi, served over HTTPS
# on port 8443. Creates the "nyx" user and a self-signed certificate when they are missing.
#
#   sudo ./install.sh             install or update
#   sudo ./install.sh uninstall   remove everything this script added (keeps the password file)
#
# It never touches the network, the Wi-Fi radio or the Wi-Fi recovery services.
set -euo pipefail

# The network the Pi is on now. Another one: sudo NYX_LAN=10.0.0.0/24 ./install.sh
IFACE="$(ip -4 route show default | awk '{for (i = 1; i < NF; i++) if ($i == "dev") {print $(i + 1); exit}}')"
LAN="${NYX_LAN:-$(ip -4 route show dev "${IFACE:-wlan0}" scope link proto kernel | awk '{print $1; exit}')}"
PORT=8443
DEST=/usr/local/lib/nyx-web
SITE=/etc/nginx/conf.d/nyx-web.conf
UNITS=(nyx-web.service nyx-terminal.socket nyx-terminal@.service)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

[[ $EUID -eq 0 ]] || { echo "Run it with sudo." >&2; exit 1; }

uninstall() {
    systemctl disable --now nyx-web.service nyx-terminal.socket 2>/dev/null || true
    systemctl stop 'nyx-terminal@*.service' 2>/dev/null || true
    for unit in "${UNITS[@]}"; do rm -f "/etc/systemd/system/$unit"; done
    systemctl daemon-reload
    rm -f "$SITE"
    nginx -t -q && systemctl reload nginx || true
    for net in "$LAN" 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16; do
        ufw delete allow from "$net" to any port "$PORT" proto tcp >/dev/null 2>&1 || true
    done
    rm -rf "$DEST"
    rm -f /etc/sudoers.d/nyx-network-live /usr/local/sbin/nyx-network-live
    echo "Removed. The nyx user, its password file and the certificate are kept."
}

if [[ "${1:-}" == uninstall ]]; then uninstall; exit 0; fi

[[ "$LAN" =~ ^[0-9.]+/[0-9]+$ ]] || { echo "Can't tell which network this is. Set it: sudo NYX_LAN=192.168.1.0/24 $0" >&2; exit 1; }
for need in nyx-server nyx-terminal web/dist/index.html nyx-network-live nyx-network-live.sudoers \
    nginx/nyx-web.conf systemd/nyx-web.service systemd/nyx-terminal.socket systemd/nyx-terminal@.service; do
    [[ -e "$HERE/$need" ]] || { echo "Missing $HERE/$need" >&2; exit 1; }
done
for bin in nginx openssl sudo visudo nmcli iw python3 useradd; do
    command -v "$bin" >/dev/null 2>&1 || { echo "Missing command: $bin" >&2; exit 1; }
done
grep -qE '^[[:space:]]*include[[:space:]].*conf\.d/' /etc/nginx/nginx.conf || {
    echo "nginx doesn't read /etc/nginx/conf.d. Add 'include /etc/nginx/conf.d/*.conf;' inside http { } in nginx.conf." >&2
    exit 1
}

id nyx >/dev/null 2>&1 || useradd --system --user-group --create-home --home-dir /home/nyx nyx

# The one thing the web app may run as root: joining and scanning Wi-Fi networks.
install -m 755 -o root -g root "$HERE/nyx-network-live" /usr/local/sbin/nyx-network-live
visudo -cqf "$HERE/nyx-network-live.sudoers"
install -m 440 -o root -g root "$HERE/nyx-network-live.sudoers" /etc/sudoers.d/nyx-network-live

# Kept if already there, so phones that accepted it don't get a new warning.
TLS=/etc/nyx-manager/tls
if [[ ! -s "$TLS/fullchain.pem" || ! -s "$TLS/privkey.pem" ]]; then
    install -d -m 700 "$TLS"
    (umask 077; openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 3650 \
        -subj "/CN=$(cat /etc/hostname).local" -addext "subjectAltName=DNS:$(cat /etc/hostname).local" \
        -keyout "$TLS/privkey.pem" -out "$TLS/fullchain.pem")
fi

# Files: a fresh copy swapped in whole, so a failed copy never leaves half an install.
rm -rf "$DEST.new"
install -d -m 755 "$DEST.new/web"
install -m 755 "$HERE/nyx-server" "$HERE/nyx-terminal" "$DEST.new/"
cp -r "$HERE/web/dist" "$DEST.new/web/"
chown -R root:root "$DEST.new"
chmod -R u=rwX,go=rX "$DEST.new"
rm -rf "$DEST"
mv "$DEST.new" "$DEST"

for unit in "${UNITS[@]}"; do install -m 644 "$HERE/systemd/$unit" /etc/systemd/system/; done
systemctl daemon-reload
systemctl enable nyx-web.service nyx-terminal.socket
systemctl restart nyx-web.service nyx-terminal.socket

# nginx: go back to what was there if the new site doesn't pass its own test.
before=""
if [[ -f "$SITE" ]]; then before="$(mktemp)"; cp "$SITE" "$before"; fi
sed "s#@LAN@#$LAN#" "$HERE/nginx/nyx-web.conf" >"$SITE"
chmod 644 "$SITE"
if ! nginx -t; then
    if [[ -n "$before" ]]; then cp "$before" "$SITE"; else rm -f "$SITE"; fi
    echo "nginx refused the new site, so it was put back as it was." >&2
    exit 1
fi
[[ -n "$before" ]] && rm -f "$before"
systemctl enable --quiet nginx
systemctl reload-or-restart nginx

if command -v ufw >/dev/null; then
    for net in "$LAN" 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16; do
        ufw allow from "$net" to any port "$PORT" proto tcp comment nyx-web >/dev/null 2>&1 || true
    done
fi

# The password is chosen in the browser on the first visit; the server only needs a place to keep it.
install -d -o nyx -g nyx -m 700 /home/nyx/.config /home/nyx/.config/nyx

systemctl --no-pager --lines=0 status nyx-web.service nyx-terminal.socket | grep -E 'nyx-|Active' || true
echo "Ready: https://$(ip -4 -o addr show "${IFACE:-wlan0}" | awk '{print $4}' | cut -d/ -f1):$PORT/"
if ! runuser -u nyx -- test -e /home/nyx/.config/nyx/password; then
    echo "Open it now and choose the password: until you do, anyone on your network can."
fi
