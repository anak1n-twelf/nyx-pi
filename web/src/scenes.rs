//! Native-only snapshot scenes (`--scene <name>`). All data comes from `fixtures`; this module
//! is never compiled into the wasm build.

use crate::api::*;
use crate::app::{Load, Page, Phase, SessionPhase, State};
use crate::fixtures;
use crate::theme::*;

const ERR: &str = "Could not reach the Pi. Check the connection and try again.";

fn base(dark: bool, accent: Accent) -> State {
    let mut s = State::new();
    s.session_phase = SessionPhase::Ready;
    s.configured = true;
    s.authenticated = true;
    s.theme = if dark { ThemeChoice::Dark } else { ThemeChoice::Light };
    s.accent = accent;
    s.overview = Load::ready(fixtures::overview());
    s.network = Load::ready(fixtures::network());
    s.bt = Load::ready(fixtures::bluetooth());
    s.usb = Load::ready(fixtures::usb());
    s.system = Load::ready(fixtures::overview());
    s
}

fn login_base(dark: bool) -> State {
    let mut s = State::new();
    s.session_phase = SessionPhase::Ready;
    s.configured = true;
    s.authenticated = false;
    s.theme = if dark { ThemeChoice::Dark } else { ThemeChoice::Light };
    s
}

/// `--fixture` on the native binary: start signed in with fixture data.
pub fn apply_fixture(s: &mut State) {
    let dark = s.theme == ThemeChoice::Dark;
    let accent = s.accent;
    *s = base(dark, accent);
}

fn failed<T>(error: &str) -> Load<T> {
    Load { phase: Phase::Error, data: None, error: error.to_string(), inflight: false }
}

// ---- overview
fn overview_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Overview; }
fn overview_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Overview; }
fn overview_violet_dark(s: &mut State) { *s = base(true, Accent::Violet); s.page = Page::Overview; }
fn overview_green_light(s: &mut State) { *s = base(false, Accent::Green); s.page = Page::Overview; }
fn overview_amber_dark(s: &mut State) { *s = base(true, Accent::Amber); s.page = Page::Overview; }
fn overview_amber_light(s: &mut State) { *s = base(false, Accent::Amber); s.page = Page::Overview; }
fn overview_violet_light(s: &mut State) { *s = base(false, Accent::Violet); s.page = Page::Overview; }
fn overview_green_dark(s: &mut State) { *s = base(true, Accent::Green); s.page = Page::Overview; }
fn overview_loading_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.overview = Load::new(); st.overview.inflight = true; st.page = Page::Overview; *s = st; }
fn overview_loading_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.overview = Load::new(); st.overview.inflight = true; st.page = Page::Overview; *s = st; }
fn overview_error_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.overview = failed(ERR); st.page = Page::Overview; *s = st; }
fn overview_error_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.overview = failed(ERR); st.page = Page::Overview; *s = st; }
fn overview_offline_light(s: &mut State) {
    let mut st = base(false, Accent::Blue);
    let mut o = fixtures::overview();
    o.network.connected = false;
    o.network.ssid = String::new();
    o.network.ipv4 = String::new();
    o.bluetooth.powered = false;
    o.bluetooth.connected_count = 0;
    o.bluetooth.connected_names.clear();
    st.overview = Load::ready(o);
    st.page = Page::Overview;
    *s = st;
}
fn overview_offline_dark(s: &mut State) {
    let mut st = base(true, Accent::Blue);
    let mut o = fixtures::overview();
    o.network.connected = false;
    o.network.ssid = String::new();
    o.network.ipv4 = String::new();
    o.bluetooth.powered = false;
    o.bluetooth.connected_count = 0;
    o.bluetooth.connected_names.clear();
    st.overview = Load::ready(o);
    st.page = Page::Overview;
    *s = st;
}

// ---- network
fn network_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Network; }
fn network_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Network; }
fn network_scan_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Network; s.scan = Some(fixtures::scan()); }
fn network_scan_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Network; s.scan = Some(fixtures::scan()); }
fn network_empty_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Network; s.scan = Some(Vec::new()); }
fn network_empty_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Network; s.scan = Some(Vec::new()); }
fn network_scanning_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Network; s.scan = Some(fixtures::scan()); s.scan_busy = true; }
fn network_scanning_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Network; s.scan = Some(fixtures::scan()); s.scan_busy = true; }
fn network_dialog_light(s: &mut State) { *s = network_dialog_state(false); }
fn network_dialog_dark(s: &mut State) { *s = network_dialog_state(true); }
fn network_dialog_open_light(s: &mut State) { let mut st = network_dialog_state(false); st.wifi_target = Some(fixtures::scan().into_iter().find(|n| n.ssid == "Cafe_Nyx").unwrap()); *s = st; }
fn network_dialog_open_dark(s: &mut State) { let mut st = network_dialog_state(true); st.wifi_target = Some(fixtures::scan().into_iter().find(|n| n.ssid == "Cafe_Nyx").unwrap()); *s = st; }
fn network_dialog_error_dark(s: &mut State) { let mut st = network_dialog_state(true); st.wifi_error = Some("Wrong password. Try again.".to_string()); *s = st; }
fn network_dialog_error_light(s: &mut State) { let mut st = network_dialog_state(false); st.wifi_error = Some("Wrong password. Try again.".to_string()); *s = st; }
fn network_loading_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.network = Load::new(); st.network.inflight = true; st.page = Page::Network; *s = st; }
fn network_loading_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.network = Load::new(); st.network.inflight = true; st.page = Page::Network; *s = st; }
fn network_error_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.network = failed(ERR); st.page = Page::Network; *s = st; }
fn network_error_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.network = failed(ERR); st.page = Page::Network; *s = st; }
fn network_offline_dark(s: &mut State) {
    let mut st = base(true, Accent::Blue);
    let n = NetworkInfo { connected: false, interface: "wlan0".into(), ..NetworkInfo::default() };
    st.network = Load::ready(n);
    st.page = Page::Network;
    st.scan = Some(offline_scan());
    *s = st;
}
fn network_offline_light(s: &mut State) {
    let mut st = base(false, Accent::Blue);
    let n = NetworkInfo { connected: false, interface: "wlan0".into(), ..NetworkInfo::default() };
    st.network = Load::ready(n);
    st.page = Page::Network;
    st.scan = Some(offline_scan());
    *s = st;
}

fn offline_scan() -> Vec<WifiNetwork> {
    fixtures::scan().into_iter().map(|mut n| { n.active = false; n }).collect()
}

fn network_dialog_state(dark: bool) -> State {
    let mut st = base(dark, Accent::Blue);
    st.page = Page::Network;
    st.scan = Some(fixtures::scan());
    st.wifi_target = Some(fixtures::scan().into_iter().find(|n| n.ssid == "Studio-Guest").unwrap());
    st.wifi_dialog = true;
    st.wifi_notice = None;
    st
}

// ---- bluetooth
fn bt_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Bluetooth; }
fn bt_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Bluetooth; }
fn bt_empty_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.bt = Load::ready(fixtures::empty_bluetooth()); st.page = Page::Bluetooth; *s = st; }
fn bt_empty_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.bt = Load::ready(fixtures::empty_bluetooth()); st.page = Page::Bluetooth; *s = st; }
fn bt_off_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.bt = Load::ready(BtStatus { powered: false, pairable: false, discoverable: false, devices: Vec::new() }); st.page = Page::Bluetooth; *s = st; }
fn bt_off_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.bt = Load::ready(BtStatus { powered: false, pairable: false, discoverable: false, devices: Vec::new() }); st.page = Page::Bluetooth; *s = st; }
fn bt_scanning_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.bt_scanning = true; st.bt_notice = Some("Scanning for devices. This can take about 10 seconds.".into()); st.page = Page::Bluetooth; *s = st; }
fn bt_scanning_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.bt_scanning = true; st.bt_notice = Some("Scanning for devices. This can take about 10 seconds.".into()); st.page = Page::Bluetooth; *s = st; }
fn bt_scanning_empty_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.bt = Load::ready(fixtures::empty_bluetooth()); st.bt_scanning = true; st.page = Page::Bluetooth; *s = st; }
fn bt_scanning_empty_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.bt = Load::ready(fixtures::empty_bluetooth()); st.bt_scanning = true; st.page = Page::Bluetooth; *s = st; }
fn bt_forget_light(s: &mut State) { *s = bt_forget_state(false); }
fn bt_forget_dark(s: &mut State) { *s = bt_forget_state(true); }
fn bt_forget_state(dark: bool) -> State {
    let mut st = base(dark, Accent::Blue);
    st.page = Page::Bluetooth;
    st.bt_forget_target = Some(fixtures::bluetooth().devices.into_iter().next().unwrap());
    st
}
fn bt_busy_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.page = Page::Bluetooth; st.bt_action = Some(("DC:2C:6E:44:55:66".into(), "connect")); st.bt_notice = Some("Connecting…".into()); *s = st; }
fn bt_busy_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.page = Page::Bluetooth; st.bt_action = Some(("DC:2C:6E:44:55:66".into(), "connect")); st.bt_notice = Some("Connecting…".into()); *s = st; }
fn bt_error_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.page = Page::Bluetooth; st.bt_error = Some("The device refused the pairing request. Put it in pairing mode and try again.".into()); *s = st; }
fn bt_error_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.page = Page::Bluetooth; st.bt_error = Some("The device refused the pairing request. Put it in pairing mode and try again.".into()); *s = st; }
fn bt_loading_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.bt = Load::new(); st.bt.inflight = true; st.page = Page::Bluetooth; *s = st; }
fn bt_loading_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.bt = Load::new(); st.bt.inflight = true; st.page = Page::Bluetooth; *s = st; }
fn bt_load_error_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.bt = failed(ERR); st.page = Page::Bluetooth; *s = st; }
fn bt_load_error_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.bt = failed(ERR); st.page = Page::Bluetooth; *s = st; }

// ---- usb
fn usb_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Usb; }
fn usb_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Usb; }
fn usb_empty_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.usb = Load::ready(fixtures::empty_usb()); st.page = Page::Usb; *s = st; }
fn usb_empty_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.usb = Load::ready(fixtures::empty_usb()); st.page = Page::Usb; *s = st; }
fn usb_loading_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.usb = Load::new(); st.usb.inflight = true; st.page = Page::Usb; *s = st; }
fn usb_loading_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.usb = Load::new(); st.usb.inflight = true; st.page = Page::Usb; *s = st; }
fn usb_error_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.usb = failed(ERR); st.page = Page::Usb; *s = st; }
fn usb_error_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.usb = failed(ERR); st.page = Page::Usb; *s = st; }

// ---- terminal
fn terminal_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::Terminal; }
fn terminal_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::Terminal; }

// ---- system
fn system_light(s: &mut State) { *s = base(false, Accent::Blue); s.page = Page::System; }
fn system_dark(s: &mut State) { *s = base(true, Accent::Blue); s.page = Page::System; }
fn system_loading_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.system = Load::new(); st.system.inflight = true; st.page = Page::System; *s = st; }
fn system_loading_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.system = Load::new(); st.system.inflight = true; st.page = Page::System; *s = st; }
fn system_error_dark(s: &mut State) { let mut st = base(true, Accent::Blue); st.system = failed(ERR); st.page = Page::System; *s = st; }
fn system_error_light(s: &mut State) { let mut st = base(false, Accent::Blue); st.system = failed(ERR); st.page = Page::System; *s = st; }
fn system_hot_light(s: &mut State) {
    let mut st = base(false, Accent::Blue);
    let mut o = fixtures::overview();
    o.system.temperature_c = Some(81.2);
    o.system.cpu_percent = 94.0;
    o.system.ram_percent = 92.0;
    o.services.ssh = false;
    o.services.display = false;
    o.recovery.active = true;
    st.system = Load::ready(o);
    st.page = Page::System;
    *s = st;
}
fn system_hot_dark(s: &mut State) {
    let mut st = base(true, Accent::Blue);
    let mut o = fixtures::overview();
    o.system.temperature_c = Some(81.2);
    o.system.cpu_percent = 94.0;
    o.system.ram_percent = 92.0;
    o.services.ssh = false;
    o.services.display = false;
    o.recovery.active = true;
    st.system = Load::ready(o);
    st.page = Page::System;
    *s = st;
}

// ---- login
fn login_light(s: &mut State) { *s = login_base(false); }
fn login_dark(s: &mut State) { *s = login_base(true); }
fn login_typed_light(s: &mut State) { let mut st = login_base(false); st.password.text = "secretpass".into(); *s = st; }
fn login_typed_dark(s: &mut State) { let mut st = login_base(true); st.password.text = "secretpass".into(); *s = st; }
fn login_error_light(s: &mut State) { let mut st = login_base(false); st.login_error = Some("Wrong password. Try again.".into()); *s = st; }
fn login_error_dark(s: &mut State) { let mut st = login_base(true); st.login_error = Some("Wrong password. Try again.".into()); *s = st; }
fn login_429_light(s: &mut State) { let mut st = login_base(false); st.login_error = Some("Too many attempts. Wait a minute and try again.".into()); *s = st; }
fn login_429_dark(s: &mut State) { let mut st = login_base(true); st.login_error = Some("Too many attempts. Wait a minute and try again.".into()); *s = st; }
fn login_notice_dark(s: &mut State) { let mut st = login_base(true); st.login_notice = Some("Your session ended. Sign in again.".into()); *s = st; }
fn login_notice_light(s: &mut State) { let mut st = login_base(false); st.login_notice = Some("Your session ended. Sign in again.".into()); *s = st; }
fn login_setup_light(s: &mut State) { let mut st = login_base(false); st.configured = false; *s = st; }
fn login_setup_dark(s: &mut State) { let mut st = login_base(true); st.configured = false; *s = st; }
fn login_setup_error_light(s: &mut State) { let mut st = login_base(false); st.configured = false; st.setup_error = Some("Use at least 10 characters.".into()); *s = st; }
fn login_setup_error_dark(s: &mut State) { let mut st = login_base(true); st.configured = false; st.setup_error = Some("The passwords do not match.".into()); *s = st; }
fn login_setup_busy_dark(s: &mut State) { let mut st = login_base(true); st.configured = false; st.setup_busy = true; *s = st; }
fn login_checking_light(s: &mut State) { let mut st = State::new(); st.session_phase = SessionPhase::Checking; st.theme = ThemeChoice::Light; *s = st; }
fn login_checking_dark(s: &mut State) { let mut st = State::new(); st.session_phase = SessionPhase::Checking; st.theme = ThemeChoice::Dark; *s = st; }
fn login_offline_light(s: &mut State) { let mut st = login_base(false); st.session_phase = SessionPhase::Error; st.session_error = ERR.into(); *s = st; }
fn login_offline_dark(s: &mut State) { let mut st = login_base(true); st.session_phase = SessionPhase::Error; st.session_error = ERR.into(); *s = st; }

pub const SCENES: &[(&str, fn(&mut State))] = &[
    ("overview-light", overview_light),
    ("overview-dark", overview_dark),
    ("overview-violet-light", overview_violet_light),
    ("overview-violet-dark", overview_violet_dark),
    ("overview-green-light", overview_green_light),
    ("overview-green-dark", overview_green_dark),
    ("overview-amber-light", overview_amber_light),
    ("overview-amber-dark", overview_amber_dark),
    ("overview-loading-light", overview_loading_light),
    ("overview-loading-dark", overview_loading_dark),
    ("overview-error-light", overview_error_light),
    ("overview-error-dark", overview_error_dark),
    ("overview-offline-light", overview_offline_light),
    ("overview-offline-dark", overview_offline_dark),
    ("network-light", network_light),
    ("network-dark", network_dark),
    ("network-scan-light", network_scan_light),
    ("network-scan-dark", network_scan_dark),
    ("network-empty-light", network_empty_light),
    ("network-empty-dark", network_empty_dark),
    ("network-scanning-light", network_scanning_light),
    ("network-scanning-dark", network_scanning_dark),
    ("network-dialog-light", network_dialog_light),
    ("network-dialog-dark", network_dialog_dark),
    ("network-dialog-open-light", network_dialog_open_light),
    ("network-dialog-open-dark", network_dialog_open_dark),
    ("network-dialog-error-light", network_dialog_error_light),
    ("network-dialog-error-dark", network_dialog_error_dark),
    ("network-loading-light", network_loading_light),
    ("network-loading-dark", network_loading_dark),
    ("network-error-light", network_error_light),
    ("network-error-dark", network_error_dark),
    ("network-offline-light", network_offline_light),
    ("network-offline-dark", network_offline_dark),
    ("bluetooth-light", bt_light),
    ("bluetooth-dark", bt_dark),
    ("bluetooth-empty-light", bt_empty_light),
    ("bluetooth-empty-dark", bt_empty_dark),
    ("bluetooth-off-light", bt_off_light),
    ("bluetooth-off-dark", bt_off_dark),
    ("bluetooth-scanning-light", bt_scanning_light),
    ("bluetooth-scanning-dark", bt_scanning_dark),
    ("bluetooth-scanning-empty-light", bt_scanning_empty_light),
    ("bluetooth-scanning-empty-dark", bt_scanning_empty_dark),
    ("bluetooth-forget-light", bt_forget_light),
    ("bluetooth-forget-dark", bt_forget_dark),
    ("bluetooth-busy-light", bt_busy_light),
    ("bluetooth-busy-dark", bt_busy_dark),
    ("bluetooth-error-light", bt_error_light),
    ("bluetooth-error-dark", bt_error_dark),
    ("bluetooth-loading-light", bt_loading_light),
    ("bluetooth-loading-dark", bt_loading_dark),
    ("bluetooth-load-error-light", bt_load_error_light),
    ("bluetooth-load-error-dark", bt_load_error_dark),
    ("usb-light", usb_light),
    ("usb-dark", usb_dark),
    ("usb-empty-light", usb_empty_light),
    ("usb-empty-dark", usb_empty_dark),
    ("usb-loading-light", usb_loading_light),
    ("usb-loading-dark", usb_loading_dark),
    ("usb-error-light", usb_error_light),
    ("usb-error-dark", usb_error_dark),
    ("terminal-light", terminal_light),
    ("terminal-dark", terminal_dark),
    ("system-light", system_light),
    ("system-dark", system_dark),
    ("system-loading-light", system_loading_light),
    ("system-loading-dark", system_loading_dark),
    ("system-error-light", system_error_light),
    ("system-error-dark", system_error_dark),
    ("system-hot-light", system_hot_light),
    ("system-hot-dark", system_hot_dark),
    ("login-light", login_light),
    ("login-dark", login_dark),
    ("login-typed-light", login_typed_light),
    ("login-typed-dark", login_typed_dark),
    ("login-error-light", login_error_light),
    ("login-error-dark", login_error_dark),
    ("login-429-light", login_429_light),
    ("login-429-dark", login_429_dark),
    ("login-notice-light", login_notice_light),
    ("login-notice-dark", login_notice_dark),
    ("login-setup-light", login_setup_light),
    ("login-setup-dark", login_setup_dark),
    ("login-setup-error-light", login_setup_error_light),
    ("login-setup-error-dark", login_setup_error_dark),
    ("login-setup-busy-dark", login_setup_busy_dark),
    ("login-checking-light", login_checking_light),
    ("login-checking-dark", login_checking_dark),
    ("login-offline-light", login_offline_light),
    ("login-offline-dark", login_offline_dark),
];
