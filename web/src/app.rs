//! Application state, handlers, polling and the root view.

use std::time::Duration;

use rune::time::Instant;

use rune::{Color, Cx, El, ScrollSpec, TextEdit, Tx, col, el, row, text};
#[cfg(target_arch = "wasm32")]
use rune::AppHandle;

use crate::api::*;
use crate::pages::{self, PageOut};
use crate::terminal::{self, Terminal};
use crate::theme::*;
use crate::ui::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Network,
    Bluetooth,
    Usb,
    Terminal,
    System,
}

impl Page {
    pub const ALL: [Page; 6] = [Page::Overview, Page::Network, Page::Bluetooth, Page::Usb, Page::Terminal, Page::System];

    pub fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Network => "network",
            Self::Bluetooth => "bluetooth",
            Self::Usb => "usb",
            Self::Terminal => "terminal",
            Self::System => "system",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Network => "Network",
            Self::Bluetooth => "Bluetooth",
            Self::Usb => "USB",
            Self::Terminal => "Terminal",
            Self::System => "System",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Overview => ICON_HOME,
            Self::Network => ICON_WIFI,
            Self::Bluetooth => ICON_BLUETOOTH,
            Self::Usb => ICON_USB,
            Self::Terminal => ICON_TERMINAL,
            Self::System => ICON_CHIP,
        }
    }
    pub fn tone(self) -> Tone {
        match self {
            Self::Overview => Tone::Blue,
            Self::Network => Tone::Teal,
            Self::Bluetooth => Tone::Indigo,
            Self::Usb => Tone::Orange,
            Self::Terminal => Tone::Green,
            Self::System => Tone::Gray,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Loading,
    Ready,
    Error,
}

/// One remote resource: its last good data, whether a request is in flight, and its error.
pub struct Load<T> {
    pub phase: Phase,
    pub data: Option<T>,
    pub error: String,
    pub inflight: bool,
}

impl<T> Load<T> {
    pub fn new() -> Self {
        Self { phase: Phase::Loading, data: None, error: String::new(), inflight: false }
    }
    pub fn ready(data: T) -> Self {
        Self { phase: Phase::Ready, data: Some(data), error: String::new(), inflight: false }
    }
    pub fn start(&mut self) {
        if self.inflight {
            return;
        }
        self.inflight = true;
        if self.data.is_none() {
            self.phase = Phase::Loading;
            self.error.clear();
        }
    }
    /// Store a reply. Returns true when the session is no longer valid (401).
    pub fn finish(&mut self, res: Result<T, ApiError>) -> bool {
        self.inflight = false;
        match res {
            Ok(v) => {
                self.data = Some(v);
                self.phase = Phase::Ready;
                self.error.clear();
                false
            }
            Err(ApiError::Unauthorized) => true,
            Err(e) => {
                if self.data.is_none() {
                    self.phase = Phase::Error;
                    self.error = e.text();
                }
                false
            }
        }
    }
    pub fn retry(&mut self) {
        self.phase = Phase::Loading;
        self.error.clear();
        self.inflight = false;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionPhase {
    Checking,
    Ready,
    Error,
}

pub struct State {
    pub session_phase: SessionPhase,
    pub session_error: String,
    pub configured: bool,
    pub authenticated: bool,
    pub page: Page,
    pub theme: ThemeChoice,
    pub accent: Accent,
    pub window_visible: bool,
    /// When the last overview request started; drives the 5 s refresh.
    pub last_overview: Option<Instant>,
    /// When to re-read the Bluetooth status after an action.
    pub bt_due: Option<Instant>,
    /// When to re-read the network status after joining a Wi-Fi network.
    pub net_due: Option<Instant>,

    // Login
    pub password: TextEdit,
    pub login_busy: bool,
    pub login_error: Option<String>,
    pub login_notice: Option<String>,

    // Overview
    pub overview: Load<Overview>,

    // Network
    pub network: Load<NetworkInfo>,
    pub scan: Option<Vec<WifiNetwork>>,
    pub scan_busy: bool,
    pub scan_error: Option<String>,
    pub wifi_dialog: bool,
    pub wifi_target: Option<WifiNetwork>,
    pub wifi_password: TextEdit,
    pub wifi_busy: bool,
    pub wifi_error: Option<String>,
    pub wifi_notice: Option<String>,

    // Bluetooth
    pub bt: Load<BtStatus>,
    pub bt_scanning: bool,
    pub bt_scan_error: Option<String>,
    /// Device being acted on, with the pending action ("pair", "connect", …).
    pub bt_action: Option<(String, &'static str)>,
    pub bt_error: Option<String>,
    pub bt_forget_target: Option<BtDevice>,
    pub bt_notice: Option<String>,

    // USB
    pub usb: Load<UsbInfo>,

    // System
    pub system: Load<Overview>,

    pub term: Terminal,
    /// Give the keyboard to the shell on the next poll.
    pub term_focus: bool,

    #[cfg(target_arch = "wasm32")]
    pub handle: Option<AppHandle<State>>,
}

impl State {
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        if crate::FIXTURE.swap(false, std::sync::atomic::Ordering::Relaxed) {
            let mut s = Self::raw();
            crate::scenes::apply_fixture(&mut s);
            return s;
        }
        Self::raw()
    }

    fn raw() -> Self {
        let (theme, accent) = load_prefs();
        Self {
            session_phase: SessionPhase::Checking,
            session_error: String::new(),
            configured: true,
            authenticated: false,
            page: Page::Overview,
            theme,
            accent,
            window_visible: true,
            last_overview: None,
            bt_due: None,
            net_due: None,
            password: TextEdit::default().secure(),
            login_busy: false,
            login_error: None,
            login_notice: None,
            overview: Load::new(),
            network: Load::new(),
            scan: None,
            scan_busy: false,
            scan_error: None,
            wifi_dialog: false,
            wifi_target: None,
            wifi_password: TextEdit::default().secure(),
            wifi_busy: false,
            wifi_error: None,
            wifi_notice: None,
            bt: Load::new(),
            bt_scanning: false,
            bt_scan_error: None,
            bt_action: None,
            bt_error: None,
            bt_forget_target: None,
            bt_notice: None,
            usb: Load::new(),
            system: Load::new(),
            term: Terminal::new(FONT_FAMILY),
            term_focus: false,
            #[cfg(target_arch = "wasm32")]
            handle: None,
        }
    }

    /// Send a request. On the web it runs through `fetch`; the native build only renders fixtures.
    pub fn send(&self, req: Request) {
        #[cfg(target_arch = "wasm32")]
        dispatch(req, self.handle.clone());
        #[cfg(not(target_arch = "wasm32"))]
        let _ = req;
    }

    pub fn apply(&mut self, reply: Reply, tx: &mut Tx) {
        match reply {
            Reply::Session(res) => {
                self.session_phase = SessionPhase::Ready;
                match res {
                    Ok(info) => {
                        self.configured = info.configured;
                        self.authenticated = info.authenticated;
                        self.login_busy = false;
                        self.login_error = None;
                        if info.authenticated {
                            self.on_signed_in(tx);
                        }
                    }
                    Err(e) => {
                        self.session_phase = SessionPhase::Error;
                        self.session_error = e.text();
                    }
                }
            }
            Reply::Login(res) => {
                self.login_busy = false;
                match res {
                    Ok(()) => {
                        self.authenticated = true;
                        self.login_error = None;
                        self.login_notice = None;
                        self.password = TextEdit::default().secure();
                        self.on_signed_in(tx);
                    }
                    Err(ApiError::Unauthorized) => {
                        self.login_error = Some("Wrong password. Try again.".to_string());
                        self.password = TextEdit::default().secure();
                    }
                    Err(e) => {
                        self.login_error = Some(e.text());
                    }
                }
            }
            Reply::Logout => {
                self.signed_out(None);
            }
            Reply::Overview(res) => {
                self.last_overview = Some(Instant::now());
                if self.overview.finish(res) {
                    self.signed_out_expired();
                }
            }
            Reply::System(res) => {
                if self.system.finish(res) {
                    self.signed_out_expired();
                }
            }
            Reply::Network(res) => {
                let ok = self.network.finish(res);
                if ok {
                    self.signed_out_expired();
                } else {
                    if let (Some(notice), Some(data)) = (&self.wifi_notice, &self.network.data) {
                        if data.connected && &data.ssid == notice {
                            self.wifi_notice = None;
                        }
                    }
                }
            }
            Reply::NetworkScan(res) => {
                self.scan_busy = false;
                match res {
                    Ok(list) => {
                        self.scan = Some(list);
                        self.scan_error = None;
                    }
                    Err(ApiError::Unauthorized) => self.signed_out_expired(),
                    Err(e) => {
                        self.scan_error = Some(e.text());
                    }
                }
            }
            Reply::NetworkConnect { ssid, result } => {
                self.wifi_busy = false;
                match result {
                    Ok(()) => {
                        self.wifi_dialog = false;
                        self.wifi_error = None;
                        self.wifi_target = None;
                        self.wifi_password = TextEdit::default().secure();
                        self.wifi_notice = Some(ssid);
                        self.net_due = Some(Instant::now() + Duration::from_secs(3));
                    }
                    Err(ApiError::Unauthorized) => self.signed_out_expired(),
                    Err(e) => {
                        self.wifi_error = Some(e.text());
                    }
                }
            }
            Reply::BtStatus(res) => {
                if self.bt_scanning {
                    self.bt_scanning = false;
                    match res {
                        Ok(status) => {
                            self.bt.data = Some(status);
                            self.bt.phase = Phase::Ready;
                            self.bt.error.clear();
                            self.bt_scan_error = None;
                        }
                        Err(ApiError::Unauthorized) => self.signed_out_expired(),
                        Err(e) => {
                            self.bt_scan_error = Some(e.text());
                        }
                    }
                } else {
                    self.bt_due = None;
                    if self.bt.finish(res) {
                        self.signed_out_expired();
                    } else {
                        self.bt_action = None;
                        self.bt_error = None;
                        self.bt_notice = None;
                    }
                }
            }
            Reply::BtAction { action, mac, result } => match result {
                Ok(()) => {
                    self.bt_error = None;
                    self.bt_due = Some(Instant::now() + Duration::from_secs(2));
                    self.bt_notice = Some(action_notice(action).to_string());
                    self.bt_action = Some((mac, action));
                }
                Err(ApiError::Unauthorized) => {
                    self.bt_action = None;
                    self.signed_out_expired();
                }
                Err(e) => {
                    self.bt_action = None;
                    self.bt_due = None;
                    self.bt_error = Some(e.text());
                }
            },
            Reply::Usb(res) => {
                if self.usb.finish(res) {
                    self.signed_out_expired();
                }
            }
        }
    }

    fn on_signed_in(&mut self, tx: &mut Tx) {
        self.page = Page::Overview;
        self.session_phase = SessionPhase::Ready;
        self.wifi_dialog = false;
        self.bt_forget_target = None;
        self.overview = Load::new();
        self.network = Load::new();
        self.bt = Load::new();
        self.usb = Load::new();
        self.system = Load::new();
        self.scan = None;
        self.last_overview = None;
        self.bt_due = None;
        self.net_due = None;
        request_overview(self);
        tx.wake_after(Duration::from_millis(80));
    }

    pub fn signed_out(&mut self, notice: Option<&str>) {
        self.authenticated = false;
        self.term.disconnect();
        self.login_notice = notice.map(|s| s.to_string());
        self.login_error = None;
        self.login_busy = false;
        self.password = TextEdit::default().secure();
        self.page = Page::Overview;
        self.overview = Load::new();
        self.network = Load::new();
        self.bt = Load::new();
        self.usb = Load::new();
        self.system = Load::new();
        self.scan = None;
        self.scan_busy = false;
        self.scan_error = None;
        self.wifi_dialog = false;
        self.wifi_target = None;
        self.wifi_password = TextEdit::default().secure();
        self.wifi_busy = false;
        self.wifi_error = None;
        self.wifi_notice = None;
        self.net_due = None;
        self.last_overview = None;
        self.bt_scanning = false;
        self.bt_scan_error = None;
        self.bt_action = None;
        self.bt_due = None;
        self.bt_error = None;
        self.bt_forget_target = None;
        self.bt_notice = None;
    }

    pub fn signed_out_expired(&mut self) {
        self.signed_out(Some("Your session ended. Sign in again."));
    }
}

fn action_notice(action: &str) -> &'static str {
    match action {
        "pair" => "Pairing…",
        "connect" => "Connecting…",
        "disconnect" => "Disconnecting…",
        _ => "Forgetting…",
    }
}

// ---------------------------------------------------------------- requests

pub fn request_session(s: &mut State) {
    s.send(Request::new(RequestKind::Session));
}

fn send_tracked(s: &mut State, req: Request) {
    s.send(req);
}

pub fn request_overview(s: &mut State) {
    if s.overview.inflight {
        return;
    }
    s.overview.start();
    s.last_overview = Some(Instant::now());
    send_tracked(s, Request::new(RequestKind::Overview));
}

pub fn request_network(s: &mut State) {
    if s.network.inflight {
        return;
    }
    s.network.start();
    send_tracked(s, Request::new(RequestKind::Network));
}

pub fn request_bt(s: &mut State) {
    if s.bt.inflight || s.bt_scanning {
        return;
    }
    s.bt.start();
    send_tracked(s, Request::new(RequestKind::BtStatus));
}

pub fn request_usb(s: &mut State) {
    if s.usb.inflight {
        return;
    }
    s.usb.start();
    send_tracked(s, Request::new(RequestKind::Usb));
}

pub fn request_system(s: &mut State) {
    if s.system.inflight {
        return;
    }
    s.system.start();
    send_tracked(s, Request::new(RequestKind::System));
}

pub fn retry_overview(s: &mut State, _tx: &mut Tx) {
    s.overview.retry();
    s.overview.inflight = false;
    request_overview(s);
}
pub fn retry_network(s: &mut State, _tx: &mut Tx) {
    s.network.retry();
    request_network(s);
}
pub fn retry_bt(s: &mut State, _tx: &mut Tx) {
    s.bt.retry();
    request_bt(s);
}
pub fn retry_usb(s: &mut State, _tx: &mut Tx) {
    s.usb.retry();
    request_usb(s);
}
pub fn retry_system(s: &mut State, _tx: &mut Tx) {
    s.system.retry();
    request_system(s);
}

// ---------------------------------------------------------------- login

pub fn check_session(s: &mut State, _tx: &mut Tx) {
    s.session_phase = SessionPhase::Checking;
    s.session_error.clear();
    request_session(s);
}

pub fn login_attempt(s: &mut State, _tx: &mut Tx) {
    if s.login_busy {
        return;
    }
    let pw = s.password.text.clone();
    if pw.is_empty() {
        s.login_error = Some("Enter the password.".to_string());
        return;
    }
    s.login_busy = true;
    s.login_error = None;
    s.login_notice = None;
    send_tracked(s, Request::new(RequestKind::Login { password: pw }));
}

pub fn logout(s: &mut State, _tx: &mut Tx) {
    send_tracked(s, Request::new(RequestKind::Logout));
    s.signed_out(None);
}

// ---------------------------------------------------------------- navigation & prefs

pub fn nav(s: &mut State, page: Page, tx: &mut Tx) {
    if s.page == page {
        return;
    }
    s.page = page;
    s.wifi_dialog = false;
    s.wifi_error = None;
    s.bt_forget_target = None;
    match page {
        Page::Overview => request_overview(s),
        Page::Network => request_network(s),
        Page::Bluetooth => {
            s.bt_error = None;
            request_bt(s);
        }
        Page::Usb => request_usb(s),
        Page::System => request_system(s),
        Page::Terminal => terminal::entered(s, tx),
    }
    tx.wake_after(Duration::from_secs(1));
}

pub fn set_theme(s: &mut State, theme: ThemeChoice, _tx: &mut Tx) {
    s.theme = theme;
    store_prefs(theme, s.accent);
}

pub fn set_accent(s: &mut State, accent: Accent, _tx: &mut Tx) {
    s.accent = accent;
    store_prefs(s.theme, accent);
}

pub fn cycle_theme(s: &mut State, _tx: &mut Tx) {
    let next = s.theme.next();
    s.theme = next;
    store_prefs(next, s.accent);
}

// ---------------------------------------------------------------- network handlers

pub fn scan_networks(s: &mut State, _tx: &mut Tx) {
    if s.scan_busy {
        return;
    }
    s.scan_busy = true;
    s.scan_error = None;
    send_tracked(s, Request::new(RequestKind::NetworkScan));
}

pub fn refresh_network(s: &mut State, _tx: &mut Tx) {
    s.network.inflight = false;
    request_network(s);
}

pub fn open_wifi(s: &mut State, network: WifiNetwork, _tx: &mut Tx) {
    let active = network.active;
    s.wifi_error = None;
    if active {
        return;
    }
    s.wifi_target = Some(network);
    s.wifi_dialog = true;
    s.wifi_password = TextEdit::default().secure();
    s.wifi_busy = false;
}

pub fn close_wifi(s: &mut State, _tx: &mut Tx) {
    if s.wifi_busy {
        return;
    }
    s.wifi_dialog = false;
    s.wifi_error = None;
    s.wifi_target = None;
    s.wifi_password = TextEdit::default().secure();
}

pub fn wifi_connect(s: &mut State, _tx: &mut Tx) {
    if s.wifi_busy {
        return;
    }
    let Some(target) = s.wifi_target.clone() else { return };
    let protected = !is_open_security(&target.security);
    let password = s.wifi_password.text.clone();
    if protected && password.is_empty() {
        s.wifi_error = Some("Enter the network password.".to_string());
        return;
    }
    s.wifi_busy = true;
    s.wifi_error = None;
    send_tracked(s, Request::new(RequestKind::NetworkConnect { ssid: target.ssid, password }));
}

pub fn is_open_security(security: &str) -> bool {
    let s = security.trim().to_ascii_lowercase();
    s.is_empty() || s == "open" || s == "none"
}

// ---------------------------------------------------------------- bluetooth handlers

pub fn bt_scan(s: &mut State, tx: &mut Tx) {
    if s.bt_scanning || s.bt_action.is_some() {
        return;
    }
    s.bt_scanning = true;
    s.bt_scan_error = None;
    s.bt_notice = Some("Scanning for devices. This can take about 10 seconds.".to_string());
    s.send(Request::new(RequestKind::BtScan));
    tx.wake_after(Duration::from_secs(1));
}

pub fn refresh_bt(s: &mut State, _tx: &mut Tx) {
    s.bt.inflight = false;
    request_bt(s);
}

fn bt_action(s: &mut State, action: &'static str, mac: String) {
    if s.bt_action.is_some() || s.bt_scanning {
        return;
    }
    s.bt_error = None;
    s.bt_action = Some((mac.clone(), action));
    s.send(Request::new(RequestKind::BtAction { action, mac }));
}

pub fn bt_pair(s: &mut State, mac: String, _tx: &mut Tx) {
    bt_action(s, "pair", mac);
}
pub fn bt_connect(s: &mut State, mac: String, _tx: &mut Tx) {
    bt_action(s, "connect", mac);
}
pub fn bt_disconnect(s: &mut State, mac: String, _tx: &mut Tx) {
    bt_action(s, "disconnect", mac);
}
pub fn bt_ask_forget(s: &mut State, device: BtDevice, _tx: &mut Tx) {
    if s.bt_action.is_some() {
        return;
    }
    s.bt_error = None;
    s.bt_forget_target = Some(device);
}
pub fn bt_close_forget(s: &mut State, _tx: &mut Tx) {
    s.bt_forget_target = None;
}
pub fn bt_confirm_forget(s: &mut State, _tx: &mut Tx) {
    let Some(device) = s.bt_forget_target.take() else { return };
    bt_action(s, "forget", device.mac);
}

// ---------------------------------------------------------------- polling

pub fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    if !s.authenticated {
        return false;
    }
    let now = Instant::now();
    let mut changed = terminal::poll(s, clock, tx);

    // Overview refresh every 5 s, only while its page is showing and the window is visible.
    if s.page == Page::Overview && tx.window_visible() {
        let due = match s.last_overview {
            None => true,
            Some(t) => now.duration_since(t) >= Duration::from_secs(5),
        };
        if due && !s.overview.inflight {
            s.overview.inflight = true;
            s.last_overview = Some(now);
            s.send(Request::new(RequestKind::Overview));
            changed = true;
        }
    }

    // Follow-up reads after a Bluetooth action or a Wi-Fi join.
    if let Some(due) = s.bt_due {
        if now >= due && s.bt_action.is_some() {
            s.bt_due = None;
            s.bt.inflight = false;
            s.bt.start();
            s.send(Request::new(RequestKind::BtStatus));
            changed = true;
        }
    }
    if let Some(due) = s.net_due {
        if now >= due {
            s.net_due = None;
            s.network.inflight = false;
            s.network.start();
            s.send(Request::new(RequestKind::Network));
            changed = true;
        }
    }

    if s.bt_due.is_some() || s.net_due.is_some() || s.bt_action.is_some() {
        tx.wake_after(Duration::from_millis(250));
    } else {
        tx.wake_after(Duration::from_millis(500));
    }
    changed
}

pub fn on_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    s.window_visible = visible;
    if visible && s.authenticated && s.page == Page::Overview && s.overview.data.is_some() && !s.overview.inflight {
        s.overview.inflight = true;
        s.last_overview = Some(Instant::now());
        s.send(Request::new(RequestKind::Overview));
    }
    if s.authenticated {
        tx.wake_after(Duration::from_secs(1));
    }
}

// ---------------------------------------------------------------- prefs storage

#[cfg(target_arch = "wasm32")]
fn load_prefs() -> (ThemeChoice, Accent) {
    let mut theme = ThemeChoice::Auto;
    let mut accent = Accent::Blue;
    if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        if let Ok(Some(t)) = store.get_item("nyx-theme") {
            theme = ThemeChoice::from_key(&t);
        }
        if let Ok(Some(a)) = store.get_item("nyx-accent") {
            accent = Accent::from_key(&a);
        }
    }
    (theme, accent)
}

#[cfg(target_arch = "wasm32")]
fn store_prefs(theme: ThemeChoice, accent: Accent) {
    if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = store.set_item("nyx-theme", theme.key());
        let _ = store.set_item("nyx-accent", accent.key());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_prefs() -> (ThemeChoice, Accent) {
    (ThemeChoice::Auto, Accent::Blue)
}

#[cfg(not(target_arch = "wasm32"))]
fn store_prefs(_theme: ThemeChoice, _accent: Accent) {}

#[cfg(target_arch = "wasm32")]
fn dispatch(req: Request, handle: Option<AppHandle<State>>) {
    let Some(handle) = handle else { return };
    js_sys::futures::spawn_local(async move {
        let reply = crate::api::web::execute(req).await;
        let wake = handle.clone();
        handle.update(move |s, tx| {
            s.apply(reply, tx);
        });
        wake.wake();
    });
}

// ---------------------------------------------------------------- shell

fn brand(p: &Palette, compact: bool) -> El {
    let size = if compact { 32.0 } else { 40.0 };
    let logo = el()
        .size(size, size)
        .radius(size * 0.3)
        .center()
        .gradient(p.accent_top, p.accent_bottom)
        .shadow(5.0, 14.0, solid(0x000000).alpha(0.18))
        .a11y_hidden()
        .child(icon(ICON_PI, (size * 0.5).round(), solid(0xFFFFFF)));
    row()
        .items_center()
        .gap(if compact { 8.0 } else { 10.0 })
        .child(logo)
        .child(
            col().gap(1.0).items_start()
                .child(text("Nyx-Pi").font(font(if compact { 15.0 } else { 17.0 }, 700.0).tracking(-0.3)).color(p.text))
                .child(body(if compact { "Manager" } else { "Pi manager" }, if compact { 10.0 } else { 11.0 }, p.text_secondary)),
        )
}

fn theme_segment_active(p: &Palette, active: ThemeChoice) -> El {
    let mut seg = row().w_full().gap(2.0).padding(3.0).radius(12.0).fill(p.segment_track);
    for choice in [ThemeChoice::Light, ThemeChoice::Dark, ThemeChoice::Auto] {
        let on = choice == active;
        let mut item = row()
            .key(format!("theme-{}", choice.key()))
            .role("button")
            .label(format!("{} theme", choice.label()))
            .focusable(true)
            .press_on_return()
            .hit()
            .grow(1.0)
            .h(32.0)
            .radius(9.0)
            .gap(5.0)
            .items_center()
            .justify_center()
            .fill(if on { p.segment_active } else { Color::TRANSPARENT })
            .hover_fill(if on { p.segment_active } else { p.nav_hover })
            .on_press(move |s: &mut State, tx: &mut Tx| set_theme(s, choice, tx));
        if on {
            item = item.shadow(1.0, 4.0, p.card_shadow);
        }
        let fg = if on { p.text } else { p.text_secondary };
        item = item.child(icon(choice.icon(), 11.0, fg)).child(strong(choice.label(), 11.0, fg));
        seg = seg.child(item);
    }
    seg
}

fn accent_picker(p: &Palette, compact: bool) -> El {
    let mut dots = row().items_center().gap(if compact { 1.0 } else { 4.0 });
    let outer = if compact { 25.0 } else { 30.0 };
    let inner = if compact { 13.0 } else { 16.0 };
    for accent in Accent::ALL {
        let on = accent == p.accent;
        let b = el()
            .key(format!("accent-{}", accent.key()))
            .role("button")
            .label(format!("{} accent", accent.label()))
            .help(format!("{} accent", accent.label()))
            .focusable(true)
            .press_on_return()
            .hit()
            .size(outer, outer)
            .radius(outer / 2.0)
            .center()
            .border(2.0, if on { p.text } else { Color::TRANSPARENT })
            .on_press(move |s: &mut State, tx: &mut Tx| set_accent(s, accent, tx))
            .child(el().size(inner, inner).radius(inner / 2.0).fill(accent.swatch()));
        dots = dots.child(b);
    }
    dots
}

fn sidebar(s: &State, p: &Palette, _w: f32, h: f32) -> El {
    let mut nav_col = col().w_full().gap(3.0);
    for page in Page::ALL {
        let active = s.page == page;
        let fg = if active { p.on_accent } else { p.text };
        let mut item = row()
            .key(format!("nav-{}", page.key()))
            .role("button")
            .label(page.title())
            .focusable(true)
            .press_on_return()
            .hit()
            .w_full()
            .h(42.0)
            .px(10.0)
            .gap(10.0)
            .items_center()
            .radius(12.0)
            .fill(Color::TRANSPARENT)
            .on_press(move |st: &mut State, tx: &mut Tx| nav(st, page, tx));
        if active {
            item = item.gradient(p.accent_top, p.accent_bottom).hover_fill(p.accent_bottom).shadow(5.0, 14.0, p.card_shadow);
        } else {
            item = item.hover_fill(p.nav_hover);
        }
        let (bg, fg_icon) = p.tile(page.tone());
        let _ = bg;
        let icon_el = if active {
            el().size(26.0, 26.0).radius(8.0).center().fill(Color::WHITE.alpha(0.18)).child(icon(page.icon(), 13.0, p.on_accent))
        } else {
            el().size(26.0, 26.0).radius(8.0).center().fill(bg).child(icon(page.icon(), 13.0, fg_icon))
        };
        item = item.child(icon_el).child(text(page.title().to_string()).font(font(13.0, if active { 700.0 } else { 400.0 })).color(fg));
        nav_col = nav_col.child(item);
    }

    let mut side = col()
        .key("sidebar")
        .size(240.0, h - 28.0)
        .padding(14.0)
        .gap(4.0)
        .radius(26.0)
        .fill(p.glass)
        .backdrop_blur(rune::BackdropBlur::new(if p.dark { 30.0 } else { 24.0 }).saturate(1.7))
        .border_gradient(1.0, p.glass_border_top, p.glass_border_bottom)
        .shadow(16.0, 36.0, p.card_shadow);
    side = side
        .child(el().px(4.0).pt(4.0).pb(14.0).child(brand(p, false)))
        .child(el().px(8.0).pt(6.0).pb(6.0).child(text("MANAGE").font(bold(10.0).tracking(1.0)).color(p.text_secondary)))
        .child(nav_col)
        .child(el().grow(1.0).min_h(8.0));

    let theme_label = text("Appearance").font(bold(11.0)).color(p.text_secondary);
    let accent_row = row().w_full().items_center().justify_between().px(2.0)
        .child(text("Accent").font(regular(12.0)).color(p.text_secondary))
        .child(accent_picker(p, false));
    let device = s.overview.data.as_ref().map(|o| (o.device.display_name.clone(), o.device.model.clone()));
    let device_row = match device {
        Some((name, model)) => row().w_full().items_center().gap(9.0).padding(8.0).radius(14.0).fill(p.row_hover)
            .child(icon_tile(ICON_PI, Tone::Gray, p, 32.0))
            .child(col().grow(1.0).min_w(0.0).gap(1.0).items_start()
                .child(strong(if name.is_empty() { "Nyx-Pi".to_string() } else { name }, 12.0, p.text).truncate())
                .child(body(model, 10.5, p.text_secondary).truncate())),
        None => row().w_full().items_center().gap(9.0).padding(8.0).radius(14.0).fill(p.row_hover)
            .child(icon_tile(ICON_PI, Tone::Gray, p, 32.0))
            .child(col().grow(1.0).min_w(0.0).gap(1.0).items_start()
                .child(strong("Nyx-Pi", 12.0, p.text))
                .child(body("Raspberry Pi", 10.5, p.text_secondary))),
    };
    side = side
        .child(el().w_full().h(1.0).fill(p.divider).my(8.0))
        .child(theme_label)
        .child(el().h(5.0))
        .child(theme_segment_active(p, s.theme))
        .child(el().h(6.0))
        .child(accent_row)
        .child(el().h(8.0))
        .child(device_row)
        .child(el().h(8.0))
        .child(button(p, "sign-out", "Sign out", BtnKind::Secondary, Some(ICON_SIGNOUT)).w_full().on_press(logout));
    side
}

fn compact_top(s: &State, p: &Palette) -> El {
    let bar = row()
        .w_full()
        .items_center()
        .gap(6.0)
        .padding(8.0)
        .radius(20.0)
        .fill(p.glass)
        .backdrop_blur(rune::BackdropBlur::new(22.0).saturate(1.7))
        .border_gradient(1.0, p.glass_border_top, p.glass_border_bottom)
        .shadow(10.0, 24.0, p.card_shadow);
    let mut bar = bar.child(brand(p, true)).child(el().grow(1.0)).child(accent_picker(p, true));
    bar = bar
        .child(icon_button(p, "theme-cycle", s.theme.icon(), &format!("Theme: {}. Switch theme", s.theme.label()), 38.0).on_press(cycle_theme))
        .child(icon_button(p, "sign-out-compact", ICON_SIGNOUT, "Sign out", 38.0).on_press(logout));
    bar
}

fn compact_nav(s: &State, p: &Palette) -> El {
    let mut bar = row()
        .key("compact-nav")
        .w_full()
        .gap(2.0)
        .padding(5.0)
        .radius(22.0)
        .fill(p.glass_strong)
        .backdrop_blur(rune::BackdropBlur::new(24.0).saturate(1.7))
        .border_gradient(1.0, p.glass_border_top, p.glass_border_bottom)
        .shadow(12.0, 28.0, p.card_shadow);
    for page in Page::ALL {
        let active = s.page == page;
        let fg = if active { p.on_accent } else { p.text_secondary };
        let mut item = col()
            .key(format!("nav-{}", page.key()))
            .role("button")
            .label(page.title())
            .focusable(true)
            .press_on_return()
            .hit()
            .grow(1.0)
            .flex_basis(0.0)
            .h(50.0)
            .gap(2.0)
            .items_center()
            .justify_center()
            .radius(16.0)
            .fill(Color::TRANSPARENT)
            .on_press(move |st: &mut State, tx: &mut Tx| nav(st, page, tx))
            .child(icon(page.icon(), 16.0, fg))
            .child(text(page.title().to_string()).font(font(9.5, if active { 700.0 } else { 400.0 })).color(fg));
        if active {
            item = item.gradient(p.accent_top, p.accent_bottom).hover_fill(p.accent_bottom);
        } else {
            item = item.hover_fill(p.nav_hover);
        }
        bar = bar.child(item);
    }
    bar
}

// ---------------------------------------------------------------- view

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    let system_dark = cx.system_dark();
    let dark = match s.theme {
        ThemeChoice::Light => false,
        ThemeChoice::Dark => true,
        ThemeChoice::Auto => system_dark,
    };
    let p = Palette::new(dark, s.accent);
    let narrow = w < 760.0;
    let mut root = el().key("root").size(w, h).fill(p.bg).child(backdrop(&p, w, h));

    if s.session_phase == SessionPhase::Checking {
        root = root.child(pages::login::checking_view(&p, w, h, narrow));
        return root;
    }
    if !s.authenticated {
        root = root.child(pages::login::view(s, &p, w, h, narrow));
        return root;
    }

    let out: PageOut = match s.page {
        Page::Overview => pages::overview::view(s, &p, w, h, narrow),
        Page::Network => pages::network::view(s, &p, w, h, narrow),
        Page::Bluetooth => pages::bluetooth::view(s, &p, w, h, narrow),
        Page::Usb => pages::usb::view(s, &p, w, h, narrow),
        Page::Terminal => PageOut::body(pages::terminal::view(s, &p, h, narrow, cx)),
        Page::System => pages::system::view(s, &p, w, h, narrow),
    };

    if narrow {
        let top = el().absolute(0.0, 0.0).w_full().px(10.0).pt(8.0).child(compact_top(s, &p));
        let bottom = el().absolute(0.0, 0.0).w_full().h_full().child(
            el().absolute(0.0, h - 72.0).w_full().px(10.0).pb(8.0).child(compact_nav(s, &p)),
        );
        let scroller = col()
            .key(format!("page-scroll-{}", s.page.key()))
            .absolute(0.0, 0.0)
            .size(w, h)
            .pt(58.0)
            .pb(80.0)
            .items_center()
            .scroll(ScrollSpec::default())
            .child(col().key("page-content").w_full().padding(12.0).pb(18.0).child(out.body));
        root = root.child(scroller).child(top).child(bottom);
    } else {
        let inner = col()
            .key(format!("page-scroll-{}", s.page.key()))
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .min_h(0.0)
            .items_center()
            .scroll(ScrollSpec::default())
            .child(col().key("page-content").w_full().max_w(CONTENT_MAX).padding(28.0).pb(30.0).child(out.body));
        let shell = row().key("shell").size(w, h).gap(0.0)
            .child(el().padding(14.0).child(sidebar(s, &p, w, h)))
            .child(inner);
        root = root.child(shell);
    }

    if let Some(overlay) = out.overlay {
        root = root.child(overlay);
    }
    root
}
