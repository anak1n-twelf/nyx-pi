//! Unit tests for the VT emulator with recorded sequences.

use super::input::{encode_key, encode_mouse, encode_paste};
use super::*;
use rune::{Key, KeyEvent, Mods};

fn feed(vt: &mut Vt, s: &[u8]) {
    let _ = vt.feed(s);
}

fn line_text(vt: &Vt, abs: usize) -> String {
    let Some(row) = vt.line(abs) else { return String::new() };
    let mut out = String::new();
    for c in &row.cells {
        if c.is_wide_tail() {
            continue;
        }
        out.push_str(c.glyph());
    }
    out.trim_end().to_string()
}

#[test]
fn prints_text_and_scrolls_into_scrollback() {
    let mut vt = Vt::new(10, 3);
    feed(&mut vt, b"one\r\ntwo\r\nthree\r\nfour");
    assert_eq!(vt.scrollback_len(), 1);
    assert_eq!(line_text(&vt, 0), "one");
    assert_eq!(line_text(&vt, 1), "two");
    assert_eq!(line_text(&vt, 2), "three");
    assert_eq!(line_text(&vt, 3), "four");
    // Cursor sits just after the last printed cell on the last row.
    let c = vt.cursor();
    assert_eq!((c.row, c.col), (2, 4));
}

#[test]
fn wraps_at_the_last_column_and_marks_the_row() {
    let mut vt = Vt::new(5, 2);
    feed(&mut vt, b"abcde");
    assert_eq!(line_text(&vt, 0), "abcde");
    assert_eq!(vt.cursor().wrap, true);
    feed(&mut vt, b"f");
    assert_eq!(line_text(&vt, 0), "abcde");
    assert_eq!(line_text(&vt, 1), "f");
    assert!(vt.line(0).unwrap().wrapped);
    assert_eq!(vt.line(0).unwrap().cells[4].text.as_str(), "e");
}

#[test]
fn cursor_movement_and_erase() {
    let mut vt = Vt::new(10, 4);
    feed(&mut vt, b"\x1b[2;3H");
    assert_eq!((vt.cursor().row, vt.cursor().col), (1, 2));
    feed(&mut vt, b"\x1b[1;1Hhello\x1b[1;2H\x1b[K");
    assert_eq!(line_text(&vt, 0), "h");
    feed(&mut vt, b"\x1b[2J\x1b[Habc");
    let c = vt.cursor();
    assert_eq!((c.row, c.col), (0, 3));
    feed(&mut vt, b"X\x1b[1;1H\x1b[1@Y");
    assert_eq!(line_text(&vt, 0), "YabcX");
    feed(&mut vt, b"\x1b[1;1H\x1b[2P");
    assert_eq!(line_text(&vt, 0), "bcX");
    feed(&mut vt, b"\x1b[1;1H\x1b[2X");
    assert_eq!(line_text(&vt, 0), "  X");
}

#[test]
fn sgr_colours_256_and_true_colour() {
    let mut vt = Vt::new(20, 2);
    feed(&mut vt, b"\x1b[31mA\x1b[92mB\x1b[38;5;196mC\x1b[48;5;21mD\x1b[38;2;10;20;30mE\x1b[0mF");
    let row = &vt.line(0).unwrap().cells;
    assert_eq!(row[0].fg, CellColor::Indexed(1));
    assert_eq!(row[1].fg, CellColor::Indexed(10));
    assert_eq!(row[2].fg, CellColor::Indexed(196));
    assert_eq!(row[3].fg, CellColor::Indexed(196));
    assert_eq!(row[3].bg, CellColor::Indexed(21));
    assert_eq!(row[4].fg, CellColor::Rgb(10, 20, 30));
    assert_eq!(row[4].bg, CellColor::Indexed(21));
    assert_eq!(row[5].fg, CellColor::Default);
    assert_eq!(row[5].bg, CellColor::Default);
}

#[test]
fn sgr_colon_subparameters_and_attributes() {
    let mut vt = Vt::new(20, 2);
    feed(&mut vt, b"\x1b[1;2;3;4;7;9mA\x1b[38:2::1:2:3mB\x1b[48:5:100mC\x1b[4:3;22;23;24;27;29mD");
    let row = &vt.line(0).unwrap().cells;
    assert_eq!(row[0].flags & (BOLD | DIM | ITALIC | INVERSE | STRIKE), BOLD | DIM | ITALIC | INVERSE | STRIKE);
    assert_eq!(underline_of(row[0].flags), 1);
    assert_eq!(row[1].fg, CellColor::Rgb(1, 2, 3));
    assert_eq!(row[2].bg, CellColor::Indexed(100));
    assert_eq!(row[3].flags & (BOLD | DIM | ITALIC | INVERSE | STRIKE), 0);
    assert_eq!(underline_of(row[3].flags), 0);
    feed(&mut vt, b"\x1b[1;1H\x1b[4:3mX\x1b[4:2mY\x1b[4:4mZ\x1b[4:5mW\x1b[24mV");
    let row = &vt.line(0).unwrap().cells;
    assert_eq!(underline_of(row[0].flags), 3);
    assert_eq!(underline_of(row[1].flags), 2);
    assert_eq!(underline_of(row[2].flags), 4);
    assert_eq!(underline_of(row[3].flags), 5);
    assert_eq!(underline_of(row[4].flags), 0);
}

#[test]
fn wide_and_combining_characters() {
    let mut vt = Vt::new(10, 2);
    feed(&mut vt, "a中e\u{301}b".as_bytes());
    let row = &vt.line(0).unwrap().cells;
    assert_eq!(row[0].text.as_str(), "a");
    assert_eq!(row[1].width, 2);
    assert_eq!(row[1].text.as_str(), "中");
    assert_eq!(row[2].width, 0);
    assert!(row[2].is_wide_tail());
    assert_eq!(row[3].text.as_str(), "e\u{301}");
    assert_eq!(row[4].text.as_str(), "b");
    assert_eq!(vt.cursor().col, 5);
    // A wide character at the last column wraps to the next row.
    let mut vt = Vt::new(3, 2);
    feed(&mut vt, "ab中".as_bytes());
    assert_eq!(line_text(&vt, 0), "ab");
    assert_eq!(line_text(&vt, 1), "中");
}

#[test]
fn alternate_screen_saves_and_restores() {
    let mut vt = Vt::new(10, 2);
    feed(&mut vt, b"main\x1b[?1049h");
    assert!(vt.alt_screen());
    assert_eq!(line_text(&vt, 0), "");
    feed(&mut vt, b"alt");
    assert_eq!(line_text(&vt, 0), "alt");
    feed(&mut vt, b"\x1b[?1049l");
    assert!(!vt.alt_screen());
    assert_eq!(line_text(&vt, 0), "main");
    assert_eq!(vt.cursor().col, 4);
}

#[test]
fn scroll_region_limits_scrolling() {
    let mut vt = Vt::new(6, 4);
    // Rows 1..6: header row 0, scrolled rows 1..3.
    feed(&mut vt, b"HEAD\x1b[2;4r\x1b[2;1H");
    feed(&mut vt, b"a\r\nb\r\nc\r\nd\r\ne");
    assert_eq!(line_text(&vt, 0), "HEAD");
    assert_eq!(line_text(&vt, 1), "c");
    assert_eq!(line_text(&vt, 2), "d");
    assert_eq!(line_text(&vt, 3), "e");
    // Nothing went into scrollback: the top row is outside the region.
    assert_eq!(vt.scrollback_len(), 0);
    // Reset the region (cursor goes home), then reverse index at the top scrolls down.
    feed(&mut vt, b"\x1b[r\x1bM");
    assert_eq!(line_text(&vt, 0), "");
    assert_eq!(line_text(&vt, 1), "HEAD");
}

#[test]
fn insert_and_delete_lines() {
    let mut vt = Vt::new(6, 4);
    feed(&mut vt, b"1\r\n2\r\n3\r\n4\x1b[2;1H\x1b[L");
    assert_eq!(line_text(&vt, 0), "1");
    assert_eq!(line_text(&vt, 1), "");
    assert_eq!(line_text(&vt, 2), "2");
    assert_eq!(line_text(&vt, 3), "3");
    feed(&mut vt, b"\x1b[2;1H\x1b[2M");
    assert_eq!(line_text(&vt, 1), "3");
    assert_eq!(line_text(&vt, 2), "");
}

#[test]
fn modes_cursor_shape_and_visibility() {
    let mut vt = Vt::new(10, 2);
    assert!(vt.cursor_visible());
    feed(&mut vt, b"\x1b[?25l\x1b[3 q");
    assert!(!vt.cursor_visible());
    assert_eq!(vt.cursor_shape(), CursorShape::Underline);
    feed(&mut vt, b"\x1b[5 q");
    assert_eq!(vt.cursor_shape(), CursorShape::Bar);
    feed(&mut vt, b"\x1b[2 q\x1b[?25h");
    assert_eq!(vt.cursor_shape(), CursorShape::Block);
    assert!(vt.cursor_visible());
    assert!(!vt.app_cursor());
    feed(&mut vt, b"\x1b[?1h");
    assert!(vt.app_cursor());
    feed(&mut vt, b"\x1b[?1l");
    assert!(!vt.app_cursor());
}

#[test]
fn mouse_modes_and_encodings() {
    let mut vt = Vt::new(10, 2);
    assert_eq!(vt.mouse_mode(), MouseMode::Off);
    feed(&mut vt, b"\x1b[?9h");
    assert_eq!(vt.mouse_mode(), MouseMode::X10);
    feed(&mut vt, b"\x1b[?9l\x1b[?1000h");
    assert_eq!(vt.mouse_mode(), MouseMode::Normal);
    feed(&mut vt, b"\x1b[?1002h");
    assert_eq!(vt.mouse_mode(), MouseMode::Button);
    feed(&mut vt, b"\x1b[?1003h\x1b[?1006h");
    assert_eq!(vt.mouse_mode(), MouseMode::Any);
    assert!(vt.mouse_sgr());
    // SGR press, release, wheel.
    assert_eq!(encode_mouse(true, 0, 0, 4, 2, false), b"\x1b[<0;5;3M".to_vec());
    assert_eq!(encode_mouse(true, 0, 0, 4, 2, true), b"\x1b[<0;5;3m".to_vec());
    assert_eq!(encode_mouse(true, 64, 8, 0, 0, false), b"\x1b[<72;1;1M".to_vec());
    // X10: ESC [ M cb cx cy.
    assert_eq!(encode_mouse(false, 0, 0, 4, 2, false), vec![0x1b, b'[', b'M', 0, 37, 35]);
    assert_eq!(encode_mouse(false, 2, 4, 0, 0, true), vec![0x1b, b'[', b'M', 9, 33, 33]);
}

#[test]
fn bracketed_paste_flag_and_encoding() {
    let mut vt = Vt::new(10, 2);
    assert!(!vt.bracketed_paste());
    feed(&mut vt, b"\x1b[?2004h");
    assert!(vt.bracketed_paste());
    assert_eq!(encode_paste("a\r\nb\nc", true), b"\x1b[200~a\rb\rc\x1b[201~".to_vec());
    assert_eq!(encode_paste("a\nb", false), b"a\rb".to_vec());
    feed(&mut vt, b"\x1b[?2004l");
    assert!(!vt.bracketed_paste());
}

#[test]
fn answers_device_queries() {
    let mut vt = Vt::new(20, 5);
    // Primary DA.
    assert_eq!(vt.feed(b"\x1b[c"), b"\x1b[?1;2c".to_vec());
    // Secondary DA.
    assert_eq!(vt.feed(b"\x1b[>c"), b"\x1b[>0;10;1c".to_vec());
    // DSR status.
    assert_eq!(vt.feed(b"\x1b[5n"), b"\x1b[0n".to_vec());
    // Cursor position.
    feed(&mut vt, b"\x1b[3;7H");
    assert_eq!(vt.feed(b"\x1b[6n"), b"\x1b[3;7R".to_vec());
    // DA mixed in a stream with text.
    assert_eq!(vt.feed(b"hi\x1b[c!"), b"\x1b[?1;2c".to_vec());
    assert_eq!(line_text(&vt, 2), "      hi!");
}

#[test]
fn title_and_osc52_ignored() {
    let mut vt = Vt::new(10, 2);
    feed(&mut vt, b"\x1b]0;My Title\x07");
    assert_eq!(vt.title(), "My Title");
    feed(&mut vt, b"\x1b]2;Second;Title\x1b\\");
    assert_eq!(vt.title(), "Second;Title");
    // OSC 52 must not change anything the terminal exposes.
    let before = vt.title().to_string();
    feed(&mut vt, b"\x1b]52;c;c2VjcmV0\x07");
    assert_eq!(vt.title(), before);
    assert_eq!(vt.feed(b"\x1b]52;c;aGVsbG8=\x1b\\"), b"".to_vec());
    // A very long title is bounded.
    let long = format!("\x1b]0;{}\x07", "x".repeat(1000));
    feed(&mut vt, long.as_bytes());
    assert_eq!(vt.title().chars().count(), MAX_TITLE);
}

#[test]
fn ris_and_soft_reset() {
    let mut vt = Vt::new(10, 3);
    feed(&mut vt, b"\x1b[31m\x1b[?1h\x1b[2;2rtext");
    feed(&mut vt, b"\x1b[!p");
    assert!(!vt.app_cursor());
    assert_eq!(vt.cursor_shape(), CursorShape::Block);
    assert_eq!(line_text(&vt, 0), "text");
    feed(&mut vt, b"\x1bc");
    assert_eq!(line_text(&vt, 0), "");
    assert_eq!(vt.scrollback_len(), 0);
    assert_eq!(vt.cursor(), Cursor { col: 0, row: 0, wrap: false });
}

#[test]
fn decaln_and_dec_charset() {
    let mut vt = Vt::new(4, 2);
    feed(&mut vt, b"\x1b#8");
    assert_eq!(line_text(&vt, 0), "EEEE");
    assert_eq!(line_text(&vt, 1), "EEEE");
    assert_eq!(vt.cursor().col, 0);
    let mut vt = Vt::new(10, 1);
    feed(&mut vt, b"\x1b(0lqqk\x1b(Bx");
    assert_eq!(line_text(&vt, 0), "┌──┐x");
}

#[test]
fn tabs_and_repeat() {
    let mut vt = Vt::new(20, 2);
    feed(&mut vt, b"a\tb");
    assert_eq!(vt.cursor().col, 9);
    // Clear all tab stops (TBC 3), set one at column 5, then tab home and back.
    feed(&mut vt, b"\x1b[3g\x1b[1;6H\x1bH\x1b[1;1H\t");
    assert_eq!(vt.cursor().col, 5);
    feed(&mut vt, b"\x1b[Z");
    assert_eq!(vt.cursor().col, 0);
    let mut vt = Vt::new(10, 1);
    feed(&mut vt, b"ab\x1b[3b");
    assert_eq!(line_text(&vt, 0), "abbbb");
}

#[test]
fn scrollback_is_bounded_and_scrollable() {
    let mut vt = Vt::new(8, 2);
    for i in 0..(MAX_SCROLLBACK + 50) {
        feed(&mut vt, format!("l{i}\r\n").as_bytes());
    }
    assert!(vt.scrollback_len() <= MAX_SCROLLBACK);
    assert_eq!(vt.scrollback_len(), MAX_SCROLLBACK);
    // The oldest lines fell off; the newest scrollback line is MAX_SCROLLBACK-1 lines back.
    let total = vt.total_lines();
    assert_eq!(total, MAX_SCROLLBACK + 2);
    vt.scroll_lines(10);
    assert_eq!(vt.scroll_offset(), 10);
    assert_eq!(vt.top_line(), MAX_SCROLLBACK - 10);
    vt.scroll_to_bottom();
    assert_eq!(vt.scroll_offset(), 0);
    // A repaint in the primary screen still appends to scrollback.
    let before = vt.scrollback_len();
    feed(&mut vt, b"x\r\ny\r\n");
    assert!(vt.scrollback_len() >= before);
}

#[test]
fn selection_copy_and_drag_backwards() {
    let mut vt = Vt::new(10, 3);
    feed(&mut vt, b"hello\r\nworld");
    // Drag from (0,4) backwards to (0,1): "ello".
    vt.selection_begin(0, 4);
    vt.selection_update(0, 1);
    assert_eq!(vt.selection_text().as_deref(), Some("ello"));
    // The anchor stays at (0,4) while the moving end changes.
    vt.selection_update(0, 2);
    assert_eq!(vt.selection_text().as_deref(), Some("llo"));
    // Multi-line, trailing spaces trimmed.
    vt.selection_begin(0, 2);
    vt.selection_update(1, 4);
    assert_eq!(vt.selection_text().as_deref(), Some("llo\nworld"));
    assert_eq!(vt.selection_range_on(0), Some((2, 9)));
    assert_eq!(vt.selection_range_on(1), Some((0, 4)));
    vt.selection_word(1, 2);
    assert_eq!(vt.selection_text().as_deref(), Some("world"));
    vt.selection_line(0);
    assert_eq!(vt.selection_text().as_deref(), Some("hello"));
    vt.selection_clear();
    assert!(!vt.has_selection());
    // Shifted by scrollback trimming: selection moves with its line.
    let mut vt = Vt::new(4, 1);
    for i in 0..(MAX_SCROLLBACK + 5) {
        feed(&mut vt, format!("{i}\r\n").as_bytes());
    }
    vt.scroll_lines(1);
    vt.selection_begin(0, 0);
    vt.selection_update(0, 1);
    assert!(vt.selection_text().is_some());
}

#[test]
fn resize_keeps_content_and_clamps_cursor() {
    let mut vt = Vt::new(10, 4);
    feed(&mut vt, b"\x1b[4;10HZ");
    vt.resize(5, 2);
    assert_eq!(vt.cols, 5);
    assert_eq!(vt.rows, 2);
    assert!(vt.cursor().col < 5 && vt.cursor().row < 2);
    // Shrinking rows pushes the top lines into scrollback.
    assert!(vt.scrollback_len() >= 2);
    let mut vt = Vt::new(5, 2);
    feed(&mut vt, b"abcdefgh");
    vt.resize(10, 3);
    assert_eq!(line_text(&vt, 0), "abcde");
    assert_eq!(line_text(&vt, 1), "fgh");
}

#[test]
fn key_encoding_control_alt_arrows_and_functions() {
    let key = |key: Key, mods: Mods| KeyEvent { key, mods };
    let none = Mods::default();
    let ctrl = Mods { ctrl: true, ..Mods::default() };
    let shift = Mods { shift: true, ..Mods::default() };
    let alt = Mods { alt: true, ..Mods::default() };

    // Plain text, including Spanish.
    assert_eq!(encode_key(&key(Key::Text("ñ".into()), none), false).unwrap(), "ñ".as_bytes());
    assert_eq!(encode_key(&key(Key::Text("á".into()), none), false).unwrap(), "á".as_bytes());
    // Enter, backspace, tab, escape.
    assert_eq!(encode_key(&key(Key::Enter, none), false).unwrap(), b"\r");
    assert_eq!(encode_key(&key(Key::Backspace, none), false).unwrap(), b"\x7f");
    assert_eq!(encode_key(&key(Key::Tab, none), false).unwrap(), b"\t");
    assert_eq!(encode_key(&key(Key::Tab, shift), false).unwrap(), b"\x1b[Z");
    assert_eq!(encode_key(&key(Key::Escape, none), false).unwrap(), b"\x1b");
    // Ctrl+C is interrupt (0x03), Ctrl+Space is NUL.
    assert_eq!(encode_key(&key(Key::Command('c'), Mods { cmd: true, ctrl: true, ..none }), false).unwrap(), b"\x03");
    assert_eq!(encode_key(&key(Key::Command('a'), Mods { cmd: true, ctrl: true, ..none }), false).unwrap(), b"\x01");
    assert_eq!(encode_key(&key(Key::Text(" ".into()), ctrl), false).unwrap(), b"\x00");
    assert_eq!(encode_key(&key(Key::Command('['), ctrl), false).unwrap(), b"\x1b");
    // Alt is an ESC prefix.
    assert_eq!(encode_key(&key(Key::Text("b".into()), alt), false).unwrap(), b"\x1bb");
    assert_eq!(encode_key(&key(Key::Text("f".into()), Mods { alt: true, ..none }), false).unwrap(), b"\x1bf");
    // AltGr text passes through as text.
    assert_eq!(encode_key(&key(Key::Text("@".into()), Mods { ctrl: true, alt: true, ..none }), false).unwrap(), b"@");
    // Arrows in normal and application cursor mode.
    assert_eq!(encode_key(&key(Key::Up, none), false).unwrap(), b"\x1b[A");
    assert_eq!(encode_key(&key(Key::Up, none), true).unwrap(), b"\x1bOA");
    assert_eq!(encode_key(&key(Key::Left, none), true).unwrap(), b"\x1bOD");
    assert_eq!(encode_key(&key(Key::Home, none), true).unwrap(), b"\x1bOH");
    assert_eq!(encode_key(&key(Key::End, none), false).unwrap(), b"\x1b[F");
    assert_eq!(encode_key(&key(Key::Right, Mods { ctrl: true, ..none }), false).unwrap(), b"\x1b[1;5C");
    assert_eq!(encode_key(&key(Key::Left, alt), false).unwrap(), b"\x1b[1;3D");
    // Editing keys and function keys.
    assert_eq!(encode_key(&key(Key::Insert, none), false).unwrap(), b"\x1b[2~");
    assert_eq!(encode_key(&key(Key::Delete, none), false).unwrap(), b"\x1b[3~");
    assert_eq!(encode_key(&key(Key::PageUp, none), false).unwrap(), b"\x1b[5~");
    assert_eq!(encode_key(&key(Key::PageDown, none), false).unwrap(), b"\x1b[6~");
    assert_eq!(encode_key(&key(Key::Function(1), none), false).unwrap(), b"\x1bOP");
    assert_eq!(encode_key(&key(Key::Function(4), none), false).unwrap(), b"\x1bOS");
    assert_eq!(encode_key(&key(Key::Function(5), none), false).unwrap(), b"\x1b[15~");
    assert_eq!(encode_key(&key(Key::Function(12), none), false).unwrap(), b"\x1b[24~");
    assert_eq!(encode_key(&key(Key::Function(5), shift), false).unwrap(), b"\x1b[15;2~");
}
