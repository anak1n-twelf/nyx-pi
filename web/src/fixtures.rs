//! Fixture data for native headless snapshots. Never compiled into the wasm build.

use crate::api::*;

pub fn session() -> SessionInfo {
    SessionInfo { authenticated: true, configured: true }
}

pub fn overview() -> Overview {
    Overview {
        device: Device {
            hostname: "nyx-pi".into(),
            display_name: "Nyx-Pi".into(),
            model: "Raspberry Pi 5 Model B Rev 1.0".into(),
            uptime: "2d 4h".into(),
        },
        system: SystemInfo {
            temperature_c: Some(47.6),
            cpu_percent: 12.4,
            ram_used_gb: 0.86,
            ram_total_gb: 7.9,
            ram_percent: 10.9,
            disk_used_gb: 6.2,
            disk_total_gb: 29.1,
            disk_percent: 21.3,
            load: 0.42,
            name: "Debian GNU/Linux 13 (trixie)".into(),
            version: "13".into(),
            kernel: "6.12.47+rpt-rpi-2712".into(),
        },
        network: NetworkInfo {
            connected: true,
            interface: "wlan0".into(),
            ssid: "HomeFibre-5G".into(),
            ipv4: "192.168.1.42".into(),
            gateway: "192.168.1.1".into(),
            dns: "192.168.1.1, 9.9.9.9".into(),
            mac: "d8:3a:dd:5b:10:2e".into(),
            signal_dbm: Some(-52.0),
            signal_percent: Some(96.0),
            frequency_mhz: Some(5180),
            channel: Some(36),
            bitrate: "866 Mbit/s".into(),
        },
        bluetooth: BluetoothSummary {
            powered: true,
            paired_count: 2,
            connected_count: 1,
            paired_names: vec!["MX Keys Mini".into(), "Magic Mouse".into()],
            connected_names: vec!["MX Keys Mini".into()],
        },
        recovery: RecoveryInfo {
            ready: true,
            active: false,
            ssid: "NYX Setup".into(),
            ip: "10.42.0.1".into(),
        },
        services: Services { ssh: true, manager: true, display: true, recovery: true },
    }
}

pub fn network() -> NetworkInfo {
    overview().network
}

pub fn scan() -> Vec<WifiNetwork> {
    vec![
        WifiNetwork { ssid: "HomeFibre-5G".into(), signal: 96, security: "WPA2/WPA3".into(), active: true, saved: true },
        WifiNetwork { ssid: "HomeFibre".into(), signal: 78, security: "WPA2".into(), active: false, saved: true },
        WifiNetwork { ssid: "Studio-Guest".into(), signal: 61, security: "WPA2".into(), active: false, saved: false },
        WifiNetwork { ssid: "Cafe_Nyx".into(), signal: 34, security: "Open".into(), active: false, saved: false },
        WifiNetwork { ssid: "Neighbour-2.4".into(), signal: 22, security: "WPA2".into(), active: false, saved: false },
    ]
}

pub fn bluetooth() -> BtStatus {
    BtStatus {
        powered: true,
        pairable: true,
        discoverable: false,
        devices: vec![
            BtDevice { mac: "F4:73:35:1A:2B:3C".into(), name: "MX Keys Mini".into(), paired: true, trusted: true, connected: true },
            BtDevice { mac: "DC:2C:6E:44:55:66".into(), name: "Magic Mouse".into(), paired: true, trusted: true, connected: false },
            BtDevice { mac: "AC:12:9F:77:88:99".into(), name: "Living Room Speaker".into(), paired: false, trusted: false, connected: false },
            BtDevice { mac: "00:1A:7D:DA:71:13".into(), name: "Pixel 9".into(), paired: false, trusted: false, connected: false },
        ],
    }
}

pub fn usb() -> UsbInfo {
    UsbInfo {
        devices: vec![
            UsbDevice { port: "1-1".into(), name: "SanDisk Ultra Fit".into(), id: "0781:5583".into(), speed_mbps: 480, power_ma: 500, hub: false, internal: false },
            UsbDevice { port: "1-2".into(), name: "Logitech USB Receiver".into(), id: "046d:c52b".into(), speed_mbps: 12, power_ma: 100, hub: false, internal: false },
            UsbDevice { port: "1-2.1".into(), name: "Generic USB Hub".into(), id: "0424:9514".into(), speed_mbps: 480, power_ma: 0, hub: true, internal: false },
        ],
        free_ports: 2,
    }
}

pub fn empty_bluetooth() -> BtStatus {
    BtStatus { powered: true, pairable: true, discoverable: false, devices: Vec::new() }
}

pub fn empty_usb() -> UsbInfo {
    UsbInfo { devices: Vec::new(), free_ports: 4 }
}

/// What the native build answers for a request. The native binary only renders fixtures.
pub fn reply(req: &Request) -> Reply {
    match &req.kind {
        RequestKind::Session => Reply::Session(Ok(session())),
        RequestKind::Login { .. } => Reply::Login(Ok(())),
        RequestKind::Setup { .. } => Reply::Setup { conflict: false, result: Ok(()) },
        RequestKind::Logout => Reply::Logout,
        RequestKind::Overview => Reply::Overview(Ok(overview())),
        RequestKind::System => Reply::System(Ok(overview())),
        RequestKind::Network => Reply::Network(Ok(network())),
        RequestKind::NetworkScan => Reply::NetworkScan(Ok(scan())),
        RequestKind::NetworkConnect { ssid, .. } => Reply::NetworkConnect { ssid: ssid.clone(), result: Ok(()) },
        RequestKind::BtStatus | RequestKind::BtScan => Reply::BtStatus(Ok(bluetooth())),
        RequestKind::BtAction { action, mac } => Reply::BtAction { action, mac: mac.clone(), result: Ok(()) },
        RequestKind::Usb => Reply::Usb(Ok(usb())),
    }
}
