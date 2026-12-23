//! `vte::Perform` implementation: turns parsed control sequences into [`VtState`] changes.

use vte::{Params, Perform};

use super::cell::{
    set_underline, Cell, CellColor, CursorShape, InlineText, MouseMode, BOLD, DIM, HIDDEN, INVERSE, ITALIC, STRIKE,
};
use super::{Cursor, VtState, MAX_TITLE};

/// The `i`-th top-level parameter, or 0 when absent.
fn par(p: &[&[u16]], i: usize) -> u16 {
    p.get(i).and_then(|s| s.first()).copied().unwrap_or(0)
}

/// The `i`-th parameter, or `default` when absent or zero.
fn pard(p: &[&[u16]], i: usize, default: u16) -> u16 {
    let v = par(p, i);
    if v == 0 { default } else { v }
}

impl VtState {
    fn vpa(&mut self, row: u16) {
        let (rows, origin) = (self.rows, self.origin_mode);
        let s = self.screen_mut();
        let top = if origin { s.scroll_top } else { 0 };
        let bottom = if origin { s.scroll_bottom } else { rows - 1 };
        s.cursor.row = top.saturating_add(row.max(1) - 1).min(bottom);
        s.cursor.wrap = false;
    }

    /// DECALN (`ESC # 8`): fill the screen with `E`.
    fn decaln(&mut self) {
        let (cols, rows) = (usize::from(self.cols), usize::from(self.rows));
        let (fg, bg) = (self.pen.fg, self.pen.bg);
        for r in 0..rows {
            if let Some(row) = self.screen_mut().lines.get_mut(r) {
                for c in 0..cols {
                    if let Some(cell) = row.cells.get_mut(c) {
                        *cell = Cell::blank(bg);
                        cell.fg = fg;
                        cell.text = InlineText::from_char('E');
                    }
                }
            }
        }
        let s = self.screen_mut();
        s.cursor = Cursor::default();
    }

    /// DECSTR (`CSI ! p`): soft reset of modes, pen and margins.
    fn soft_reset(&mut self) {
        self.pen = Default::default();
        self.insert = false;
        self.origin_mode = false;
        self.autowrap = true;
        self.cursor_visible = true;
        self.cursor_shape = CursorShape::Block;
        self.app_cursor = false;
        self.bracketed_paste = false;
        self.mouse_mode = MouseMode::Off;
        self.mouse_sgr = false;
        self.mouse_urxvt = false;
        self.newline_mode = false;
        self.selection = None;
        self.sel_anchor = None;
        let rows = self.rows;
        let s = self.screen_mut();
        s.scroll_top = 0;
        s.scroll_bottom = rows - 1;
        s.saved = Cursor::default();
        s.cursor.wrap = false;
    }

    fn set_cursor_shape(&mut self, ps: u16) {
        self.cursor_shape = match ps {
            0 | 1 | 2 => CursorShape::Block,
            3 | 4 => CursorShape::Underline,
            5 | 6 => CursorShape::Bar,
            _ => self.cursor_shape,
        };
    }

    /// SGR (`CSI Ps ; ... m`), including 256-colour and 24-bit colour in `;` and `:` forms.
    fn sgr(&mut self, p: &[&[u16]]) {
        let mut i = 0;
        while i < p.len() {
            let s = p[i];
            let code = s.first().copied().unwrap_or(0);
            match code {
                0 => self.pen = Default::default(),
                1 => self.pen.flags |= BOLD,
                2 => self.pen.flags |= DIM,
                3 => self.pen.flags |= ITALIC,
                4 => {
                    // `4` single, `4:0` off, `4:2` double, `4:3` curly, `4:4` dotted, `4:5` dashed.
                    let kind = match s.get(1).copied() {
                        None | Some(1) => 1,
                        Some(n) => n.min(5),
                    };
                    set_underline(&mut self.pen.flags, kind as u8);
                }
                5 | 6 => {}
                7 => self.pen.flags |= INVERSE,
                8 => self.pen.flags |= HIDDEN,
                9 => self.pen.flags |= STRIKE,
                21 => set_underline(&mut self.pen.flags, 2),
                22 => self.pen.flags &= !(BOLD | DIM),
                23 => self.pen.flags &= !ITALIC,
                24 => set_underline(&mut self.pen.flags, 0),
                25 => {}
                27 => self.pen.flags &= !INVERSE,
                28 => self.pen.flags &= !HIDDEN,
                29 => self.pen.flags &= !STRIKE,
                30..=37 => self.pen.fg = CellColor::Indexed((code - 30) as u8),
                38 | 48 | 58 => {
                    let mut color: Option<CellColor> = None;
                    let mode = s.get(1).copied();
                    if let Some(mode) = mode {
                        // Colon sub-parameters: `38:5:n`, `38:2:cs:r:g:b` or `38:2:r:g:b`.
                        if mode == 5 {
                            if let Some(n) = s.get(2) {
                                color = Some(CellColor::Indexed((*n).min(255) as u8));
                            }
                        } else if mode == 2 {
                            if s.len() >= 6 {
                                color = Some(CellColor::Rgb(s[3] as u8, s[4] as u8, s[5] as u8));
                            } else if s.len() >= 5 {
                                color = Some(CellColor::Rgb(s[2] as u8, s[3] as u8, s[4] as u8));
                            }
                        }
                    } else {
                        let mode = par(p, i + 1);
                        if mode == 5 {
                            color = Some(CellColor::Indexed(par(p, i + 2).min(255) as u8));
                            i += 2;
                        } else if mode == 2 {
                            color = Some(CellColor::Rgb(
                                par(p, i + 2) as u8,
                                par(p, i + 3) as u8,
                                par(p, i + 4) as u8,
                            ));
                            i += 4;
                        }
                    }
                    if let Some(c) = color {
                        match code {
                            38 => self.pen.fg = c,
                            48 => self.pen.bg = c,
                            _ => {}
                        }
                    }
                }
                39 => self.pen.fg = CellColor::Default,
                40..=47 => self.pen.bg = CellColor::Indexed((code - 40) as u8),
                49 => self.pen.bg = CellColor::Default,
                90..=97 => self.pen.fg = CellColor::Indexed((code - 90 + 8) as u8),
                100..=107 => self.pen.bg = CellColor::Indexed((code - 100 + 8) as u8),
                _ => {}
            }
            i += 1;
        }
    }
}

impl Perform for VtState {
    fn print(&mut self, c: char) {
        self.put_char(c);
    }

    fn execute(&mut self, byte: u8) {
        VtState::execute(self, byte);
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        let Some(&kind) = params.first() else { return };
        match kind {
            // Window / icon title.
            b"0" | b"2" => {
                let mut title = String::new();
                for (i, part) in params.iter().skip(1).enumerate() {
                    if i > 0 {
                        title.push(';');
                    }
                    title.push_str(&String::from_utf8_lossy(part));
                }
                self.title = title.chars().filter(|c| !c.is_control()).take(MAX_TITLE).collect();
            }
            // OSC 52 (remote clipboard writes) is ignored for security; OSC 8 (hyperlinks) and
            // other OSC commands are ignored too.
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char) {
        if ignore {
            return;
        }
        let p: Vec<&[u16]> = params.iter().collect();
        let private = intermediates.contains(&b'?');
        let gt = intermediates.contains(&b'>');
        match action {
            '@' => self.insert_chars(pard(&p, 0, 1)),
            'A' => self.cursor_up(pard(&p, 0, 1)),
            'B' | 'e' => self.cursor_down(pard(&p, 0, 1)),
            'C' | 'a' => self.cursor_right(pard(&p, 0, 1)),
            'D' => self.cursor_left(pard(&p, 0, 1)),
            'E' => {
                self.cursor_down(pard(&p, 0, 1));
                self.cursor_column(1);
            }
            'F' => {
                self.cursor_up(pard(&p, 0, 1));
                self.cursor_column(1);
            }
            'G' | '`' => self.cursor_column(pard(&p, 0, 1)),
            'H' | 'f' => self.cursor_position(pard(&p, 0, 1), pard(&p, 1, 1)),
            'I' => {
                for _ in 0..pard(&p, 0, 1) {
                    self.tab();
                }
            }
            'J' => self.erase_display(par(&p, 0)),
            'K' => self.erase_line(par(&p, 0)),
            'L' => self.insert_lines(pard(&p, 0, 1)),
            'M' => self.delete_lines(pard(&p, 0, 1)),
            'P' => self.delete_chars(pard(&p, 0, 1)),
            'S' => self.scroll_up(pard(&p, 0, 1)),
            // `CSI T` with 5 parameters is xterm's mouse highlight; ours never sends it.
            'T' => {
                if p.len() < 5 {
                    self.scroll_down(pard(&p, 0, 1));
                }
            }
            'X' => self.erase_chars(pard(&p, 0, 1)),
            'Z' => {
                for _ in 0..pard(&p, 0, 1) {
                    self.back_tab();
                }
            }
            // REP: repeat the last printed character.
            'b' => {
                let n = pard(&p, 0, 1).min(1000);
                if let Some(c) = self.last_char.and_then(|c| c.text.as_str().chars().next()) {
                    for _ in 0..n {
                        self.put_char(c);
                    }
                }
            }
            // Primary DA, secondary DA (`CSI > c`).
            'c' => {
                if gt {
                    self.reply(b"\x1b[>0;10;1c");
                } else if !private {
                    self.reply(b"\x1b[?1;2c");
                }
            }
            'd' => self.vpa(pard(&p, 0, 1)),
            'g' => self.clear_tab_stop(par(&p, 0)),
            'h' | 'l' => {
                let enable = action == 'h';
                for s in &p {
                    if let Some(&mode) = s.first() {
                        self.set_mode(private, enable, mode);
                    }
                }
            }
            'm' => {
                if !private {
                    self.sgr(&p);
                }
            }
            // DSR: `CSI 5 n` status, `CSI 6 n` cursor position; `CSI ? 6 n` reports with `?`.
            'n' => match par(&p, 0) {
                5 => self.reply(b"\x1b[0n"),
                6 => {
                    let c = self.screen().cursor;
                    let report = if private {
                        format!("\x1b[?{};{}R", c.row + 1, c.col + 1)
                    } else {
                        format!("\x1b[{};{}R", c.row + 1, c.col + 1)
                    };
                    self.reply(report.as_bytes());
                }
                _ => {}
            },
            // DECSCUSR (`CSI Ps SP q`).
            'q' if intermediates.contains(&b' ') => self.set_cursor_shape(par(&p, 0)),
            // DECSTBM: set scrolling region.
            'r' => {
                let top = par(&p, 0);
                let bottom = par(&p, 1);
                if top == 0 && bottom == 0 {
                    self.reset_scroll_region();
                } else {
                    let top = if top == 0 { 1 } else { top };
                    let bottom = if bottom == 0 { self.rows } else { bottom };
                    self.set_scroll_region(top, bottom);
                }
            }
            's' => {
                if !private {
                    self.save_cursor();
                }
            }
            'u' => {
                if !private {
                    self.restore_cursor();
                }
            }
            // DECSTR soft reset (`CSI ! p`); DECRQM (`CSI [?] Ps $ p`) is ignored.
            'p' if intermediates.contains(&b'!') => self.soft_reset(),
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], ignore: bool, byte: u8) {
        if ignore {
            return;
        }
        match intermediates.first() {
            Some(b'(') => {
                self.charsets[0] = byte == b'0';
                return;
            }
            Some(b')') => {
                self.charsets[1] = byte == b'0';
                return;
            }
            Some(b'#') => {
                if byte == b'8' {
                    self.decaln();
                }
                return;
            }
            _ => {}
        }
        match byte {
            b'7' => self.save_cursor(),
            b'8' => self.restore_cursor(),
            b'D' => self.linefeed(),
            b'E' => {
                self.linefeed();
                let s = self.screen_mut();
                s.cursor.col = 0;
            }
            b'H' => self.set_tab_stop(),
            b'M' => self.reverse_index(),
            b'c' => self.reset(),
            // Keypad modes and other single-character escapes.
            _ => {}
        }
    }
}
