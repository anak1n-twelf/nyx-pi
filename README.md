# Nyx-Pi

Set up and manage a headless Raspberry Pi 4 from your phone. No screen, keyboard or computer: power it on, join its hotspot, choose a password, and manage it from the browser.

## How it works

1. Power the Pi on. It opens a Wi-Fi hotspot called `NYX-SETUP-XXXX`.
2. Join it with a phone. The setup page opens by itself (or go to `http://10.42.0.1/`).
3. Pick your Wi-Fi. With an Ethernet cable you can skip this step.
4. Choose a password, note the address, and tap **Finish**.
5. Back on your usual network, open `https://<address>:8443/`.

If the internet is lost for 20 seconds, the hotspot comes back and asks for your password, so you can fix the connection from your phone. It closes by itself when the internet returns.

### Setup portal

| Pick a network | Enter its password | Joining |
| :---: | :---: | :---: |
| <img src="docs/screenshots/portal-wifi.png" width="250" alt="List of nearby Wi-Fi networks"> | <img src="docs/screenshots/portal-enter.png" width="250" alt="Wi-Fi password form"> | <img src="docs/screenshots/portal-joining.png" width="250" alt="Connection progress"> |

| Connected: choose your password | With a cable | Later visits |
| :---: | :---: | :---: |
| <img src="docs/screenshots/portal-joined.png" width="250" alt="Connected, with the password form and the Pi's address"> | <img src="docs/screenshots/portal-cable.png" width="250" alt="Address shown when the Pi has Ethernet"> | <img src="docs/screenshots/portal-login.png" width="250" alt="Sign-in form"> |

### Web app

| Overview | Network |
| :---: | :---: |
| <img src="docs/screenshots/web-overview-dark.png" width="420" alt="Overview with CPU, temperature, memory and storage"> | <img src="docs/screenshots/web-network-light.png" width="420" alt="Current network and Wi-Fi scan"> |

| Bluetooth | First visit |
| :---: | :---: |
| <img src="docs/screenshots/web-bluetooth-light.png" width="420" alt="Bluetooth devices"> | <img src="docs/screenshots/web-login-setup-light.png" width="420" alt="Choosing a password"> |

The screenshots use example data. The web app also lists USB devices and has a terminal.

## What is in here

| Folder | Contents |
| --- | --- |
| `deployment/onboarding/` | `nyx-onboard`: the hotspot and setup page (Python, standard library only) |
| `server/`, `terminal/` | Web server and web terminal, written in [Blood](https://blood-lang.org) |
| `web/` | Web app: [Rune](https://github.com/anomalyco/rune) compiled to WebAssembly |
| `deployment/blood/` | Installer, systemd units, nginx site and the network helper for the web app |

## Install

This is done once, by whoever prepares the SD card. Tested on a Raspberry Pi 4 with Omarchy (Arch Linux ARM). Other distributions are untested.

### 1. Packages

```bash
sudo pacman -S --needed networkmanager dnsmasq iw iproute2 nginx openssl sudo python nftables qrencode bluez bluez-utils clang lld
```

NetworkManager must manage the Wi-Fi interface, which has to be `wlan0` (the web app only supports that name), and `nginx.conf` must include `/etc/nginx/conf.d/*.conf` inside `http { }`. `qrencode` is optional. `nftables` is strongly recommended: without it, SSH and every other service on the Pi can be reached from the open hotspot. For the Bluetooth page, also run `sudo systemctl enable --now bluetooth`.

### 2. Build the web app (on Windows)

Needs [rustup](https://rustup.rs) and `wasm-bindgen` 0.2.129:

```powershell
cargo install wasm-bindgen-cli --version 0.2.129 --locked
cd web
.\build.ps1     # if scripts are blocked: powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Copy the repository, including `web/dist`, to the Pi.

### 3. Build the server (on the Pi)

Needs the [Blood](https://blood-lang.org) toolchain 0.0.19. `BLOOD_CPU=cortex-a72` is required on a Pi 4; without it the programs crash with "Illegal instruction".

```bash
export BLOOD_CPU=cortex-a72
export BLOOD_TOOLCHAIN=0.0.19   # newer Blood releases refuse the project without this
(cd server && blood build nyx.main -o nyx-server)
(cd terminal && blood build nyxterm.main -o nyx-terminal)
```

### 4. Install

```bash
mkdir -p release/web
cp -r deployment/blood/. server/nyx-server terminal/nyx-terminal release/
cp -r web/dist release/web/
sudo bash release/install.sh
sudo bash deployment/onboarding/install.sh
```

The first installer creates the `nyx` user and a self-signed certificate if they are missing. The browser warns about that certificate on the first visit. Neither installer changes your current Wi-Fi connection.

To print a sticker with the hotspot's name and QR code: `sudo nyx-onboard label`. To open the hotspot without losing the current connection: `sudo nyx-onboard open`.

### Uninstall

```bash
sudo bash deployment/onboarding/install.sh uninstall
sudo bash release/install.sh uninstall
```

## Forgotten password

Only a hash of the password is stored, so it can't be recovered, but whoever holds the SD card can clear it:

1. Power the Pi off and put the card in a computer.
2. On the boot partition, create an empty file called `nyx-reset` (`nyx-reset.txt` also works).
3. Put the card back and power on. The file is removed and `NYX-SETUP` opens so you can choose a new password.

Saved Wi-Fi networks are kept.

## Security

Read this before using it.

- The setup hotspot is **open** and its page is plain HTTP. Someone nearby who is listening can read the passwords typed there.
- Until a password is chosen, anyone near the Pi, or on the same network, can choose it. Set it up as soon as you power it on.
- The web app gives a terminal on the Pi. It accepts private network addresses and the network it was installed on. Do not expose it to the internet, and do not install it on a network you don't trust.
- The server is built with Blood, which is early pre-alpha and whose cryptography is unaudited.
- To test for internet access the Pi opens a connection to `1.1.1.1`, `8.8.8.8` or `9.9.9.9` on port 443.

## Known limitations

- While the web app joins a Wi-Fi network, its password is briefly visible to other local users in the process list.
- The server has three shared workers, so slow requests can make the web app unresponsive.
- Failed sign-ins share one rate limit, so someone guessing also delays the owner.
- A power cut while the password is being saved can leave it unusable. Use the SD card reset.
- The web app has no request timeouts, and pasting into the web terminal does not work.
- 5 GHz works on the Pi 4 it was tried on; other radios and WPA3-only networks are untested.
- Networks that need a user name (WPA-Enterprise) and WEP are not supported.
- The SD card password reset has not been tried on hardware yet.

## Tests

```bash
python3 deployment/onboarding/tests.py
(cd server && blood test --engine vm)
(cd terminal && blood test --engine vm)
(cd web && cargo test --workspace --locked)
```

`sudo python3 deployment/onboarding/lab.py --throwaway-machine` runs ten end-to-end scenarios with simulated radios. It needs a disposable Linux machine: **never run it on the Pi or on your own computer**.

More detail: [onboarding rules](deployment/config/recovery-network.md) and [server API](docs/WEB-APP.md).

## License

[PolyForm Noncommercial 1.0.0](LICENSE.md): free for personal and other noncommercial use. **Commercial use needs a written license** — [open an issue](https://github.com/anak1n-twelf/nyx-pi/issues) to ask for one. Third-party parts keep their own licenses, listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
