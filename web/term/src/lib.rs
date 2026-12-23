//! nyx-term: a terminal widget for Rune that talks to a PTY server over a WebSocket.
//!
//! The crate has three layers:
//! - [`vt`]: a pure-Rust VT emulator (grid, scrollback, modes, selection, replies) driven by `vte`.
//! - [`render`]: turns VT rows into Rune grid rows (styled spans, box-drawing vectors, fills).
//! - [`Terminal`]: state, WebSocket transport, input handlers and the Rune view.
//!
//! # Usage
//! ```ignore
//! struct App { term: nyx_term::Terminal, theme: nyx_term::TermTheme }
//!
//! fn view(s: &App, cx: &mut Cx<App>) -> El {
//!     col().w_full().h_full().child(s.term.view(cx, &s.theme))
//! }
//!
//! let spec = AppSpec {
//!     setup: Some(|s, waker| s.term.set_waker(waker)),
//!     poll: Some(|s, now, tx| s.term.poll(now, tx)),
//!     ..AppSpec::new("app", (900.0, 600.0), || App { term: nyx_term::Terminal::new("OpenMono"), theme: nyx_term::TermTheme::dark() }, view)
//! };
//! App::new(spec)
//!     .on_ime(|s, ime, _tx| s.term.ime(ime))
//!     .on(El::on_paste(|s: &mut App, text: &str, tx| s.term.paste(text, tx)))
//!     .run();
//! ```

mod draw;
mod net;
mod render;
pub mod theme;
pub mod vt;

use std::cell::RefCell;
use std::rc::Rc;

use rune::{
    canvas, el, Cx, Drag, El, Ime, KeyEvent, Phase, PointerButton, PointerEvent, Shape, TouchEvent, TouchPhase,
    Transition, Tx, WheelEvent,
};
use rune::GridRow;

use net::{Inbox, Net, NetEvent, SharedInbox, SharedWaker, Status};
use render::Metrics;
pub use theme::TermTheme;
use vt::{
    encode_key, encode_mouse, mouse_mods, normalize_paste, CursorShape, MouseMode, Vt,
};

pub use net::Status as TerminalStatus;

/// Element key of the focusable terminal screen (use it with `Tx::focus` to give it the keyboard).
pub const SCREEN_KEY: &str = "nyx-term-screen";

/// Delay before a new layout size is applied and sent to the server.
const RESIZE_DEBOUNCE: f64 = 0.06;
/// PTY bytes fed into the VT per poll (one frame's batch). More is woken for the next frame.
const POLL_BUDGET: usize = 1024 * 1024;
/// Bytes per WebSocket binary frame when pasting.
const PASTE_CHUNK: usize = 64 * 1024;
/// The default terminal font size, in view points.
pub const DEFAULT_FONT_SIZE: f32 = 14.0;

const DEFAULT_COLS: u16 = 80;
const DEFAULT_ROWS: u16 = 24;

/// What the input method is composing at the terminal's cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Preedit {
    text: String,
    cursor: Option<(usize, usize)>,
}

struct Inner {
    vt: Vt,
    family: &'static str,
    font_size: f32,
    net: Net,
    status: Status,
    waker: SharedWaker,
    inbox: SharedInbox,
    metrics: Option<Metrics>,
    /// Last laid-out size of the widget in view points.
    layout: (f32, f32),
    pending_resize: Option<(u16, u16)>,
    resize_due: Option<f64>,
    sent_resize: Option<(u16, u16)>,
    scroll_accum: f32,
    touch: Option<(u64, f32)>,
    drag_anchor: Option<(usize, u16)>,
    dragging: bool,
    drag_moved: bool,
    mouse_button: u8,
    preedit: Option<Preedit>,
    processed_bytes: u64,
    /// Set by handlers that changed something the view reads.
    dirty: bool,
}

/// A terminal widget handle: cheap to clone and captured by Rune view and event closures.
#[derive(Clone)]
pub struct Terminal(Rc<RefCell<Inner>>);

impl Terminal {
    /// Creates a terminal using the named font family (for example `"OpenMono"`). The icon face
    /// `"<family> Icons"` is added as a fallback unless the name already lists families.
    pub fn new(family: &str) -> Self {
        Self::with_font_size(family, DEFAULT_FONT_SIZE)
    }

    /// Like [`Terminal::new`], with a font size in view points.
    pub fn with_font_size(family: &str, font_size: f32) -> Self {
        let family = family.trim();
        let family = if family.is_empty() { "OpenMono" } else { family };
        let list = if family.contains(',') || family.contains("Icons") {
            family.to_owned()
        } else {
            format!("{family}, {family} Icons")
        };
        let list: &'static str = Box::leak(list.into_boxed_str());
        let inbox: SharedInbox = Rc::new(RefCell::new(Inbox::default()));
        let waker: SharedWaker = Rc::new(RefCell::new(None));
        let net = Net::new(inbox.clone(), waker.clone());
        let inner = Inner {
            vt: Vt::new(DEFAULT_COLS, DEFAULT_ROWS),
            family: list,
            font_size: font_size.clamp(6.0, 48.0),
            net,
            status: Status::Idle,
            waker,
            inbox,
            metrics: None,
            layout: (0.0, 0.0),
            pending_resize: None,
            resize_due: None,
            sent_resize: None,
            scroll_accum: 0.0,
            touch: None,
            drag_anchor: None,
            dragging: false,
            drag_moved: false,
            mouse_button: 0,
            preedit: None,
            processed_bytes: 0,
            dirty: false,
        };
        Terminal(Rc::new(RefCell::new(inner)))
    }

    /// Registers the Rune waker the socket calls when bytes arrive (from `AppSpec::setup`).
    pub fn set_waker(&self, waker: rune::Waker) {
        *self.0.borrow().waker.borrow_mut() = Some(waker);
    }

    /// Opens the WebSocket to the PTY server. `url` is a `ws://` or `wss://` URL.
    pub fn connect(&self, url: &str) {
        let mut inner = self.0.borrow_mut();
        inner.net.disconnect();
        inner.inbox.borrow_mut().clear();
        inner.sent_resize = None;
        inner.preedit = None;
        inner.dragging = false;
        // A new shell starts on a clean screen, without the last one's modes or scrollback.
        inner.vt = Vt::new(inner.vt.cols, inner.vt.rows);
        match inner.net.connect(url) {
            Ok(()) => inner.status = Status::Connecting,
            Err(e) => inner.status = Status::Closed(e),
        }
        inner.dirty = true;
    }

    /// Closes the connection and kills the shell on the server (if it is still open).
    pub fn disconnect(&self) {
        let mut inner = self.0.borrow_mut();
        inner.net.disconnect();
        inner.inbox.borrow_mut().clear();
        inner.sent_resize = None;
        inner.pending_resize = None;
        inner.resize_due = None;
        inner.touch = None;
        inner.dragging = false;
        inner.preedit = None;
        inner.status = Status::Idle;
        inner.dirty = true;
    }

    /// The connection state: `Idle`, `Connecting`, `Connected`, `Closed(reason)` or `Exited(code)`.
    pub fn status(&self) -> Status {
        self.0.borrow().status.clone()
    }

    /// The window title set by the program through OSC 0/2 (empty when unset).
    pub fn title(&self) -> String {
        self.0.borrow().vt.title().to_owned()
    }

    /// The current screen size in cells.
    pub fn size(&self) -> (u16, u16) {
        let inner = self.0.borrow();
        (inner.vt.cols, inner.vt.rows)
    }

    /// Total PTY bytes fed into the VT so far (used by tests to time heavy output).
    pub fn processed_bytes(&self) -> u64 {
        self.0.borrow().processed_bytes
    }

    /// True when the viewport shows `needle` (used by the demo's timing readout).
    pub fn viewport_contains(&self, needle: &str) -> bool {
        let inner = self.0.borrow();
        let vt = &inner.vt;
        let top = vt.top_line();
        (0..usize::from(vt.rows)).any(|i| {
            let Some(row) = vt.line(top + i) else { return false };
            let mut text = String::new();
            for c in &row.cells {
                if !c.is_wide_tail() {
                    text.push_str(c.glyph());
                }
            }
            text.contains(needle)
        })
    }

    /// The selected text, if any.
    pub fn selection(&self) -> Option<String> {
        self.0.borrow().vt.selection_text()
    }

    /// Current scroll offset in lines above the live screen (0 at the bottom).
    pub fn scroll_offset(&self) -> usize {
        self.0.borrow().vt.scroll_offset()
    }

    /// Lines of scrollback currently held (bounded to about 5000).
    pub fn scrollback_len(&self) -> usize {
        self.0.borrow().vt.scrollback_len()
    }

    /// Drains socket events and bytes, applies a due resize, and reports whether anything the
    /// view reads changed. Call from `AppSpec::poll`. At most [`POLL_BUDGET`] bytes are fed per
    /// call; when more are queued the waker is called for the next frame.
    pub fn poll(&self, now: f64, tx: &mut Tx) -> bool {
        let mut inner = self.0.borrow_mut();
        let mut changed = std::mem::take(&mut inner.dirty);

        // 1. Socket events.
        let mut events = Vec::new();
        {
            let mut inbox = inner.inbox.borrow_mut();
            while let Some(ev) = inbox.next_event() {
                events.push(ev);
            }
        }
        for ev in events {
            match ev {
                NetEvent::Open => {
                    if inner.status == Status::Connecting {
                        inner.status = Status::Connected;
                        inner.sent_resize = None;
                        if inner.pending_resize.is_none() {
                            inner.pending_resize = Some((inner.vt.cols, inner.vt.rows));
                        }
                        inner.resize_due = Some(now);
                        changed = true;
                    }
                }
                NetEvent::Exit(code) => {
                    inner.status = Status::Exited(code);
                    inner.net.close_socket();
                    changed = true;
                }
                NetEvent::Closed(why) => {
                    if !matches!(inner.status, Status::Exited(_)) {
                        inner.status = Status::Closed(why);
                        inner.net.close_socket();
                        changed = true;
                    }
                }
            }
        }

        // 2. PTY bytes in this frame's batch.
        let mut batch = Vec::new();
        inner.inbox.borrow_mut().drain_data(POLL_BUDGET, &mut batch);
        if !batch.is_empty() {
            let replies = inner.vt.feed(&batch);
            inner.processed_bytes += batch.len() as u64;
            if !replies.is_empty() {
                inner.net.send_binary(&replies);
            }
            changed = true;
        }

        // 3. Debounced resize.
        if let Some(due) = inner.resize_due {
            if now >= due {
                inner.resize_due = None;
                if let Some((cols, rows)) = inner.pending_resize.take() {
                    if (cols, rows) != (inner.vt.cols, inner.vt.rows) {
                        inner.vt.resize(cols, rows);
                        changed = true;
                    }
                }
            } else {
                tx.wake_at(due);
            }
        }
        if inner.status == Status::Connected {
            let size = (inner.vt.cols, inner.vt.rows);
            if inner.sent_resize != Some(size) {
                inner.net.send_text(&format!("{{\"type\":\"resize\",\"cols\":{},\"rows\":{}}}", size.0, size.1));
                inner.sent_resize = Some(size);
            }
        }

        let more = inner.inbox.borrow().pending_data() > 0;
        let has_events = inner.inbox.borrow().has_events();
        let waker = inner.waker.borrow().clone();
        drop(inner);
        if more || has_events {
            if let Some(w) = waker {
                w();
            }
        }
        changed
    }

    /// The widget: fills the space it is given and draws the terminal in `theme`.
    /// `cx` supplies the display scale so the cell lands on whole device pixels.
    pub fn view<S: 'static>(&self, cx: &mut Cx<S>, theme: &TermTheme) -> El {
        let scale = cx.env().scale;
        let mut inner = self.0.borrow_mut();
        let m = match &inner.metrics {
            Some(m) => {
                // Re-measure only when the scale changed.
                if (m.scale - if scale > 0.0 { scale } else { 1.0 }).abs() < 1e-4 {
                    m.clone()
                } else {
                    let m = render::metrics(inner.family, inner.font_size, scale);
                    inner.metrics = Some(m.clone());
                    m
                }
            }
            None => {
                let m = render::metrics(inner.family, inner.font_size, scale);
                inner.metrics = Some(m.clone());
                m
            }
        };
        let cols = inner.vt.cols;
        let rows = inner.vt.rows;
        let grid_rows: Vec<Rc<GridRow>> = render::build_rows(&inner.vt, theme, &m);
        let title = inner.vt.title().to_owned();
        let cursor = inner.vt.cursor();
        let cursor_visible = inner.vt.cursor_visible() && inner.vt.scroll_offset() == 0;
        let cursor_shape = inner.vt.cursor_shape();
        let preedit = inner.preedit.clone();
        drop(inner);

        let cell_w = m.cell_w;
        let cell_h = m.cell_h;
        let grid_w = f32::from(cols) * cell_w;
        let grid_h = f32::from(rows) * cell_h;
        let cur_x = f32::from(cursor.col) * cell_w;
        let cur_y = f32::from(cursor.row) * cell_h;

        let term_key = self.clone();
        let mut screen = rune::grid(cols, cell_w, cell_h, grid_rows)
            .key(SCREEN_KEY)
            .w(grid_w)
            .h(grid_h)
            .focusable(true)
            .no_focus_ring()
            .label(if title.is_empty() { "Terminal".to_owned() } else { format!("Terminal: {title}") })
            .on_key_any(move |ev: &KeyEvent, tx: &mut Tx| term_key.on_key(ev, tx));
        if cursor_visible {
            screen = screen.grid_caret(cursor.col, cursor.row);
        }
        let term_drag = self.clone();
        let screen = screen.on_drag_any(move |d: &mut Drag, tx: &mut Tx| {
            let t = term_drag.clone();
            t.on_drag(d, tx);
        });

        let mut layer = el().key("nyx-term-layer").w(grid_w).h(grid_h).clip_soft(0.0).child(screen);

        // Cursor overlay.
        if cursor_visible {
            let color = theme.cursor;
            let mut shape = Shape::new();
            match cursor_shape {
                CursorShape::Bar => {
                    shape = shape.fill(vec![[0.0, 0.0], [2.0, 0.0], [2.0, cell_h], [0.0, cell_h]], color);
                }
                CursorShape::Underline => {
                    let uy = (cell_h - 2.0).max(0.0);
                    shape = shape.fill(vec![[0.0, uy], [cell_w, uy], [cell_w, cell_h], [0.0, cell_h]], color);
                }
                CursorShape::Block => {
                    shape = shape.fill(
                        vec![[0.0, 0.0], [cell_w, 0.0], [cell_w, cell_h], [0.0, cell_h]],
                        color.alpha(color.a * 0.45),
                    );
                }
            }
            layer = layer.child(
                canvas(shape)
                    .key("nyx-term-cursor")
                    .a11y_hidden()
                    .absolute(cur_x, cur_y)
                    .size(cell_w, cell_h)
                    .instant_changes()
                    .transition(Transition::none())
                    .inert(),
            );
        }

        // Input method composition, drawn over the cells from the cursor on.
        if let Some(pre) = &preedit {
            let fg = theme.foreground;
            let mut span = rune::Span::new(0, pre.text.len()).color(fg);
            span.underline = Some(fg);
            let caretx = pre
                .cursor
                .map(|(start, _)| rune::text::advance(pre.text.get(..start).unwrap_or(&pre.text), m.style));
            layer = layer.child(
                el().key("nyx-term-preedit")
                    .absolute(cur_x, cur_y)
                    .h(cell_h)
                    .fill(theme.background)
                    .inert()
                    .child(rune::rich(pre.text.clone(), vec![span]).font(m.style))
                    .children(caretx.map(|x| el().key("nyx-term-preedit-caret").absolute(x, 0.0).size(1.0, cell_h).fill(theme.cursor))),
            );
        }

        // The hidden caret element that turns the browser's input method on at the cursor cell.
        layer = layer.child(
            el().key("nyx-term-ime")
                .absolute(cur_x, cur_y)
                .size(cell_w, cell_h)
                .ime_cursor()
                .ime_purpose(rune::ImePurpose::Terminal),
        );

        let term_layout = self.clone();
        let term_wheel = self.clone();
        let term_touch = self.clone();
        let term_move = self.clone();
        el().key("nyx-term")
            .w_full()
            .h_full()
            .fill(theme.background)
            .clip_soft(0.0)
            .on_layout_any(move |rect: [f32; 4], tx: &mut Tx| {
                let t = term_layout.clone();
                t.on_layout(rect[2], rect[3], tx);
            })
            .on_wheel_any(move |ev: WheelEvent, tx: &mut Tx| {
                let t = term_wheel.clone();
                t.on_wheel(ev, tx)
            })
            .on_touch_any(move |ev: TouchEvent, tx: &mut Tx| {
                let t = term_touch.clone();
                t.on_touch(ev, tx)
            })
            .on_pointer_move_any(move |ev: PointerEvent, tx: &mut Tx| {
                let t = term_move.clone();
                t.on_pointer_move(ev, tx);
            })
            .child(layer)
    }

    // ---- Input handlers ---------------------------------------------------------------------

    fn cell_at(&self, x: f32, y: f32) -> (u16, u16) {
        let inner = self.0.borrow();
        let m = inner.metrics.clone().unwrap_or_else(|| render::metrics(inner.family, inner.font_size, 1.0));
        let cols = inner.vt.cols;
        let rows = inner.vt.rows;
        let col = ((x / m.cell_w).floor().max(0.0) as u32).min(u32::from(cols.saturating_sub(1))) as u16;
        let row = ((y / m.cell_h).floor().max(0.0) as u32).min(u32::from(rows.saturating_sub(1))) as u16;
        (col, row)
    }

    /// Computes the grid size that fits `w` by `h` view points and schedules a debounced resize.
    fn on_layout(&self, w: f32, h: f32, tx: &mut Tx) {
        if !(w > 0.0 && h > 0.0) {
            return;
        }
        let mut inner = self.0.borrow_mut();
        inner.layout = (w, h);
        let Some(m) = inner.metrics.clone() else { return };
        let now = tx.clock();
        let cols = ((w / m.cell_w).floor() as i64).clamp(2, 500) as u16;
        let rows = ((h / m.cell_h).floor() as i64).clamp(1, 300) as u16;
        if inner.pending_resize == Some((cols, rows)) {
            if let Some(due) = inner.resize_due {
                tx.wake_at(due);
            }
            return;
        }
        if inner.pending_resize.is_none() && inner.resize_due.is_none() && (cols, rows) == (inner.vt.cols, inner.vt.rows) {
            return;
        }
        inner.pending_resize = Some((cols, rows));
        inner.resize_due = Some(now + RESIZE_DEBOUNCE);
        tx.wake_at(now + RESIZE_DEBOUNCE);
        tx.request_poll();
    }

    /// Key handler: copy/paste chords, scrollback keys, then the encoded key for the PTY.
    /// Returns true when the key was consumed. Wire it to the focused screen (done by the view)
    /// and, optionally, to `AppSpec::on_key` as a fallback when nothing has focus.
    pub fn on_key(&self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let m = ev.mods;
        let mut inner = self.0.borrow_mut();

        // Ctrl+Shift+C (Cmd+Shift+C on macOS) copies the selection.
        if ev.is_command('c') && m.shift && !m.alt {
            if let Some(text) = inner.vt.selection_text() {
                if !text.is_empty() {
                    tx.copy(text);
                }
            }
            return true;
        }
        // Ctrl+Shift+V (Cmd+Shift+V on macOS) pastes the clipboard.
        if ev.is_command('v') && m.shift && !m.alt {
            tx.request_paste();
            return true;
        }
        // Shift+PageUp/PageDown/Home/End scroll the scrollback locally.
        if m.shift && !m.ctrl && !m.cmd && !m.alt {
            let page = (inner.vt.rows.saturating_sub(2)).max(1) as isize;
            match ev.key {
                rune::Key::PageUp => {
                    inner.vt.scroll_lines(page);
                    inner.dirty = true;
                    tx.request_poll();
                    return true;
                }
                rune::Key::PageDown => {
                    inner.vt.scroll_lines(-page);
                    inner.dirty = true;
                    tx.request_poll();
                    return true;
                }
                rune::Key::Home => {
                    inner.vt.scroll_to_top();
                    inner.dirty = true;
                    tx.request_poll();
                    return true;
                }
                rune::Key::End => {
                    inner.vt.scroll_to_bottom();
                    inner.dirty = true;
                    tx.request_poll();
                    return true;
                }
                _ => {}
            }
        }
        let Some(bytes) = encode_key(ev, inner.vt.app_cursor()) else {
            return false;
        };
        if inner.vt.scroll_offset() > 0 {
            inner.vt.scroll_to_bottom();
        }
        if inner.status == Status::Connected {
            inner.net.send_binary(&bytes);
        }
        inner.dirty = true;
        tx.request_poll();
        true
    }

    /// Sends raw input, for on-screen keys. Dropped unless a shell is connected.
    pub fn send(&self, bytes: &[u8]) {
        let mut inner = self.0.borrow_mut();
        if inner.status == Status::Connected {
            inner.vt.scroll_to_bottom();
            inner.dirty = true;
            inner.net.send_binary(bytes);
        }
    }

    /// Pastes text into the terminal (bracketed when the program enabled bracketed paste).
    pub fn paste(&self, text: &str, tx: &mut Tx) {
        if text.is_empty() {
            return;
        }
        let mut inner = self.0.borrow_mut();
        let bracketed = inner.vt.bracketed_paste();
        let norm = normalize_paste(text);
        inner.vt.scroll_to_bottom();
        if inner.status == Status::Connected {
            if bracketed {
                inner.net.send_binary(b"\x1b[200~");
            }
            for chunk in norm.as_bytes().chunks(PASTE_CHUNK) {
                inner.net.send_binary(chunk);
            }
            if bracketed {
                inner.net.send_binary(b"\x1b[201~");
            }
        }
        inner.dirty = true;
        tx.request_poll();
    }

    /// Input method events for the terminal's caret (wire with `App::on_ime`). Returns whether
    /// the view changed.
    pub fn ime(&self, ime: &Ime) -> bool {
        let mut inner = self.0.borrow_mut();
        match ime {
            Ime::Preedit(text, cursor, ..) => {
                let next = (!text.is_empty()).then(|| Preedit { text: text.clone(), cursor: *cursor });
                let changed = inner.preedit != next;
                inner.preedit = next;
                if changed {
                    inner.dirty = true;
                }
                changed
            }
            Ime::Commit(text) if !text.is_empty() => {
                inner.preedit = None;
                inner.vt.scroll_to_bottom();
                if inner.status == Status::Connected {
                    if text.contains(['\n', '\r']) {
                        let bracketed = inner.vt.bracketed_paste();
                        let norm = normalize_paste(text);
                        if bracketed {
                            inner.net.send_binary(b"\x1b[200~");
                        }
                        for chunk in norm.as_bytes().chunks(PASTE_CHUNK) {
                            inner.net.send_binary(chunk);
                        }
                        if bracketed {
                            inner.net.send_binary(b"\x1b[201~");
                        }
                    } else {
                        inner.net.send_binary(text.as_bytes());
                    }
                }
                inner.dirty = true;
                true
            }
            Ime::Disabled => {
                let changed = inner.preedit.take().is_some();
                if changed {
                    inner.dirty = true;
                }
                changed
            }
            _ => false,
        }
    }

    fn send_mouse(inner: &mut Inner, code: u8, col: u16, row: u16, release: bool, mods: rune::Mods) {
        let sgr = inner.vt.mouse_sgr();
        let bytes = encode_mouse(sgr, code, mouse_mods(mods.shift, mods.alt, mods.ctrl), col, row, release);
        inner.net.send_binary(&bytes);
    }

    fn on_drag(&self, d: &mut Drag, tx: &mut Tx) {
        tx.instant();
        let mods = tx.mods();
        let button = tx.button();
        let (col, row) = self.cell_at(d.x, d.y);
        let mut inner = self.0.borrow_mut();
        let mode = inner.vt.mouse_mode();

        // A program that asked for the mouse gets the report; Shift overrides to select text.
        if mode != MouseMode::Off && !mods.shift {
            let btn: u8 = match button {
                PointerButton::Middle => 1,
                PointerButton::Secondary => 2,
                _ => 0,
            };
            match d.phase {
                Phase::Down => {
                    inner.mouse_button = btn;
                    Self::send_mouse(&mut inner, btn, col, row, false, mods);
                }
                Phase::Move => {
                    if matches!(mode, MouseMode::Button | MouseMode::Any) {
                        let code = 32 + inner.mouse_button;
                        Self::send_mouse(&mut inner, code, col, row, false, mods);
                    }
                }
                Phase::Up => {
                    // Use the button remembered from the press: the release event's own button can differ.
                    let released = if btn == 0 && inner.mouse_button != 0 { inner.mouse_button } else { btn };
                    if mode != MouseMode::X10 {
                        Self::send_mouse(&mut inner, released, col, row, true, mods);
                    }
                    inner.mouse_button = 0;
                }
            }
            return;
        }
        if button != PointerButton::Primary {
            return;
        }
        if d.phase == Phase::Down {
            tx.focus(SCREEN_KEY, false);
        }
        let abs = inner.vt.top_line() + usize::from(row);
        match d.phase {
            Phase::Down => {
                inner.drag_anchor = None;
                match d.clicks {
                    2 => inner.vt.selection_word(abs, col),
                    3.. => inner.vt.selection_line(abs),
                    _ => {
                        inner.vt.selection_begin(abs, col);
                        inner.drag_anchor = Some((abs, col));
                    }
                }
                inner.dragging = true;
                inner.drag_moved = false;
                inner.dirty = true;
            }
            Phase::Move => {
                if inner.dragging && d.clicks == 1 {
                    if !inner.drag_moved && d.dx.hypot(d.dy) > 2.0 {
                        inner.drag_moved = true;
                    }
                    if inner.drag_moved {
                        inner.vt.selection_update(abs, col);
                        inner.dirty = true;
                    }
                }
            }
            Phase::Up => {
                // A plain click (no drag) clears the selection instead of leaving one cell selected.
                if inner.dragging && !inner.drag_moved && d.clicks == 1 {
                    inner.vt.selection_clear();
                }
                inner.dragging = false;
                inner.drag_anchor = None;
                inner.dirty = true;
            }
        }
        tx.request_poll();
    }

    fn on_wheel(&self, ev: WheelEvent, tx: &mut Tx) -> bool {
        let (col, row) = self.cell_at(ev.x, ev.y);
        let mut inner = self.0.borrow_mut();
        // A program reading the mouse gets wheel buttons 64/65.
        if inner.vt.mouse_mode() != MouseMode::Off && !ev.mods.shift {
            if ev.dy.abs() < 0.5 {
                return true;
            }
            let code: u8 = if ev.dy > 0.0 { 64 } else { 65 };
            Self::send_mouse(&mut inner, code, col, row, false, ev.mods);
            return true;
        }
        let m = inner.metrics.clone().unwrap_or_else(|| render::metrics(inner.family, inner.font_size, 1.0));
        let step = if ev.precise { m.cell_h } else { (m.cell_h * 0.5).max(4.0) };
        inner.scroll_accum += ev.dy;
        let lines = (inner.scroll_accum / step).trunc() as isize;
        if lines == 0 {
            return true;
        }
        inner.scroll_accum -= (lines as f32) * step;
        if inner.vt.alt_screen() {
            // The alternate screen has no scrollback: xterm's alternate scroll sends arrows.
            let app = inner.vt.app_cursor();
            let letter: &[u8] = if lines > 0 { b"A" } else { b"B" };
            let mut bytes = Vec::new();
            for _ in 0..lines.unsigned_abs().min(50) {
                if app {
                    bytes.extend_from_slice(&[0x1b, b'O', letter[0]]);
                } else {
                    bytes.extend_from_slice(&[0x1b, b'[', letter[0]]);
                }
            }
            inner.net.send_binary(&bytes);
        } else {
            // Positive dy moves content down, revealing older lines.
            inner.vt.scroll_lines(lines);
            inner.dirty = true;
        }
        tx.request_poll();
        true
    }

    fn on_touch(&self, ev: TouchEvent, tx: &mut Tx) -> bool {
        let mut inner = self.0.borrow_mut();
        match ev.phase {
            TouchPhase::Started => {
                inner.touch = Some((ev.id, ev.y));
                inner.scroll_accum = 0.0;
            }
            TouchPhase::Moved => {
                if let Some((id, last)) = inner.touch {
                    if id == ev.id {
                        let dy = ev.y - last;
                        inner.touch = Some((id, ev.y));
                        let m = inner.metrics.clone().unwrap_or_else(|| render::metrics(inner.family, inner.font_size, 1.0));
                        let step = m.cell_h.max(4.0);
                        inner.scroll_accum += dy;
                        let lines = (inner.scroll_accum / step).trunc() as isize;
                        if lines != 0 {
                            inner.scroll_accum -= (lines as f32) * step;
                            if inner.vt.alt_screen() {
                                let app = inner.vt.app_cursor();
                                let letter: u8 = if lines > 0 { b'A' } else { b'B' };
                                let mut bytes = Vec::new();
                                for _ in 0..lines.unsigned_abs().min(50) {
                                    if app {
                                        bytes.extend_from_slice(&[0x1b, b'O', letter]);
                                    } else {
                                        bytes.extend_from_slice(&[0x1b, b'[', letter]);
                                    }
                                }
                                inner.net.send_binary(&bytes);
                            } else {
                                inner.vt.scroll_lines(lines);
                                inner.dirty = true;
                            }
                        }
                        tx.request_poll();
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if inner.touch.is_some_and(|(id, _)| id == ev.id) {
                    inner.touch = None;
                }
            }
        }
        true
    }

    fn on_pointer_move(&self, ev: PointerEvent, tx: &mut Tx) {
        let mods = tx.mods();
        let mut inner = self.0.borrow_mut();
        let mode = inner.vt.mouse_mode();
        let report = match mode {
            MouseMode::Any => true,
            MouseMode::Button => ev.pressing,
            _ => false,
        };
        if !report || mods.shift {
            return;
        }
        let m = inner.metrics.clone().unwrap_or_else(|| render::metrics(inner.family, inner.font_size, 1.0));
        let cols = inner.vt.cols;
        let rows = inner.vt.rows;
        let col = ((ev.x / m.cell_w).floor().max(0.0) as u32).min(u32::from(cols.saturating_sub(1))) as u16;
        let row = ((ev.y / m.cell_h).floor().max(0.0) as u32).min(u32::from(rows.saturating_sub(1))) as u16;
        let btn = if ev.pressing { inner.mouse_button } else { 3 };
        Self::send_mouse(&mut inner, 32 + btn, col, row, false, mods);
    }
}

