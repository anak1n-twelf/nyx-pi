#!/usr/bin/env bash
# Installs the Blood server, the web terminal and the Rune web app on the Pi, next to the
# Python manager, which keeps running on port 443.
#
#   sudo ./install.sh             install or update
#   sudo ./install.sh uninstall   remove everything this script added (keeps the password file)
#
# It never touches the network, the Wi-Fi radio or the Wi-Fi recovery services.
set -euo pipefail

LAN=192.168.1.0/24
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
    nginx -t -q && systemctl reload nginx
    ufw delete allow from "$LAN" to any port "$PORT" proto tcp >/dev/null 2>&1 || true
    rm -rf "$DEST"
    echo "Removed. The Python manager on port 443 is unchanged."
}

if [[ "${1:-}" == uninstall ]]; then uninstall; exit 0; fi

for need in nyx-server nyx-terminal templates static web/dist/index.html; do
    [[ -e "$HERE/$need" ]] || { echo "Missing $HERE/$need" >&2; exit 1; }
done

# Files: a fresh copy swapped in whole, so a failed copy never leaves half an install.
rm -rf "$DEST.new"
install -d -m 755 "$DEST.new/web"
install -m 755 "$HERE/nyx-server" "$HERE/nyx-terminal" "$DEST.new/"
cp -r "$HERE/templates" "$HERE/static" "$DEST.new/"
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
install -m 644 "$HERE/nginx/nyx-web.conf" "$SITE"
if ! nginx -t; then
    if [[ -n "$before" ]]; then cp "$before" "$SITE"; else rm -f "$SITE"; fi
    echo "nginx refused the new site, so it was put back as it was." >&2
    exit 1
fi
[[ -n "$before" ]] && rm -f "$before"
systemctl reload nginx

if command -v ufw >/dev/null; then ufw allow from "$LAN" to any port "$PORT" proto tcp comment nyx-web; fi

# The password is chosen in the browser on the first visit; the server only needs a place to keep it.
install -d -o nyx -g nyx -m 700 /home/nyx/.config /home/nyx/.config/nyx

systemctl --no-pager --lines=0 status nyx-web.service nyx-terminal.socket | grep -E 'nyx-|Active'
echo "Ready: https://$(ip -4 -o addr show wlan0 | awk '{print $4}' | cut -d/ -f1):$PORT/"
if ! runuser -u nyx -- test -e /home/nyx/.config/nyx/password; then
    echo "Open it now and choose the password: until you do, anyone on your network can."
fi
