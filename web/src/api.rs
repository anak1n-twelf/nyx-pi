//! Nyx-Pi API types, JSON parsing, and the browser transport. See `docs/WEB-APP.md`.

use rune::rune_json::Value;

pub type Json = Value;

#[derive(Clone, Debug, Default)]
pub struct SessionInfo {
    pub authenticated: bool,
    pub configured: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Device {
    pub hostname: String,
    pub display_name: String,
    pub model: String,
    pub uptime: String,
}

#[derive(Clone, Debug, Default)]
pub struct SystemInfo {
    pub temperature_c: Option<f64>,
    pub cpu_percent: f64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: f64,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_percent: f64,
    pub load: f64,
    pub name: String,
    pub version: String,
    pub kernel: String,
}

#[derive(Clone, Debug, Default)]
pub struct NetworkInfo {
    pub connected: bool,
    pub interface: String,
    pub ssid: String,
    pub ipv4: String,
    pub gateway: String,
    pub dns: String,
    pub mac: String,
    pub signal_dbm: Option<f64>,
    pub signal_percent: Option<f64>,
    pub frequency_mhz: Option<u64>,
    pub channel: Option<u64>,
    pub bitrate: String,
}

#[derive(Clone, Debug, Default)]
pub struct BluetoothSummary {
    pub powered: bool,
    pub paired_count: u64,
    pub connected_count: u64,
    pub paired_names: Vec<String>,
    pub connected_names: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct RecoveryInfo {
    pub ready: bool,
    pub active: bool,
    pub ssid: String,
    pub ip: String,
}

#[derive(Clone, Debug, Default)]
pub struct Services {
    pub ssh: bool,
    pub manager: bool,
    pub display: bool,
    pub recovery: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Overview {
    pub device: Device,
    pub system: SystemInfo,
    pub network: NetworkInfo,
    pub bluetooth: BluetoothSummary,
    pub recovery: RecoveryInfo,
    pub services: Services,
}

#[derive(Clone, Debug, Default)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u64,
    pub security: String,
    pub active: bool,
    pub saved: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BtDevice {
    pub mac: String,
    pub name: String,
    pub paired: bool,
    pub trusted: bool,
    pub connected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BtStatus {
    pub powered: bool,
    pub pairable: bool,
    pub discoverable: bool,
    pub devices: Vec<BtDevice>,
}

#[derive(Clone, Debug, Default)]
pub struct UsbDevice {
    pub port: String,
    pub name: String,
    pub id: String,
    pub speed_mbps: u64,
    pub power_ma: u64,
    pub hub: bool,
    pub internal: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UsbInfo {
    pub devices: Vec<UsbDevice>,
    pub free_ports: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiError {
    Unauthorized,
    Message(String),
}

impl ApiError {
    pub fn text(&self) -> String {
        match self {
            Self::Unauthorized => "Your session ended. Sign in again.".to_string(),
            Self::Message(m) => m.clone(),
        }
    }
}

// ---------------------------------------------------------------- requests

#[derive(Clone, Debug)]
pub enum RequestKind {
    Session,
    Login { password: String },
    Setup { password: String },
    Logout,
    Overview,
    System,
    Network,
    NetworkScan,
    NetworkConnect { ssid: String, password: String },
    BtStatus,
    BtScan,
    BtAction { action: &'static str, mac: String },
    Usb,
}

#[derive(Clone, Debug)]
pub struct Request {
    pub kind: RequestKind,
}

impl Request {
    pub fn new(kind: RequestKind) -> Self {
        Self { kind }
    }

    pub fn method(&self) -> &'static str {
        match self.kind {
            RequestKind::Session
            | RequestKind::Overview
            | RequestKind::System
            | RequestKind::Network
            | RequestKind::BtStatus
            | RequestKind::Usb => "GET",
            _ => "POST",
        }
    }

    pub fn path(&self) -> &'static str {
        match self.kind {
            RequestKind::Session => "/api/session",
            RequestKind::Login { .. } => "/api/login",
            RequestKind::Setup { .. } => "/api/setup",
            RequestKind::Logout => "/api/logout",
            RequestKind::Overview | RequestKind::System => "/api/overview",
            RequestKind::Network => "/api/network/status",
            RequestKind::NetworkScan => "/api/network/scan",
            RequestKind::NetworkConnect { .. } => "/api/network/connect",
            RequestKind::BtStatus => "/api/bluetooth/status",
            RequestKind::BtScan => "/api/bluetooth/scan",
            RequestKind::BtAction { action: "pair", .. } => "/api/bluetooth/pair",
            RequestKind::BtAction { action: "connect", .. } => "/api/bluetooth/connect",
            RequestKind::BtAction { action: "disconnect", .. } => "/api/bluetooth/disconnect",
            RequestKind::BtAction { .. } => "/api/bluetooth/forget",
            RequestKind::Usb => "/api/usb",
        }
    }

    /// JSON body for POST requests; `None` for GET.
    pub fn body(&self) -> Option<String> {
        match &self.kind {
            RequestKind::Login { password } | RequestKind::Setup { password } => Some(json_obj(&[("password", json_str(password))])),
            RequestKind::NetworkConnect { ssid, password } => {
                Some(json_obj(&[("ssid", json_str(ssid)), ("password", json_str(password))]))
            }
            RequestKind::BtAction { mac, .. } => Some(json_obj(&[("mac", json_str(mac))])),
            RequestKind::Logout | RequestKind::NetworkScan | RequestKind::BtScan => Some("{}".to_string()),
            _ => None,
        }
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_obj(entries: &[(&str, String)]) -> String {
    let mut out = String::from("{");
    for (i, (k, v)) in entries.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_str(k));
        out.push(':');
        out.push_str(v);
    }
    out.push('}');
    out
}

// ---------------------------------------------------------------- replies

#[derive(Debug)]
pub enum Reply {
    Session(Result<SessionInfo, ApiError>),
    Login(Result<(), ApiError>),
    Setup { conflict: bool, result: Result<(), ApiError> },
    Logout,
    Overview(Result<Overview, ApiError>),
    System(Result<Overview, ApiError>),
    Network(Result<NetworkInfo, ApiError>),
    NetworkScan(Result<Vec<WifiNetwork>, ApiError>),
    NetworkConnect { ssid: String, result: Result<(), ApiError> },
    BtStatus(Result<BtStatus, ApiError>),
    BtAction { action: &'static str, mac: String, result: Result<(), ApiError> },
    Usb(Result<UsbInfo, ApiError>),
}

// ---------------------------------------------------------------- parsing

fn null() -> &'static Value {
    static N: Value = Value::Null;
    &N
}

fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(null())
}

fn str_of(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn f64_of(v: &Value) -> Option<f64> {
    match v {
        Value::Float(f) => Some(*f),
        Value::Int(i) => Some(*i as f64),
        Value::Uint(u) => Some(*u as f64),
        _ => None,
    }
}

fn u64_of(v: &Value) -> Option<u64> {
    match v {
        Value::Uint(u) => Some(*u),
        Value::Int(i) if *i >= 0 => Some(*i as u64),
        Value::Float(f) if *f >= 0.0 => Some(*f as u64),
        _ => None,
    }
}

fn bool_of(v: &Value) -> bool {
    matches!(v, Value::Bool(true))
}

fn string_list(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(str_of).collect()).unwrap_or_default()
}

pub fn parse_session(v: &Value) -> SessionInfo {
    SessionInfo { authenticated: bool_of(field(v, "authenticated")), configured: bool_of(field(v, "configured")) }
}

pub fn parse_network(v: &Value) -> NetworkInfo {
    NetworkInfo {
        connected: bool_of(field(v, "connected")),
        interface: str_of(field(v, "interface")),
        ssid: str_of(field(v, "ssid")),
        ipv4: str_of(field(v, "ipv4")),
        gateway: str_of(field(v, "gateway")),
        dns: str_of(field(v, "dns")),
        mac: str_of(field(v, "mac")),
        signal_dbm: f64_of(field(v, "signal_dbm")),
        signal_percent: f64_of(field(v, "signal_percent")),
        frequency_mhz: u64_of(field(v, "frequency_mhz")),
        channel: u64_of(field(v, "channel")),
        bitrate: str_of(field(v, "bitrate")),
    }
}

pub fn parse_overview(v: &Value) -> Overview {
    let device = field(v, "device");
    let system = field(v, "system");
    let bluetooth = field(v, "bluetooth");
    let recovery = field(v, "recovery");
    let services = field(v, "services");
    Overview {
        device: Device {
            hostname: str_of(field(device, "hostname")),
            display_name: str_of(field(device, "display_name")),
            model: str_of(field(device, "model")),
            uptime: str_of(field(device, "uptime")),
        },
        system: SystemInfo {
            temperature_c: f64_of(field(system, "temperature_c")),
            cpu_percent: f64_of(field(system, "cpu_percent")).unwrap_or(0.0),
            ram_used_gb: f64_of(field(system, "ram_used_gb")).unwrap_or(0.0),
            ram_total_gb: f64_of(field(system, "ram_total_gb")).unwrap_or(0.0),
            ram_percent: f64_of(field(system, "ram_percent")).unwrap_or(0.0),
            disk_used_gb: f64_of(field(system, "disk_used_gb")).unwrap_or(0.0),
            disk_total_gb: f64_of(field(system, "disk_total_gb")).unwrap_or(0.0),
            disk_percent: f64_of(field(system, "disk_percent")).unwrap_or(0.0),
            load: f64_of(field(system, "load")).unwrap_or(0.0),
            name: str_of(field(system, "name")),
            version: str_of(field(system, "version")),
            kernel: str_of(field(system, "kernel")),
        },
        network: parse_network(field(v, "network")),
        bluetooth: BluetoothSummary {
            powered: bool_of(field(bluetooth, "powered")),
            paired_count: u64_of(field(bluetooth, "paired_count")).unwrap_or(0),
            connected_count: u64_of(field(bluetooth, "connected_count")).unwrap_or(0),
            paired_names: string_list(field(bluetooth, "paired_names")),
            connected_names: string_list(field(bluetooth, "connected_names")),
        },
        recovery: RecoveryInfo {
            ready: bool_of(field(recovery, "ready")),
            active: bool_of(field(recovery, "active")),
            ssid: str_of(field(recovery, "ssid")),
            ip: str_of(field(recovery, "ip")),
        },
        services: Services {
            ssh: bool_of(field(services, "ssh")),
            manager: bool_of(field(services, "manager")),
            display: bool_of(field(services, "display")),
            recovery: bool_of(field(services, "recovery")),
        },
    }
}

pub fn parse_network_scan(v: &Value) -> Vec<WifiNetwork> {
    field(v, "networks")
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|n| WifiNetwork {
                    ssid: str_of(field(n, "ssid")),
                    signal: u64_of(field(n, "signal")).unwrap_or(0),
                    security: {
                        let s = str_of(field(n, "security"));
                        if s.is_empty() { "Open".to_string() } else { s }
                    },
                    active: bool_of(field(n, "active")),
                    saved: bool_of(field(n, "saved")),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_bt_status(v: &Value) -> BtStatus {
    let devices = field(v, "devices")
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|d| BtDevice {
                    mac: str_of(field(d, "mac")),
                    name: str_of(field(d, "name")),
                    paired: bool_of(field(d, "paired")),
                    trusted: bool_of(field(d, "trusted")),
                    connected: bool_of(field(d, "connected")),
                })
                .collect()
        })
        .unwrap_or_default();
    BtStatus {
        powered: bool_of(field(v, "powered")),
        pairable: bool_of(field(v, "pairable")),
        discoverable: bool_of(field(v, "discoverable")),
        devices,
    }
}

pub fn parse_usb(v: &Value) -> UsbInfo {
    let devices = field(v, "devices")
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|d| UsbDevice {
                    port: str_of(field(d, "port")),
                    name: str_of(field(d, "name")),
                    id: str_of(field(d, "id")),
                    speed_mbps: u64_of(field(d, "speed_mbps")).unwrap_or(0),
                    power_ma: u64_of(field(d, "power_ma")).unwrap_or(0),
                    hub: bool_of(field(d, "hub")),
                    internal: bool_of(field(d, "internal")),
                })
                .collect()
        })
        .unwrap_or_default();
    UsbInfo { devices, free_ports: u64_of(field(v, "free_ports")).unwrap_or(0) }
}

fn error_text(status: u16, body: &str) -> ApiError {
    if status == 401 {
        return ApiError::Unauthorized;
    }
    if let Ok(v) = rune::rune_json::parse_owned(body) {
        let msg = str_of(field(&v, "error"));
        if !msg.is_empty() {
            return ApiError::Message(msg);
        }
    }
    ApiError::Message(format!("The Pi answered with status {status}."))
}

fn ok_field(status: u16, body: &str) -> Result<(), ApiError> {
    if !(200..300).contains(&status) {
        return Err(error_text(status, body));
    }
    if let Ok(v) = rune::rune_json::parse_owned(body) {
        if matches!(field(&v, "ok"), Value::Bool(false)) {
            let msg = str_of(field(&v, "error"));
            return Err(ApiError::Message(if msg.is_empty() { "The Pi could not complete that request.".to_string() } else { msg }));
        }
    }
    Ok(())
}

/// Turn an HTTP status and body into the typed reply for `kind`.
pub fn parse_reply(kind: &RequestKind, status: u16, body: &str) -> Reply {
    match kind {
        RequestKind::Session => Reply::Session(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_session(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::Login { .. } => Reply::Login(if status == 200 {
            Ok(())
        } else if status == 401 {
            Err(ApiError::Unauthorized)
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::Setup { .. } => Reply::Setup {
            conflict: status == 409,
            result: if status == 200 { Ok(()) } else { Err(error_text(status, body)) },
        },
        RequestKind::Logout => Reply::Logout,
        RequestKind::Overview => Reply::Overview(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_overview(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::System => Reply::System(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_overview(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::Network => Reply::Network(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_network(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::NetworkScan => Reply::NetworkScan(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_network_scan(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::NetworkConnect { ssid, .. } => {
            Reply::NetworkConnect { ssid: ssid.clone(), result: ok_field(status, body) }
        }
        RequestKind::BtStatus => Reply::BtStatus(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_bt_status(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::BtScan => Reply::BtStatus(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_bt_status(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
        RequestKind::BtAction { action, mac } => {
            Reply::BtAction { action, mac: mac.clone(), result: ok_field(status, body) }
        }
        RequestKind::Usb => Reply::Usb(if (200..300).contains(&status) {
            rune::rune_json::parse_owned(body).map(|v| parse_usb(&v)).map_err(|_| ApiError::Message("The Pi sent an unexpected answer.".to_string()))
        } else {
            Err(error_text(status, body))
        }),
    }
}

#[cfg(target_arch = "wasm32")]
pub mod web {
    //! Browser transport: same-origin fetch with the session cookie, `X-Nyx: 1` on POST.

    use super::*;
    use js_sys::futures::JsFuture;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use web_sys::{Headers, RequestCredentials, RequestInit, Response};

    pub async fn execute(req: Request) -> Reply {
        let kind = req.kind.clone();
        match run_fetch(&req).await {
            Ok((status, body)) => parse_reply(&kind, status, &body),
            Err(message) => failed(&kind, ApiError::Message(message)),
        }
    }

    fn failed(kind: &RequestKind, err: ApiError) -> Reply {
        match kind {
            RequestKind::Session => Reply::Session(Err(err)),
            RequestKind::Login { .. } => Reply::Login(Err(err)),
            RequestKind::Setup { .. } => Reply::Setup { conflict: false, result: Err(err) },
            RequestKind::Logout => Reply::Logout,
            RequestKind::Overview => Reply::Overview(Err(err)),
            RequestKind::System => Reply::System(Err(err)),
            RequestKind::Network => Reply::Network(Err(err)),
            RequestKind::NetworkScan => Reply::NetworkScan(Err(err)),
            RequestKind::NetworkConnect { ssid, .. } => Reply::NetworkConnect { ssid: ssid.clone(), result: Err(err) },
            RequestKind::BtStatus | RequestKind::BtScan => Reply::BtStatus(Err(err)),
            RequestKind::BtAction { action, mac } => Reply::BtAction { action, mac: mac.clone(), result: Err(err) },
            RequestKind::Usb => Reply::Usb(Err(err)),
        }
    }

    async fn run_fetch(req: &Request) -> Result<(u16, String), String> {
        let window = web_sys::window().ok_or_else(|| "No browser window.".to_string())?;
        let headers = Headers::new().map_err(|_| "Could not build request headers.".to_string())?;
        headers.set("Accept", "application/json").map_err(|_| "Could not build request headers.".to_string())?;
        let method = req.method();
        let body = req.body();
        if method == "POST" {
            headers.set("Content-Type", "application/json").map_err(|_| "Could not build request headers.".to_string())?;
            headers.set("X-Nyx", "1").map_err(|_| "Could not build request headers.".to_string())?;
        }
        let init = RequestInit::new();
        init.set_method(method);
        init.set_headers_headers(&headers);
        init.set_credentials(RequestCredentials::SameOrigin);
        if let Some(body) = &body {
            init.set_body(&JsValue::from_str(body));
        }
        let promise = window
            .fetch_with_str_and_init(req.path(), &init);
        let resp: Response = JsFuture::from(promise)
            .await
            .map_err(|_| "Could not reach the Pi. Check the connection and try again.".to_string())?
            .dyn_into()
            .map_err(|_| "The Pi sent an unexpected answer.".to_string())?;
        let status = resp.status();
        let text_promise = resp.text().map_err(|_| "Could not read the answer from the Pi.".to_string())?;
        let body = JsFuture::from(text_promise)
            .await
            .map_err(|_| "Could not read the answer from the Pi.".to_string())?
            .as_string()
            .unwrap_or_default();
        Ok((status, body))
    }
}
