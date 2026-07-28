# Nyx-Pi

**Remote Raspberry Pi Management & Self-Recovery Appliance**

Nyx-Pi turns a headless Raspberry Pi into a locally managed network appliance with a web dashboard, physical status display, browser terminal, Bluetooth management and an emergency Wi-Fi Recovery system.

## Current working features

### Web Dashboard
- CPU usage
- CPU temperature
- Memory
- Storage
- Uptime
- Network status
- Service health
- Glass management interface

### Network
- Current SSID
- IPv4 address
- Gateway
- DNS
- Signal
- Frequency
- Channel
- Nearby Wi-Fi scanning

### Self-Recovery Wi-Fi

Nyx-Pi is designed so that loss of the normal Wi-Fi connection does not make the device permanently inaccessible.

Recovery flow:

    Normal Wi-Fi
         |
         v
    Connection lost
         |
         v
    Recovery watchdog
         |
         v
    NYX-SETUP access point
         |
         v
    10.42.0.1
         |
         v
    Captive portal
         |
         v
    Select new Wi-Fi
         |
         v
    Normal network restored

The Wi-Fi radio itself is protected from being disabled remotely.

### Wi-Fi Radio Guard

`nyx-wifi-radio-guard.service`

The guard ensures that the physical Wi-Fi radio remains enabled so Recovery Mode can always use wlan0.

### Bluetooth
- Live BlueZ discovery
- Pair
- Connect
- Disconnect
- Forget
- Interactive bluetoothctl session

### Browser Terminal
- Real PTY
- Bash
- xterm.js
- Runs as the unprivileged `nyx` user

### Physical Display

Tested hardware:

- 3.5-inch SPI TFT
- 480×320
- ILI9486
- DRM framebuffer
- Raspberry Pi GPIO/SPI

Display information includes:

- Hostname
- IP
- Wi-Fi
- QR code
- SSH
- Bluetooth
- CPU temperature
- Memory
- Recovery status

When Recovery Mode is active, the physical screen displays the Recovery SSID, password and IP address.

## Tested hardware

- Raspberry Pi 4 Model B Rev 1.5
- 8 GB RAM
- Raspberry Pi OS Lite 64-bit
- Generic ILI9486 3.5-inch SPI TFT

## Important services

- `nyx-manager.service`
- `nyx-display.service`
- `nyx-wifi-watchdog.service`
- `nyx-wifi-radio-guard.service`

## Recovery address

    http://10.42.0.1/setup

Actual Recovery credentials are intentionally excluded from this repository.

## Current status

Early working prototype.

The complete Recovery workflow has been successfully tested on real hardware:

    Wi-Fi disconnected
      → Recovery AP activated
      → captive portal loaded
      → Wi-Fi selected
      → normal network restored
