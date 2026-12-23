//! The Terminal page's shell: the `nyx-term` widget in the browser, a still picture of one in
//! the native build, which only renders snapshots.

use rune::{Cx, El, Tx, col, el, row};

use crate::app::{Page, State};
use crate::theme::*;
use crate::ui::*;

#[cfg(target_arch = "wasm32")]
pub use nyx_term::{Terminal, TerminalStatus as Status};

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, PartialEq)]
pub enum Status {
    Idle,
    Connecting,
    Connected,
    Closed(String),
    Exited(Option<i32>),
}

/// Native stand-in with the same calls, so the page has one code path.
#[cfg(not(target_arch = "wasm32"))]
pub struct Terminal;

#[cfg(not(target_arch = "wasm32"))]
impl Terminal {
    pub fn new(_family: &str) -> Self {
        Self
    }
    pub fn status(&self) -> Status {
        Status::Connected
    }
    pub fn disconnect(&self) {}
    pub fn send(&self, _bytes: &[u8]) {}
}

/// Opens a shell, or a new one in place of the current one.
pub fn open(s: &mut State, tx: &mut Tx) {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(location) = web_sys::window().map(|w| w.location()) else { return };
        let scheme = if location.protocol().as_deref() == Ok("https:") { "wss" } else { "ws" };
        let host = location.host().unwrap_or_default();
        s.term.connect(&format!("{scheme}://{host}/ws/terminal"));
        s.term_focus = true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = s;
    tx.request_poll();
}

/// What showing the page does: the first visit opens a shell, later ones find it as it was.
pub fn entered(s: &mut State, tx: &mut Tx) {
    if s.term.status() == Status::Idle {
        open(s, tx);
    } else {
        s.term_focus = true;
        tx.request_poll();
    }
}

fn close(s: &mut State, tx: &mut Tx) {
    s.term.disconnect();
    tx.request_poll();
}

/// Moves the shell's bytes, on every page, so a running command isn't cut off by looking away.
pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        if s.term_focus && s.page == Page::Terminal {
            s.term_focus = false;
            tx.focus(nyx_term::SCREEN_KEY, false);
        }
        s.term.poll(now, tx) && s.page == Page::Terminal
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (now, tx, s.page == Page::Terminal);
        false
    }
}

#[cfg(target_arch = "wasm32")]
fn screen(s: &State, p: &Palette, cx: &mut Cx<State>) -> El {
    let mut theme = if p.dark { nyx_term::TermTheme::dark() } else { nyx_term::TermTheme::light() };
    theme.background = theme.background.alpha(0.0);
    s.term.view(cx, &theme)
}

#[cfg(not(target_arch = "wasm32"))]
fn screen(_s: &State, p: &Palette, _cx: &mut Cx<State>) -> El {
    body("nyx@nyx-pi:~$", TEXT_BODY, p.terminal_text)
}

/// Keys a phone's keyboard doesn't have.
fn touch_keys(p: &Palette) -> El {
    let mut keys = row().w_full().gap(6.0);
    for (key, label, bytes) in [
        ("esc", "Esc", &b"\x1b"[..]),
        ("tab", "Tab", &b"\t"[..]),
        ("ctrl-c", "^C", &b"\x03"[..]),
        ("up", "↑", &b"\x1b[A"[..]),
        ("down", "↓", &b"\x1b[B"[..]),
        ("left", "←", &b"\x1b[D"[..]),
        ("right", "→", &b"\x1b[C"[..]),
    ] {
        keys = keys.child(
            el().key(format!("term-key-{key}"))
                .role("button")
                .label(label)
                .hit()
                .grow(1.0)
                .flex_basis(0.0)
                .h(34.0)
                .radius(8.0)
                .center()
                .fill(rune::Color::TRANSPARENT)
                .border(1.0, p.border)
                .hover_fill(p.row_hover)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.term.send(bytes);
                    s.term_focus = true;
                    tx.request_poll();
                })
                .child(txt(label, TEXT_META, 400.0, p.text)),
        );
    }
    keys
}

pub fn panel(s: &State, p: &Palette, narrow: bool, height: f32, cx: &mut Cx<State>) -> El {
    let (label, dot_color, color, live) = match s.term.status() {
        Status::Connected => ("Connected".to_string(), p.ok_dot, p.ok_text, true),
        Status::Connecting => ("Connecting…".to_string(), p.warn_dot, p.warn_text, true),
        Status::Exited(Some(code)) => (format!("Shell ended (code {code})"), p.neutral_dot, p.text_secondary, false),
        Status::Exited(None) => ("Shell ended".to_string(), p.neutral_dot, p.text_secondary, false),
        Status::Closed(_) => ("Connection lost".to_string(), p.warn_dot, p.warn_text, false),
        Status::Idle => ("Not connected".to_string(), p.neutral_dot, p.text_secondary, false),
    };
    let action = if live {
        button(p, "term-disconnect", "Close", BtnKind::SmallSecondary, None).on_press(close)
    } else {
        button(p, "term-new", "New session", BtnKind::SmallSecondary, Some(ICON_PLUS)).on_press(open)
    };
    let title = row().items_center().gap(8.0)
        .child(dot(dot_color))
        .child(txt(label, TEXT_BODY, 400.0, color));
    let mut shell = col()
        .key("terminal-card")
        .w_full()
        .gap(8.0)
        .child(row().w_full().items_center().justify_between().gap(10.0).child(title).child(action))
        .child(
            el().key("terminal-screen")
                .w_full()
                .h(height)
                .radius(10.0)
                .clip_rounded(10.0)
                .fill(p.terminal_bg)
                .border(1.0, p.border)
                .padding(if narrow { 8.0 } else { 12.0 })
                .child(screen(s, p, cx)),
        );
    if narrow {
        shell = shell.child(touch_keys(p));
    }
    shell
}
