# Nyx-Pi Recovery Network

NetworkManager profile:

    nyx-setup

Expected configuration:

    connection.autoconnect=no
    802-11-wireless.mode=ap
    ipv4.method=shared
    ipv4.addresses=10.42.0.1/24
    ipv6.method=disabled

Recovery credentials live locally in:

    /etc/nyx-manager/setup.env

The real credentials must never be committed to GitHub.

## Recovery flow

    Normal Wi-Fi
         |
         v
    Connectivity lost
         |
         v
    Wi-Fi watchdog detects failure
         |
         v
    NYX-SETUP Recovery AP
         |
         v
    Captive portal /setup
         |
         v
    User selects Wi-Fi
         |
         v
    Normal connectivity restored
