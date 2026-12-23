//! Keyboard, mouse and paste encoding: Rune events and pointer state to the bytes a PTY expects.

use rune::{Key, KeyEvent};

/// The xterm modifier parameter for `CSI 1 ; m X`: 1 plus Shift (1), Alt (2), Ctrl (4).
fn mod_param(shift: bool, alt: bool, ctrl: bool) -> u8 {
    1 + u8::from(shift) + 2 * u8::from(alt) + 4 * u8::from(ctrl)
}

/// The single control byte a Ctrl chord makes for `c`, if any.
fn control_byte(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(c as u8 & 0x1f),
        'A'..='Z' => Some(c as u8 & 0x1f),
        ' ' | '@' | '2' | '`' => Some(0x00),
        '[' | '3' | '{' => Some(0x1b),
        '\\' | '4' | '|' => Some(0x1c),
        ']' | '5' | '}' => Some(0x1d),
        '^' | '6' | '~' => Some(0x1e),
        '_' | '7' | '/' => Some(0x1f),
        '?' | '8' => Some(0x7f),
        _ => None,
    }
}

fn tilde(code: u16, shift: bool, alt: bool, ctrl: bool) -> Vec<u8> {
    if !shift && !alt && !ctrl {
        format!("\x1b[{code}~").into_bytes()
    } else {
        format!("\x1b[{code};{}~", mod_param(shift, alt, ctrl)).into_bytes()
    }
}

/// Encode one key press for the PTY. `None` leaves the key to the app (for example Cmd chords on
/// macOS). Ctrl+Shift+C / Ctrl+Shift+V are handled by the terminal before this is called.
pub(crate) fn encode_key(ev: &KeyEvent, app_cursor: bool) -> Option<Vec<u8>> {
    let m = ev.mods;
    let mac = cfg!(target_os = "macos");
    // Off macOS a Ctrl chord arrives as `Key::Command`; Ctrl is also mirrored in `mods.ctrl`.
    let ctrl = m.ctrl || (m.cmd && !mac);
    let alt = m.alt;
    let shift = m.shift;
    // On macOS plain Cmd chords belong to the app.
    if mac && m.cmd && !m.ctrl && !matches!(ev.key, Key::Text(_)) {
        return None;
    }
    match &ev.key {
        Key::Text(s) => {
            if s.is_empty() {
                return None;
            }
            // Ctrl+Alt text (Windows AltGr, macOS Option layouts): the layout made a character.
            // It is text, with the modifiers spent.
            let layout_text = ctrl && alt && !shift;
            let mut out = Vec::new();
            if ctrl && !layout_text {
                // Ctrl+Space and Ctrl+letter arrive as text with `ctrl`.
                let mut chars = s.chars();
                let first = chars.next()?;
                if chars.next().is_none() && first.is_ascii() {
                    if let Some(b) = control_byte(first) {
                        if alt {
                            out.push(0x1b);
                        }
                        out.push(b);
                        return Some(out);
                    }
                }
            }
            if alt && !layout_text {
                out.push(0x1b);
            }
            out.extend_from_slice(s.as_bytes());
            Some(out)
        }
        Key::Command(c) => {
            if mac && !m.ctrl {
                return None;
            }
            let mut out = Vec::new();
            if let Some(b) = control_byte(*c) {
                if alt {
                    out.push(0x1b);
                }
                out.push(b);
                Some(out)
            } else if *c == ' ' {
                out.push(0x00);
                Some(out)
            } else {
                None
            }
        }
        Key::Enter => {
            let mut out = Vec::new();
            if alt || shift {
                out.push(0x1b);
            }
            out.push(b'\r');
            Some(out)
        }
        Key::Backspace => {
            let mut out = Vec::new();
            if alt {
                out.push(0x1b);
            }
            out.push(if ctrl && !alt { 0x08 } else { 0x7f });
            Some(out)
        }
        Key::Tab => {
            if shift {
                Some(b"\x1b[Z".to_vec())
            } else {
                let mut out = Vec::new();
                if alt {
                    out.push(0x1b);
                }
                out.push(b'\t');
                Some(out)
            }
        }
        Key::Escape => {
            let mut out = Vec::new();
            if alt {
                out.push(0x1b);
            }
            out.push(0x1b);
            Some(out)
        }
        Key::Up | Key::Down | Key::Right | Key::Left => {
            let (arrow, letter) = match ev.key {
                Key::Up => (b'A', 'A'),
                Key::Down => (b'B', 'B'),
                Key::Right => (b'C', 'C'),
                _ => (b'D', 'D'),
            };
            if !shift && !alt && !ctrl {
                if app_cursor {
                    Some(vec![0x1b, b'O', arrow])
                } else {
                    Some(vec![0x1b, b'[', arrow])
                }
            } else {
                Some(format!("\x1b[1;{}{letter}", mod_param(shift, alt, ctrl)).into_bytes())
            }
        }
        Key::Home | Key::End => {
            let letter = if ev.key == Key::Home { 'H' } else { 'F' };
            if !shift && !alt && !ctrl {
                if app_cursor {
                    Some(format!("\x1bO{letter}").into_bytes())
                } else {
                    Some(format!("\x1b[{letter}").into_bytes())
                }
            } else {
                Some(format!("\x1b[1;{}{letter}", mod_param(shift, alt, ctrl)).into_bytes())
            }
        }
        Key::Insert => Some(tilde(2, shift, alt, ctrl)),
        Key::Delete => Some(tilde(3, shift, alt, ctrl)),
        Key::PageUp => Some(tilde(5, shift, alt, ctrl)),
        Key::PageDown => Some(tilde(6, shift, alt, ctrl)),
        Key::Function(n) => {
            let n = *n;
            match n {
                1..=4 => {
                    let letter = char::from(b'P' + (n - 1));
                    if !shift && !alt && !ctrl {
                        Some(format!("\x1bO{letter}").into_bytes())
                    } else {
                        Some(format!("\x1b[1;{}{letter}", mod_param(shift, alt, ctrl)).into_bytes())
                    }
                }
                5 => Some(tilde(15, shift, alt, ctrl)),
                6 => Some(tilde(17, shift, alt, ctrl)),
                7 => Some(tilde(18, shift, alt, ctrl)),
                8 => Some(tilde(19, shift, alt, ctrl)),
                9 => Some(tilde(20, shift, alt, ctrl)),
                10 => Some(tilde(21, shift, alt, ctrl)),
                11 => Some(tilde(23, shift, alt, ctrl)),
                12 => Some(tilde(24, shift, alt, ctrl)),
                13 => Some(tilde(25, shift, alt, ctrl)),
                14 => Some(tilde(26, shift, alt, ctrl)),
                15 => Some(tilde(28, shift, alt, ctrl)),
                16 => Some(tilde(29, shift, alt, ctrl)),
                17 => Some(tilde(31, shift, alt, ctrl)),
                18 => Some(tilde(32, shift, alt, ctrl)),
                19 => Some(tilde(33, shift, alt, ctrl)),
                20 => Some(tilde(34, shift, alt, ctrl)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Normalise line endings in pasted text to carriage returns (what Enter sends).
pub(crate) fn normalize_paste(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\r');
            }
            '\n' => out.push('\r'),
            '\0' => {}
            c => out.push(c),
        }
    }
    out
}

/// Encode pasted text, wrapped in bracketed-paste markers when the program asked for them.
#[allow(dead_code)]
pub(crate) fn encode_paste(text: &str, bracketed: bool) -> Vec<u8> {
    let text = normalize_paste(text);
    let mut out = Vec::with_capacity(text.len() + 16);
    if bracketed {
        out.extend_from_slice(b"\x1b[200~");
    }
    out.extend_from_slice(text.as_bytes());
    if bracketed {
        out.extend_from_slice(b"\x1b[201~");
    }
    out
}

/// Mouse report modifier bits (xterm): Shift 4, Alt 8, Ctrl 16.
pub(crate) fn mouse_mods(shift: bool, alt: bool, ctrl: bool) -> u8 {
    u8::from(shift) * 4 + u8::from(alt) * 8 + u8::from(ctrl) * 16
}

/// Encode a mouse report. `code` is the xterm button code (0 left, 1 middle, 2 right, 32 motion
/// with a button, 64 wheel up, 65 wheel down); `release` marks a button release. `col` and `row`
/// are zero-based cells.
pub(crate) fn encode_mouse(sgr: bool, code: u8, mods: u8, col: u16, row: u16, release: bool) -> Vec<u8> {
    if sgr {
        let final_byte = if release { 'm' } else { 'M' };
        format!("\x1b[<{};{};{}{}", code + mods, u32::from(col) + 1, u32::from(row) + 1, final_byte).into_bytes()
    } else {
        // X10/normal encoding has room for columns and rows up to 222.
        let cb = code + mods + if release { 3 } else { 0 };
        let x = (col.min(221) as u8) + 33;
        let y = (row.min(221) as u8) + 33;
        vec![0x1b, b'[', b'M', cb, x, y]
    }
}
