//! WebSocket transport between the terminal and the PTY server.
//!
//! On wasm32 this uses the browser's `WebSocket`; on other targets it is a stub so the crate's
//! VT logic can be unit-tested natively.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Connection state of a [`Terminal`](crate::Terminal).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Idle,
    Connecting,
    Connected,
    Closed(String),
    /// The server sent `{"type":"exit","code":...}` before closing; `None` when the code is null.
    Exited(Option<i32>),
}

impl Status {
    /// A short human-readable description, for status bars.
    pub fn label(&self) -> String {
        match self {
            Status::Idle => "idle".to_owned(),
            Status::Connecting => "connecting…".to_owned(),
            Status::Connected => "connected".to_owned(),
            Status::Closed(why) => format!("closed: {why}"),
            Status::Exited(Some(code)) => format!("exited ({code})"),
            Status::Exited(None) => "exited".to_owned(),
        }
    }
}

/// How many bytes of PTY output may wait to be processed before the connection is dropped as
/// overflow; this bounds the terminal's memory under a flood of output.
pub(crate) const MAX_QUEUED_BYTES: usize = 32 * 1024 * 1024;

/// Events from the socket, delivered to the terminal's poll.
pub(crate) enum NetEvent {
    Open,
    Exit(Option<i32>),
    Closed(String),
}

/// Shared buffer between the socket callbacks and the terminal.
#[derive(Default)]
pub(crate) struct Inbox {
    data: Vec<u8>,
    read: usize,
    events: VecDeque<NetEvent>,
}

impl Inbox {
    /// Appends PTY bytes; false when the queue would exceed [`MAX_QUEUED_BYTES`].
    pub(crate) fn push_data(&mut self, bytes: &[u8]) -> bool {
        let pending = self.data.len() - self.read;
        if pending + bytes.len() > MAX_QUEUED_BYTES {
            return false;
        }
        if self.read == self.data.len() {
            self.data.clear();
            self.read = 0;
        }
        self.data.extend_from_slice(bytes);
        true
    }

    pub(crate) fn push_event(&mut self, ev: NetEvent) {
        self.events.push_back(ev);
    }

    pub(crate) fn pending_data(&self) -> usize {
        self.data.len() - self.read
    }

    pub(crate) fn has_events(&self) -> bool {
        !self.events.is_empty()
    }

    pub(crate) fn next_event(&mut self) -> Option<NetEvent> {
        self.events.pop_front()
    }

    /// Copies up to `budget` pending bytes into `out`.
    pub(crate) fn drain_data(&mut self, budget: usize, out: &mut Vec<u8>) {
        let pending = self.pending_data();
        let n = pending.min(budget);
        if n == 0 {
            return;
        }
        out.extend_from_slice(&self.data[self.read..self.read + n]);
        self.read += n;
        if self.read == self.data.len() {
            self.data.clear();
            self.read = 0;
        } else if self.read > 1024 * 1024 {
            self.data.drain(..self.read);
            self.read = 0;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.data.clear();
        self.read = 0;
        self.events.clear();
    }
}

pub(crate) type SharedInbox = Rc<RefCell<Inbox>>;
pub(crate) type SharedWaker = Rc<RefCell<Option<rune::Waker>>>;

fn wake(waker: &SharedWaker) {
    let w = waker.borrow().clone();
    if let Some(w) = w {
        w();
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{BinaryType, CloseEvent, Event, MessageEvent, WebSocket};

    type Hole<T> = Rc<RefCell<Option<Closure<dyn FnMut(T)>>>>;

    pub(crate) struct Net {
        socket: Option<WebSocket>,
        inbox: SharedInbox,
        waker: SharedWaker,
        on_open: Hole<Event>,
        on_message: Hole<MessageEvent>,
        on_close: Hole<CloseEvent>,
        on_error: Hole<Event>,
        /// Set once the server sent its exit message, so the close that follows keeps `Exited`.
        exited: Rc<std::cell::Cell<bool>>,
    }

    /// Reads `{"type":"exit","code":<number|null>}` without a JSON dependency.
    fn parse_exit(text: &str) -> Option<Option<i32>> {
        let kind_at = text.find("\"type\"")?;
        let after = &text[kind_at + 6..];
        let colon = after.find(':')?;
        let value = after[colon + 1..].trim_start();
        if !value.starts_with("\"exit\"") {
            return None;
        }
        let code_at = text.find("\"code\"")?;
        let rest = text[code_at + 6..].trim_start();
        let rest = rest.strip_prefix(':')?.trim_start();
        if rest.starts_with("null") {
            return Some(None);
        }
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-')).unwrap_or(rest.len());
        rest[..end].parse::<i32>().ok().map(Some)
    }

    impl Net {
        pub(crate) fn new(inbox: SharedInbox, waker: SharedWaker) -> Self {
            Self {
                socket: None,
                inbox,
                waker,
                on_open: Rc::new(RefCell::new(None)),
                on_message: Rc::new(RefCell::new(None)),
                on_close: Rc::new(RefCell::new(None)),
                on_error: Rc::new(RefCell::new(None)),
                exited: Rc::new(std::cell::Cell::new(false)),
            }
        }

        pub(crate) fn connect(&mut self, url: &str) -> Result<(), String> {
            self.disconnect();
            self.exited.set(false);
            // A page served over https may only open wss:// sockets.
            let mut url = url.to_owned();
            if url.starts_with("ws://") {
                if let Some(win) = web_sys::window() {
                    if win.location().protocol().is_ok_and(|p| p == "https:") {
                        url = format!("wss://{}", &url[5..]);
                    }
                }
            }
            let ws = WebSocket::new(&url).map_err(|e| js_err(&e))?;
            ws.set_binary_type(BinaryType::Arraybuffer);
            self.inbox.borrow_mut().clear();

            let inbox = self.inbox.clone();
            let waker = self.waker.clone();
            let on_open = Closure::<dyn FnMut(Event)>::new(move |_e: Event| {
                inbox.borrow_mut().push_event(NetEvent::Open);
                wake(&waker);
            });
            ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
            *self.on_open.borrow_mut() = Some(on_open);

            let inbox = self.inbox.clone();
            let waker = self.waker.clone();
            let exited = self.exited.clone();
            let ws_for_msg = ws.clone();
            let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
                let data = e.data();
                if let Ok(buf) = data.clone().dyn_into::<js_sys::ArrayBuffer>() {
                    let arr = js_sys::Uint8Array::new(&buf);
                    let mut bytes = vec![0u8; arr.length() as usize];
                    arr.copy_to(&mut bytes);
                    if !inbox.borrow_mut().push_data(&bytes) {
                        inbox.borrow_mut().clear();
                        inbox.borrow_mut().push_event(NetEvent::Closed("output exceeded the buffer limit".to_owned()));
                        let _ = ws_for_msg.close();
                    }
                } else if let Ok(text) = data.dyn_into::<js_sys::JsString>() {
                    let text = String::from(text);
                    if let Some(code) = parse_exit(&text) {
                        exited.set(true);
                        inbox.borrow_mut().push_event(NetEvent::Exit(code));
                    }
                }
                wake(&waker);
            });
            ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
            *self.on_message.borrow_mut() = Some(on_message);

            let inbox = self.inbox.clone();
            let waker = self.waker.clone();
            let exited = self.exited.clone();
            let on_close = Closure::<dyn FnMut(CloseEvent)>::new(move |e: CloseEvent| {
                if !exited.get() {
                    let reason = e.reason();
                    let why = if !reason.is_empty() {
                        reason
                    } else if e.code() != 0 {
                        format!("connection closed (code {})", e.code())
                    } else {
                        "connection lost".to_owned()
                    };
                    inbox.borrow_mut().push_event(NetEvent::Closed(why));
                }
                wake(&waker);
            });
            ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
            *self.on_close.borrow_mut() = Some(on_close);

            let inbox = self.inbox.clone();
            let waker = self.waker.clone();
            let on_error = Closure::<dyn FnMut(Event)>::new(move |_e: Event| {
                // A close event follows every error; just make sure a frame is scheduled.
                inbox.borrow_mut().push_event(NetEvent::Closed("connection error".to_owned()));
                wake(&waker);
            });
            ws.set_onerror(Some(on_error.as_ref().unchecked_ref()));
            *self.on_error.borrow_mut() = Some(on_error);

            self.socket = Some(ws);
            Ok(())
        }

        pub(crate) fn disconnect(&mut self) {
            if let Some(ws) = self.socket.take() {
                ws.set_onopen(None);
                ws.set_onmessage(None);
                ws.set_onclose(None);
                ws.set_onerror(None);
                let _ = ws.close();
            }
            *self.on_open.borrow_mut() = None;
            *self.on_message.borrow_mut() = None;
            *self.on_close.borrow_mut() = None;
            *self.on_error.borrow_mut() = None;
        }

        pub(crate) fn close_socket(&mut self) {
            if let Some(ws) = self.socket.take() {
                ws.set_onopen(None);
                ws.set_onmessage(None);
                ws.set_onclose(None);
                ws.set_onerror(None);
                let _ = ws.close();
            }
        }

        #[allow(dead_code)]
        pub(crate) fn is_open(&self) -> bool {
            self.socket.as_ref().is_some_and(|ws| ws.ready_state() == WebSocket::OPEN)
        }

        pub(crate) fn send_binary(&self, bytes: &[u8]) {
            if let Some(ws) = &self.socket {
                if ws.ready_state() == WebSocket::OPEN {
                    let _ = ws.send_with_u8_array(bytes);
                }
            }
        }

        pub(crate) fn send_text(&self, text: &str) {
            if let Some(ws) = &self.socket {
                if ws.ready_state() == WebSocket::OPEN {
                    let _ = ws.send_with_str(text);
                }
            }
        }
    }

    fn js_err(e: &JsValue) -> String {
        e.as_string().unwrap_or_else(|| format!("{e:?}"))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;

    pub(crate) struct Net {
        #[allow(dead_code)]
        inbox: SharedInbox,
        #[allow(dead_code)]
        waker: SharedWaker,
    }

    impl Net {
        pub(crate) fn new(inbox: SharedInbox, waker: SharedWaker) -> Self {
            Self { inbox, waker }
        }

        pub(crate) fn connect(&mut self, _url: &str) -> Result<(), String> {
            Err("the WebSocket transport is only available in the browser (wasm32)".to_owned())
        }

        pub(crate) fn disconnect(&mut self) {}
        pub(crate) fn close_socket(&mut self) {}
        #[allow(dead_code)]
        pub(crate) fn is_open(&self) -> bool {
            false
        }
        pub(crate) fn send_binary(&self, _bytes: &[u8]) {}
        pub(crate) fn send_text(&self, _text: &str) {}
    }
}

pub(crate) use imp::Net;
