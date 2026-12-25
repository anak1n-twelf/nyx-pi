# Wi-Fi onboarding and recovery

`nyx-onboard` sets up a headless Pi from a phone and keeps it reachable.

## Rules

- **First time (no app password yet):** the hotspot opens as soon as the Pi has any connection (cable or Wi-Fi), or has no network to join, and stays open until the password is chosen.
- **After that:** it opens when the internet has not answered for 20 s, even if the router is still there. With no saved network and no link it opens at once.
- **Internet check:** a TCP connection to `1.1.1.1:443`, `8.8.8.8:443` or `9.9.9.9:443` (`NYX_PROBE` changes the list). A network that blocks all three looks offline.
- **Hotspot:** `NYX-SETUP-XXXX`, open, on a virtual AP interface `nyxap0` on the same radio. If the radio can't do AP and managed together, the Wi-Fi interface itself becomes the hotspot.
- **Password:** the web app owns it (`/api/session`, `/api/setup`, `/api/login`). Once it exists, the page shows only a sign-in form, and joining, scanning and finishing are refused without it. Sessions end when the hotspot closes. If the web app stops answering, a claimed Pi stays locked (saved networks are still rejoined by themselves).
- **Joining:** the AP moves to the network's channel when the radio needs it. A failed join restores what was there before.
- **Result:** the page shows the addresses (cable first), the links into the web app and whether there is internet.
- **Closing:** **Finish**, or by itself once there is internet: after 5 min with nobody on the page, or 15 min at most. **Finish** on a network without internet keeps it closed until the link drops or the internet returns and goes again.
- **Coming back:** with no link and nobody on the page, saved networks are tried every 2 min.
- **Isolation:** no gateway and no NAT. With `nft`, only DNS, DHCP, ping and port 80 answer on the hotspot.

## Files and services

- `/usr/local/lib/nyx-onboard/nyx-onboard` and `index.html`.
- `/usr/local/sbin/nyx-onboard` for the commands `open` and `label`.
- `nyx-onboard.service` (systemd) with a memory cap and restricted filesystem; no network daemon or nginx is needed for onboarding.
- `/etc/NetworkManager/dnsmasq-shared.d` is **not** used: `nyx-onboard` starts its own `dnsmasq` on the hotspot interface only, answering every name with `10.42.0.1` so phones open the page.
- `/etc/nyx-manager/setup.env` (`0600`) holds `SETUP_SSID`, `SETUP_CLAIMED` and `SETUP_IP`.
- NetworkManager profiles: `nyx-setup` (the hotspot, never autoconnect) and `nyx-wifi-<hash>` (joined networks, written as private keyfiles). Saved profiles from the previous setup are reused.

## Page and API

- Served only while the hotspot is active, only on port 80 from `10.42.0.0/24`, and only if the `Host` is `10.42.0.1`. Other hosts get a redirect to the page.
- The page is one self-contained HTML file.
- `POST /api/login`, `/api/password`, `/api/join`, `/api/scan`, `/api/finish`, `/api/password`: JSON only, same `Origin` (`http://10.42.0.1` or with `:80`), max 2048 bytes.
- `POST /api/password` creates the password only while there is none. The session is an `HttpOnly`, `SameSite=Strict` cookie.
- Setup network names are never inserted as HTML. They are stored in NetworkManager profiles as byte values, so quotes, newlines or an SSID starting with `-` cannot change another setting or reach another command.

## Install and diagnostics

```bash
sudo bash deployment/onboarding/install.sh
sudo nyx-onboard label       # hotspot name and QR code
sudo nyx-onboard open        # open hotspot now without dropping the current Wi-Fi
sudo bash deployment/onboarding/install.sh uninstall
journalctl -u nyx-onboard -t nyx-wifi
```

Install needs `dnsmasq` and `iw`; `nft` and `qrencode` are optional.

## Security

- The hotspot is open and the page is plain HTTP: someone nearby who is listening can read the Nyx-Pi and Wi-Fi passwords typed on it.
- Until the password is chosen, anyone in range can choose it.
- Sign-in attempts share the web app's rate limit, so someone guessing on the hotspot also delays the owner's sign-in.

## Tested and untested

- Offline unit tests (`tests.py`): parsing, channels, password rules, profiles, when the hotspot opens and closes, and the sign-in rules.
- `lab.py`: end-to-end on simulated radios at 2.4 GHz, with a stand-in for the web app.
- On a real Raspberry Pi 4 with the real web app: one first-time setup from a phone, and the hotspot on 2.4 and 5 GHz. Losing the internet with the router up, the cable case and the SD card reset have not been tried on hardware.
