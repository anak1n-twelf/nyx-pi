# Nyx-Pi

Turn a headless Raspberry Pi 4 into a Wi-Fi device you set up from a phone: power it on, join its hotspot, choose a password and manage it from the browser.

## What it does

- **Phone only:** the first time, the Pi opens `NYX-SETUP-XXXX` (no password). Join it and the page appears by itself.
- **Wi-Fi or cable:** pick a network, or plug in Ethernet. Either way the page shows the Pi's address and the link to the web app.
- **One password:** you choose it on that page. From then on the setup page and the web app ask for it.
- **Comes back when needed:** if the internet goes away for 20 seconds, `NYX-SETUP` opens again so you can fix it from the phone.
- **Stays on the hotspot while joining:** the phone sees the result and the new address instead of losing the Pi.
- **Only the page is reachable:** no forwarding, and with `nft` present nothing else on the Pi (SSH included) answers on the hotspot.
- **Management web app:** `https://<address>:8443/` for status, network, Bluetooth, USB and a terminal.

## Preparing the Pi (once, by whoever builds the image)

The owner of the Pi never runs a command: the image ships with the onboarding and the web app installed. Both are needed for the password step. The onboarding needs `wlan0` (or `wlan1`), NetworkManager, Python 3, `iw`, `ip` and `dnsmasq`; `nft` and `qrencode` are optional.

```bash
sudo bash deployment/onboarding/install.sh
sudo nyx-onboard label          # optional: a sticker with the hotspot's name and QR code
```

The installer does not touch the current Wi-Fi connection; re-run it to update. To remove it:

```bash
sudo bash deployment/onboarding/install.sh uninstall
```

## The first visit

1. Power the Pi on and join `NYX-SETUP-XXXX` with a phone. The page opens (or go to `http://10.42.0.1/`).
2. Pick your Wi-Fi. With a cable you can skip this.
3. Choose the Nyx-Pi password and note the link shown.
4. Tap **Finish**, go back to your usual network and open the link.

Later, without internet, the same hotspot comes back and asks for that password. It closes by itself once the internet returns. **Finish** on a network without internet closes it until the connection changes.

**Know this:** the hotspot is open, so someone nearby who is listening could read the passwords typed on it, and until you choose yours anyone near the Pi can choose it. Set it up as soon as you power it on. Details and limits are in [the onboarding reference](deployment/config/recovery-network.md).

## Forgotten password

The password can't be read back (only a hash is stored), but whoever holds the SD card can clear it:

1. Power the Pi off and put the card in a computer.
2. On the boot partition, create an empty file called `nyx-reset` (`nyx-reset.txt` works too).
3. Put the card back and power on. The file is removed, and `NYX-SETUP` opens so you can choose a new password.

Saved Wi-Fi networks and everything else stay as they were.

## The web app

The onboarding talks to it on `127.0.0.1:8090` to create and check the password. Without it, the page only sets up Wi-Fi and asks for no password.

- Build the page on Windows: `web\\build.ps1`.
- On a Raspberry Pi 4 set `BLOOD_CPU=cortex-a72` before building the Blood programs, or they crash with "Illegal instruction":

```bash
export BLOOD_CPU=cortex-a72
(cd server && blood build nyx.main -o nyx-server)
(cd terminal && blood build nyxterm.main -o nyx-terminal)

mkdir -p release/web
cp -r deployment/blood/. server/nyx-server terminal/nyx-terminal templates static release/
cp -r web/dist release/web/
sudo bash release/install.sh
```

Open `https://<address>:8443/` and choose the app password on the first visit. Do it right away: until a password is chosen, anyone on an allowed network can. The web app's nginx site now allows private home/office ranges (`10/8`, `172.16/12`, `192.168/16`) plus the network current at install time, because the Pi may later join another Wi-Fi. To remove: `sudo bash release/install.sh uninstall`.

The legacy Python manager (`app.py`, port 443) is not needed for onboarding; see [the preparation guide](deployment/RASPBERRY-PI.md) if you use its other pages.

## Tests

```bash
python3 deployment/onboarding/tests.py              # 20 offline tests, any Python 3
sudo python3 deployment/onboarding/lab.py --throwaway-machine
```

The second command is an end-to-end lab with simulated radios (`mac80211_hwsim`): a router, the Pi and a phone. It needs a disposable Linux machine with root, systemd, NetworkManager, hostapd, wpa_supplicant, dnsmasq, busybox, iw and curl. **Never run it on the Pi or on your own computer**: it replaces NetworkManager profiles named `nyx-*` and takes over Wi-Fi devices, and it refuses to run on a Raspberry Pi. It exercises ten scenarios (first start, wrong password, join and password creation, restart, router gone and back on another channel, password and channel change, kill with the hotspot open, hotspot on demand, internet lost with the router up, first start with a cable) at 2.4 GHz WPA2. The simulated kernel has no regulatory database, so 5 GHz AP operation remains to be checked on real hardware.

Other test suites: `(cd server && blood test --engine vm)`, `(cd terminal && blood test --engine vm)`, `(cd web && cargo test --workspace --locked)`.

## Limits

- Tested in the simulated lab and designed for a Raspberry Pi 4 with a single Wi-Fi radio supporting one managed and one AP interface on the same channel. The bundled onboarding has not yet been run on the real Pi; validate it there before relying on it.
- Networks that need a user name (WPA-Enterprise) or WEP are listed as unsupported. WPA2, WPA3-only (SAE) and open networks are supported; WPA3-only is untested on hardware.
- Hidden networks work by choosing "Another network" and typing the name.
- No internet is shared with phones on the hotspot. Captive portals are only detected, not filled in for you.
- Logs: `journalctl -u nyx-onboard -t nyx-wifi`.

## Third-party files

OpenMono is under the SIL Open Font License (`web/fonts/OpenMono-OFL.txt`). xterm.js is MIT. Blood, NetworkManager and dnsmasq are not vendored.
