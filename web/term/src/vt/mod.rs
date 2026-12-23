//! Pure-Rust VT emulator: grid, scrollback, modes, selection and replies.
//!
//! The byte parser is `vte`; the screen model, modes, replies, scrollback and selection are ours.

pub mod cell;
mod input;
mod parse;
#[cfg(test)]
mod tests;

pub use cell::*;
pub(crate) use input::{encode_key, encode_mouse, mouse_mods, normalize_paste};

use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};

/// Lines of scrollback kept for the primary screen.
pub const MAX_SCROLLBACK: usize = 5000;
/// Hard limit on a title set through OSC 0/2.
pub const MAX_TITLE: usize = 256;

/// Cursor style and visibility, mouse mode etc. are exposed through getters on `VtState`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    pub col: u16,
    pub row: u16,
    /// Deferred wrap: a character was printed in the last column.
    pub wrap: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pen {
    pub fg: CellColor,
    pub bg: CellColor,
    pub flags: u16,
}

impl Default for Pen {
    fn default() -> Self {
        Self { fg: CellColor::Default, bg: CellColor::Default, flags: 0 }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Screen {
    pub lines: Vec<Row>,
    /// Inclusive top and bottom margins of the scroll region.
    pub scroll_top: u16,
    pub scroll_bottom: u16,
    pub cursor: Cursor,
    pub saved: Cursor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    /// Anchor and end in absolute virtual line coordinates (start <= end after normalize).
    pub start_line: usize,
    pub start_col: u16,
    pub end_line: usize,
    pub end_col: u16,
}

impl Selection {
    fn normalized(a: (usize, u16), b: (usize, u16)) -> Self {
        if a <= b {
            Self { start_line: a.0, start_col: a.1, end_line: b.0, end_col: b.1 }
        } else {
            Self { start_line: b.0, start_col: b.1, end_line: a.0, end_col: a.1 }
        }
    }
}

/// Wrapper owning the streaming parser, dereferencing to the screen state.
pub struct Vt {
    parser: vte::Parser,
    state: VtState,
}

impl Vt {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self { parser: vte::Parser::new(), state: VtState::new(cols, rows) }
    }

    /// Feed bytes from the PTY. Returns bytes to write back (device query answers).
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<u8> {
        if bytes.is_empty() {
            return Vec::new();
        }
        // Bounded slices keep any single pathological unterminated OSC from growing without limit
        // inside the parser between calls; vte keeps streaming state across slices.
        for chunk in bytes.chunks(16 * 1024) {
            self.parser.advance(&mut self.state, chunk);
        }
        std::mem::take(&mut self.state.replies)
    }
}

impl Deref for Vt {
    type Target = VtState;
    fn deref(&self) -> &VtState {
        &self.state
    }
}

impl DerefMut for Vt {
    fn deref_mut(&mut self) -> &mut VtState {
        &mut self.state
    }
}

/// Emulator state (everything but the streaming parser).
pub struct VtState {
    pub cols: u16,
    pub rows: u16,
    pub(crate) main: Screen,
    pub(crate) alt: Screen,
    pub(crate) alt_active: bool,
    pub(crate) scrollback: VecDeque<Row>,
    pub(crate) pen: Pen,
    pub(crate) cursor_visible: bool,
    pub(crate) cursor_shape: CursorShape,
    pub(crate) app_cursor: bool,
    pub(crate) autowrap: bool,
    pub(crate) insert: bool,
    pub(crate) newline_mode: bool,
    pub(crate) bracketed_paste: bool,
    pub(crate) mouse_mode: MouseMode,
    pub(crate) mouse_sgr: bool,
    pub(crate) mouse_urxvt: bool,
    pub(crate) origin_mode: bool,
    pub(crate) title: String,
    pub(crate) scroll_offset: usize,
    pub(crate) selection: Option<Selection>,
    /// The fixed end of a drag selection (kept apart from the normalized selection so dragging
    /// back past the anchor works).
    pub(crate) sel_anchor: Option<(usize, u16)>,
    pub(crate) selecting: bool,
    pub(crate) replies: Vec<u8>,
    pub(crate) next_id: u64,
    pub(crate) last_char: Option<Cell>,
    pub(crate) charsets: [bool; 2],
    pub(crate) active_charset: usize,
    pub(crate) tabs: Vec<bool>,
    pub(crate) bell: u32,
}

impl VtState {
    pub fn new(cols: u16, rows: u16) -> Self {
        let cols = cols.clamp(2, 500);
        let rows = rows.clamp(1, 300);
        let mut next_id = 1u64;
        let main = Screen::new(rows, cols, &mut next_id);
        let alt = Screen::new(rows, cols, &mut next_id);
        Self {
            cols,
            rows,
            main,
            alt,
            alt_active: false,
            scrollback: VecDeque::new(),
            pen: Pen::default(),
            cursor_visible: true,
            cursor_shape: CursorShape::Block,
            app_cursor: false,
            autowrap: true,
            insert: false,
            newline_mode: false,
            bracketed_paste: false,
            mouse_mode: MouseMode::Off,
            mouse_sgr: false,
            mouse_urxvt: false,
            origin_mode: false,
            title: String::new(),
            scroll_offset: 0,
            selection: None,
            sel_anchor: None,
            selecting: false,
            replies: Vec::new(),
            next_id,
            last_char: None,
            charsets: [false; 2],
            active_charset: 0,
            tabs: tab_stops(cols),
            bell: 0,
        }
    }

    // ---- Public read accessors -------------------------------------------------------------

    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn cursor(&self) -> Cursor {
        self.screen().cursor
    }
    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }
    pub fn cursor_shape(&self) -> CursorShape {
        self.cursor_shape
    }
    pub fn alt_screen(&self) -> bool {
        self.alt_active
    }
    pub fn bracketed_paste(&self) -> bool {
        self.bracketed_paste
    }
    pub fn app_cursor(&self) -> bool {
        self.app_cursor
    }
    pub fn mouse_mode(&self) -> MouseMode {
        self.mouse_mode
    }
    pub fn mouse_sgr(&self) -> bool {
        self.mouse_sgr
    }
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }
    pub fn bell_count(&self) -> u32 {
        self.bell
    }
    pub fn selection_text(&self) -> Option<String> {
        self.selection.map(|s| self.text_for(s))
    }
    pub fn has_selection(&self) -> bool {
        self.selection.is_some()
    }
    pub fn preedit_visible(&self) -> bool {
        false
    }

    /// Total number of absolute virtual lines (scrollback + viewport).
    pub fn total_lines(&self) -> usize {
        if self.alt_active { usize::from(self.rows) } else { self.scrollback.len() + usize::from(self.rows) }
    }

    /// Absolute line at the top of the viewport for the current scroll offset.
    pub fn top_line(&self) -> usize {
        if self.alt_active { 0 } else { self.scrollback.len().saturating_sub(self.scroll_offset) }
    }

    /// Line by absolute virtual index.
    pub fn line(&self, abs: usize) -> Option<&Row> {
        if self.alt_active {
            self.alt.lines.get(abs)
        } else if abs < self.scrollback.len() {
            self.scrollback.get(abs)
        } else {
            self.main.lines.get(abs - self.scrollback.len())
        }
    }

    pub(crate) fn screen(&self) -> &Screen {
        if self.alt_active { &self.alt } else { &self.main }
    }

    pub(crate) fn screen_mut(&mut self) -> &mut Screen {
        if self.alt_active { &mut self.alt } else { &mut self.main }
    }

    // ---- Construction helpers --------------------------------------------------------------

    fn blank_row(&mut self) -> Row {
        let id = self.next_id;
        self.next_id += 1;
        Row::new(id, usize::from(self.cols))
    }

    #[allow(dead_code)]
    fn blank_row_bg(&mut self, bg: CellColor) -> Row {
        let id = self.next_id;
        self.next_id += 1;
        let mut row = Row::new(id, usize::from(self.cols));
        for c in &mut row.cells {
            c.bg = bg;
        }
        row
    }

    // ---- Output / printing -----------------------------------------------------------------

    fn map_charset(&self, c: char) -> char {
        if self.active_charset < 2 && self.charsets[self.active_charset] {
            dec_special(c)
        } else {
            c
        }
    }

    fn wrap_to_next_line(&mut self) {
        {
            let s = self.screen_mut();
            if let Some(row) = s.lines.get_mut(usize::from(s.cursor.row)) {
                row.wrapped = true;
            }
            let s = self.screen_mut();
            s.cursor.col = 0;
            s.cursor.wrap = false;
        }
        self.linefeed();
    }

    /// Clear a cell and repair the other half of any wide character it belonged to.
    fn erase_cell(&mut self, row: usize, col: usize, bg: CellColor) {
        let cols = usize::from(self.cols);
        if col >= cols {
            return;
        }
        let s = self.screen_mut();
        let Some(r) = s.lines.get_mut(row) else { return };
        if col >= r.cells.len() {
            return;
        }
        match r.cells[col].width {
            0 => {
                if col > 0 && r.cells[col - 1].is_wide_head() {
                    r.cells[col - 1] = Cell::blank(bg);
                }
                r.cells[col] = Cell::blank(bg);
            }
            2 => {
                if col + 1 < cols {
                    r.cells[col + 1] = Cell::blank(bg);
                }
                r.cells[col] = Cell::blank(bg);
            }
            _ => {
                r.cells[col] = Cell::blank(bg);
            }
        }
    }

    pub(crate) fn put_char(&mut self, raw: char) {
        let c = self.map_charset(raw);
        if c.is_control() {
            return;
        }
        let w = unicode_width::UnicodeWidthChar::width(c).unwrap_or(1);
        let zero_width = w == 0 || c == '\u{200d}' || ('\u{fe00}'..='\u{fe0f}').contains(&c);
        if zero_width {
            self.attach_combining(c);
            return;
        }
        let width: usize = if w >= 2 { 2 } else { 1 };
        let cols = usize::from(self.cols);

        // Deferred wrap from the previous character.
        if self.screen().cursor.wrap && self.autowrap {
            self.wrap_to_next_line();
        } else {
            self.screen_mut().cursor.wrap = false;
        }

        // A wide glyph cannot start in the last column: wrap it (or pull it left when no autowrap).
        if width == 2 && usize::from(self.screen().cursor.col) + 1 >= cols {
            if self.autowrap {
                self.wrap_to_next_line();
            } else {
                let s = self.screen_mut();
                s.cursor.col = (cols as u16).saturating_sub(2);
            }
        }

        let row = usize::from(self.screen().cursor.row);
        let col = usize::from(self.screen().cursor.col);

        if self.insert {
            let bg = self.pen.bg;
            let s = self.screen_mut();
            if let Some(r) = s.lines.get_mut(row) {
                if r.cells.len() >= width {
                    let end = r.cells.len() - width;
                    // Clear the last columns before shifting to avoid a wide half left behind.
                    r.cells.truncate(r.cells.len());
                    for k in (col..end).rev() {
                        let cell = r.cells[k];
                        r.cells[k + width] = cell;
                        if r.cells[k + width].is_wide_tail() {
                            // Tail moved with its head one column later; fix flags below by
                            // erasing the now empty source columns.
                        }
                    }
                    for k in col..(col + width).min(cols) {
                        r.cells[k] = Cell::blank(bg);
                    }
                }
            }
        }

        // Clear any wide pair we partially overwrite.
        for k in col..(col + width).min(cols) {
            self.erase_cell(row, k, self.pen.bg);
        }

        let (pen_fg, pen_bg, pen_flags, autowrap) = (self.pen.fg, self.pen.bg, self.pen.flags, self.autowrap);
        let s = self.screen_mut();
        let Some(r) = s.lines.get_mut(row) else { return };
        if col >= r.cells.len() {
            return;
        }
        let mut cell = Cell {
            text: InlineText::from_char(c),
            fg: pen_fg,
            bg: pen_bg,
            flags: pen_flags & !WIDE_TAIL,
            width: width as u8,
        };
        if width == 2 {
            if col + 1 < r.cells.len() {
                cell.width = 2;
                r.cells[col] = cell;
                let mut tail = Cell::blank(pen_bg);
                tail.fg = pen_fg;
                tail.flags = WIDE_TAIL;
                tail.width = 0;
                r.cells[col + 1] = tail;
            } else {
                cell.width = 1;
                r.cells[col] = cell;
            }
        } else {
            r.cells[col] = cell;
        }
        self.last_char = Some(r.cells[col]);

        let s = self.screen_mut();
        let next = col + width;
        if next >= cols {
            s.cursor.col = (cols as u16).saturating_sub(1);
            s.cursor.wrap = autowrap && (width == 1 || col + 1 >= cols);
        } else {
            s.cursor.col = next as u16;
            s.cursor.wrap = false;
        }
    }

    fn attach_combining(&mut self, c: char) {
        let cols = usize::from(self.cols);
        let s = self.screen_mut();
        let row = usize::from(s.cursor.row);
        let col = usize::from(s.cursor.col);
        let target = if s.cursor.wrap { col } else { col.saturating_sub(1) };
        let Some(r) = s.lines.get_mut(row) else { return };
        if r.cells.is_empty() {
            return;
        }
        let mut idx = target.min(cols - 1);
        if r.cells[idx].is_wide_tail() && idx > 0 {
            idx -= 1;
        }
        // If nothing was written in this row yet and the cursor sits at column 0, ignore the mark.
        if col == 0 && !s.cursor.wrap && r.cells[0].text.is_empty() {
            return;
        }
        r.cells[idx].push_combining(c);
    }

    // ---- Control characters and cursor motion ------------------------------------------------

    pub(crate) fn linefeed(&mut self) {
        let (row, bottom) = {
            let s = self.screen();
            (s.cursor.row, s.scroll_bottom)
        };
        self.screen_mut().cursor.wrap = false;
        if row == bottom {
            self.scroll_up(1);
        } else if usize::from(row) + 1 < usize::from(self.rows) {
            self.screen_mut().cursor.row = row + 1;
        }
    }

    pub(crate) fn reverse_index(&mut self) {
        let (row, top) = {
            let s = self.screen();
            (s.cursor.row, s.scroll_top)
        };
        self.screen_mut().cursor.wrap = false;
        if row == top {
            self.scroll_down(1);
        } else if row > 0 {
            self.screen_mut().cursor.row = row - 1;
        }
    }

    pub(crate) fn execute(&mut self, b: u8) {
        match b {
            0x07 => self.bell = self.bell.wrapping_add(1),
            0x08 => {
                let s = self.screen_mut();
                if s.cursor.wrap {
                    s.cursor.wrap = false;
                } else if s.cursor.col > 0 {
                    s.cursor.col -= 1;
                }
            }
            0x09 => {
                let cols = usize::from(self.cols);
                let s = self.screen_mut();
                let mut c = usize::from(s.cursor.col) + 1;
                let wrap = s.cursor.wrap;
                if wrap {
                    c = usize::from(s.cursor.col) + 1;
                }
                while c < cols && !self.tabs.get(c).copied().unwrap_or(false) {
                    c += 1;
                }
                let s = self.screen_mut();
                s.cursor.col = (c.min(cols.saturating_sub(1))) as u16;
                s.cursor.wrap = false;
            }
            0x0a | 0x0b | 0x0c => {
                self.linefeed();
                if self.newline_mode {
                    let s = self.screen_mut();
                    s.cursor.col = 0;
                }
            }
            0x0d => {
                let s = self.screen_mut();
                s.cursor.col = 0;
                s.cursor.wrap = false;
            }
            0x0e => self.active_charset = 1,
            0x0f => self.active_charset = 0,
            _ => {}
        }
    }

    // ---- Scrolling --------------------------------------------------------------------------

    pub(crate) fn scroll_up(&mut self, n: u16) {
        let n = usize::from(n.max(1));
        let (top, bottom) = {
            let s = self.screen();
            (usize::from(s.scroll_top), usize::from(s.scroll_bottom))
        };
        if bottom >= self.screen().lines.len() || top > bottom {
            return;
        }
        let n = n.min(bottom - top + 1);
        let mut removed = Vec::with_capacity(n);
        for _ in 0..n {
            removed.push(self.screen_mut().lines.remove(top));
        }
        let mut blanks: Vec<Row> = (0..n).map(|_| self.blank_row()).collect();
        {
            let rows = usize::from(self.rows);
            let s = self.screen_mut();
            let insert_at = bottom + 1 - n.min(s.lines.len());
            for (k, row) in blanks.drain(..).enumerate() {
                s.lines.insert((insert_at + k).min(s.lines.len()), row);
            }
            while s.lines.len() > rows {
                s.lines.pop();
            }
        }
        if !self.alt_active && top == 0 {
            for row in removed {
                self.push_scrollback(row);
            }
        } else if top > 0 {
            // A partial-region scroll invalidates absolute selection coordinates.
            self.selection = None;
        }
    }

    pub(crate) fn scroll_down(&mut self, n: u16) {
        let n = usize::from(n.max(1));
        let (top, bottom) = {
            let s = self.screen();
            (usize::from(s.scroll_top), usize::from(s.scroll_bottom))
        };
        if bottom >= self.screen().lines.len() || top > bottom {
            return;
        }
        let n = n.min(bottom - top + 1);
        {
            let s = self.screen_mut();
            for _ in 0..n {
                s.lines.remove(bottom);
            }
        }
        let blanks: Vec<Row> = (0..n).map(|_| self.blank_row()).collect();
        {
            let s = self.screen_mut();
            for (k, row) in blanks.into_iter().enumerate() {
                s.lines.insert(top + k, row);
            }
        }
        if top > 0 || self.alt_active {
            self.selection = None;
        }
    }

    pub(crate) fn push_scrollback(&mut self, row: Row) {
        self.scrollback.push_back(row);
        // Someone reading older lines keeps seeing them while new output arrives.
        if self.scroll_offset > 0 {
            self.scroll_offset += 1;
        }
        while self.scrollback.len() > MAX_SCROLLBACK {
            self.scrollback.pop_front();
            self.shift_selection_up(1);
        }
        self.scroll_offset = self.scroll_offset.min(self.scrollback.len());
    }

    fn shift_selection_up(&mut self, lines: usize) {
        if let Some(sel) = &mut self.selection {
            if sel.start_line < lines {
                self.selection = None;
            } else {
                sel.start_line -= lines;
                sel.end_line -= lines;
            }
        }
        match &mut self.sel_anchor {
            Some(a) if a.0 < lines => self.sel_anchor = None,
            Some(a) => a.0 -= lines,
            None => {}
        }
    }

    /// Scroll the viewport by `delta` lines: positive reveals older lines.
    pub fn scroll_lines(&mut self, delta: isize) {
        if self.alt_active {
            self.scroll_offset = 0;
            return;
        }
        let max = self.scrollback.len();
        let cur = self.scroll_offset as isize;
        let next = (cur + delta).clamp(0, max as isize) as usize;
        self.scroll_offset = next;
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
    }

    pub fn scroll_to_top(&mut self) {
        if !self.alt_active {
            self.scroll_offset = self.scrollback.len();
        }
    }

    // ---- Erasing ----------------------------------------------------------------------------

    pub(crate) fn erase_display(&mut self, mode: u16) {
        let (row, col) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.cursor.col))
        };
        let bg = self.pen.bg;
        let rows = usize::from(self.rows);
        let cols = usize::from(self.cols);
        match mode {
            0 => {
                for c in col..cols {
                    self.erase_cell(row, c, bg);
                }
                for r in (row + 1)..rows {
                    self.clear_row(r, bg);
                }
            }
            1 => {
                for r in 0..row {
                    self.clear_row(r, bg);
                }
                for c in 0..=col.min(cols - 1) {
                    self.erase_cell(row, c, bg);
                }
            }
            2 => {
                for r in 0..rows {
                    self.clear_row(r, bg);
                }
            }
            3 => {
                self.scrollback.clear();
                self.scroll_offset = 0;
                self.selection = None;
            }
            _ => {}
        }
    }

    pub(crate) fn erase_line(&mut self, mode: u16) {
        let (row, col) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.cursor.col))
        };
        let bg = self.pen.bg;
        let cols = usize::from(self.cols);
        match mode {
            0 => {
                for c in col..cols {
                    self.erase_cell(row, c, bg);
                }
            }
            1 => {
                for c in 0..=col.min(cols - 1) {
                    self.erase_cell(row, c, bg);
                }
            }
            2 => self.clear_row(row, bg),
            _ => {}
        }
    }

    fn clear_row(&mut self, row: usize, bg: CellColor) {
        let s = self.screen_mut();
        if let Some(r) = s.lines.get_mut(row) {
            r.clear(bg);
        }
    }

    pub(crate) fn insert_lines(&mut self, n: u16) {
        let (row, top, bottom) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.scroll_top), usize::from(s.scroll_bottom))
        };
        if row < top || row > bottom {
            return;
        }
        let n = usize::from(n.max(1)).min(bottom - row + 1);
        let blanks: Vec<Row> = (0..n).map(|_| self.blank_row()).collect();
        let s = self.screen_mut();
        for _ in 0..n {
            s.lines.remove(bottom);
        }
        for (k, r) in blanks.into_iter().enumerate() {
            s.lines.insert(row + k, r);
        }
    }

    pub(crate) fn delete_lines(&mut self, n: u16) {
        let (row, top, bottom) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.scroll_top), usize::from(s.scroll_bottom))
        };
        if row < top || row > bottom {
            return;
        }
        let n = usize::from(n.max(1)).min(bottom - row + 1);
        let blanks: Vec<Row> = (0..n).map(|_| self.blank_row()).collect();
        let s = self.screen_mut();
        for _ in 0..n {
            s.lines.remove(row);
        }
        for (k, r) in blanks.into_iter().enumerate() {
            s.lines.insert(bottom - n + 1 + k, r);
        }
    }

    pub(crate) fn insert_chars(&mut self, n: u16) {
        let (row, col) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.cursor.col))
        };
        let n = usize::from(n.max(1));
        let cols = usize::from(self.cols);
        let bg = self.pen.bg;
        let s = self.screen_mut();
        if let Some(r) = s.lines.get_mut(row) {
            if col < cols {
                for k in (col..cols).rev() {
                    if k + n < cols {
                        r.cells[k + n] = r.cells[k];
                    }
                }
                for k in col..(col + n).min(cols) {
                    r.cells[k] = Cell::blank(bg);
                }
                // Repair orphaned wide halves.
                for k in 0..cols {
                    if r.cells[k].is_wide_head() && (k + 1 >= cols || !r.cells[k + 1].is_wide_tail()) {
                        r.cells[k].width = 1;
                    }
                    if r.cells[k].is_wide_tail() && (k == 0 || !r.cells[k - 1].is_wide_head()) {
                        r.cells[k] = Cell::blank(bg);
                    }
                }
            }
        }
    }

    pub(crate) fn delete_chars(&mut self, n: u16) {
        let (row, col) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.cursor.col))
        };
        let n = usize::from(n.max(1));
        let cols = usize::from(self.cols);
        let bg = self.pen.bg;
        let s = self.screen_mut();
        if let Some(r) = s.lines.get_mut(row) {
            if col < cols {
                for k in col..cols {
                    r.cells[k] = if k + n < cols { r.cells[k + n] } else { Cell::blank(bg) };
                }
                for k in 0..cols {
                    if r.cells[k].is_wide_head() && (k + 1 >= cols || !r.cells[k + 1].is_wide_tail()) {
                        r.cells[k].width = 1;
                    }
                    if r.cells[k].is_wide_tail() && (k == 0 || !r.cells[k - 1].is_wide_head()) {
                        r.cells[k] = Cell::blank(bg);
                    }
                }
            }
        }
    }

    pub(crate) fn erase_chars(&mut self, n: u16) {
        let (row, col) = {
            let s = self.screen();
            (usize::from(s.cursor.row), usize::from(s.cursor.col))
        };
        let n = usize::from(n.max(1));
        let cols = usize::from(self.cols);
        let bg = self.pen.bg;
        for k in col..(col + n).min(cols) {
            self.erase_cell(row, k, bg);
        }
    }

    // ---- Cursor movement ---------------------------------------------------------------------

    pub(crate) fn cursor_up(&mut self, n: u16) {
        let s = self.screen_mut();
        s.cursor.row = s.cursor.row.saturating_sub(n.max(1));
        s.cursor.wrap = false;
    }

    pub(crate) fn cursor_down(&mut self, n: u16) {
        let max = self.rows.saturating_sub(1);
        let s = self.screen_mut();
        s.cursor.row = s.cursor.row.saturating_add(n.max(1)).min(max);
        s.cursor.wrap = false;
    }

    pub(crate) fn cursor_right(&mut self, n: u16) {
        let max = self.cols.saturating_sub(1);
        let s = self.screen_mut();
        s.cursor.col = s.cursor.col.saturating_add(n.max(1)).min(max);
        s.cursor.wrap = false;
    }

    pub(crate) fn cursor_left(&mut self, n: u16) {
        let s = self.screen_mut();
        s.cursor.col = s.cursor.col.saturating_sub(n.max(1));
        s.cursor.wrap = false;
    }

    pub(crate) fn cursor_position(&mut self, row: u16, col: u16) {
        // Inputs are 1-based.
        let (cols, rows, origin) = (self.cols, self.rows, self.origin_mode);
        let s = self.screen_mut();
        let top = if origin { s.scroll_top } else { 0 };
        let bottom = if origin { s.scroll_bottom } else { rows - 1 };
        let r = top.saturating_add(row.max(1).saturating_sub(1)).min(bottom);
        let c = col.max(1).saturating_sub(1).min(cols - 1);
        s.cursor.row = r;
        s.cursor.col = c;
        s.cursor.wrap = false;
    }

    pub(crate) fn cursor_column(&mut self, col: u16) {
        let cols = self.cols;
        let s = self.screen_mut();
        s.cursor.col = col.max(1).saturating_sub(1).min(cols - 1);
        s.cursor.wrap = false;
    }

    pub(crate) fn save_cursor(&mut self) {
        let s = self.screen_mut();
        s.saved = s.cursor;
    }

    pub(crate) fn restore_cursor(&mut self) {
        let (cols, rows) = (self.cols, self.rows);
        let s = self.screen_mut();
        let mut c = s.saved;
        c.col = c.col.min(cols - 1);
        c.row = c.row.min(rows - 1);
        c.wrap = false;
        s.cursor = c;
        s.saved = c;
    }

    pub(crate) fn set_scroll_region(&mut self, top: u16, bottom: u16) {
        let (rows, origin) = (self.rows, self.origin_mode);
        let top = top.max(1).min(rows);
        let bottom = bottom.max(1).min(rows);
        if top < bottom {
            let s = self.screen_mut();
            s.scroll_top = top - 1;
            s.scroll_bottom = bottom - 1;
            s.cursor.col = 0;
            s.cursor.row = if origin { s.scroll_top } else { 0 };
            s.cursor.wrap = false;
        }
    }

    pub(crate) fn reset_scroll_region(&mut self) {
        let (rows, origin) = (self.rows, self.origin_mode);
        let s = self.screen_mut();
        s.scroll_top = 0;
        s.scroll_bottom = rows - 1;
        s.cursor.col = 0;
        s.cursor.row = if origin { s.scroll_top } else { 0 };
        s.cursor.wrap = false;
    }

    pub(crate) fn tab(&mut self) {
        let cols = usize::from(self.cols);
        let mut c = usize::from(self.screen().cursor.col) + 1;
        while c < cols && !self.tabs.get(c).copied().unwrap_or(false) {
            c += 1;
        }
        let s = self.screen_mut();
        s.cursor.col = c.min(cols - 1) as u16;
        s.cursor.wrap = false;
    }

    pub(crate) fn back_tab(&mut self) {
        let mut c = usize::from(self.screen().cursor.col);
        while c > 0 {
            c -= 1;
            if self.tabs.get(c).copied().unwrap_or(false) {
                break;
            }
        }
        let s = self.screen_mut();
        s.cursor.col = c as u16;
        s.cursor.wrap = false;
    }

    pub(crate) fn set_tab_stop(&mut self) {
        let col = usize::from(self.screen().cursor.col);
        if let Some(t) = self.tabs.get_mut(col) {
            *t = true;
        }
    }

    pub(crate) fn clear_tab_stop(&mut self, mode: u16) {
        if mode == 3 {
            for t in &mut self.tabs {
                *t = false;
            }
        } else {
            let col = usize::from(self.screen().cursor.col);
            if let Some(t) = self.tabs.get_mut(col) {
                *t = false;
            }
        }
    }

    // ---- Modes -------------------------------------------------------------------------------

    pub(crate) fn set_mode(&mut self, private: bool, enable: bool, mode: u16) {
        if private {
            match mode {
                1 => self.app_cursor = enable,
                6 => {
                    self.origin_mode = enable;
                    let s = self.screen_mut();
                    s.cursor.col = 0;
                    s.cursor.row = if enable { s.scroll_top } else { 0 };
                    s.cursor.wrap = false;
                }
                7 => self.autowrap = enable,
                9 => self.mouse_mode = if enable { MouseMode::X10 } else if self.mouse_mode == MouseMode::X10 { MouseMode::Off } else { self.mouse_mode },
                25 => self.cursor_visible = enable,
                47 => self.switch_alt(enable, false),
                1000 => self.mouse_mode = if enable { MouseMode::Normal } else if self.mouse_mode == MouseMode::Normal { MouseMode::Off } else { self.mouse_mode },
                1002 => self.mouse_mode = if enable { MouseMode::Button } else if self.mouse_mode == MouseMode::Button { MouseMode::Off } else { self.mouse_mode },
                1003 => self.mouse_mode = if enable { MouseMode::Any } else if self.mouse_mode == MouseMode::Any { MouseMode::Off } else { self.mouse_mode },
                1004 => {}
                1005 => {}
                1006 => self.mouse_sgr = enable,
                1015 => self.mouse_urxvt = enable,
                1016 => {}
                1047 => {
                    if enable {
                        self.switch_alt(true, true);
                    } else {
                        self.switch_alt(false, true);
                    }
                }
                1048 => {
                    if enable { self.save_cursor() } else { self.restore_cursor() }
                }
                1049 => {
                    if enable {
                        self.save_cursor();
                        if !self.alt_active {
                            self.switch_alt(true, true);
                        }
                    } else {
                        if self.alt_active {
                            self.switch_alt(false, false);
                        }
                        self.restore_cursor();
                    }
                }
                2004 => self.bracketed_paste = enable,
                _ => {}
            }
        } else {
            match mode {
                4 => self.insert = enable,
                20 => self.newline_mode = enable,
                _ => {}
            }
        }
    }

    fn switch_alt(&mut self, to_alt: bool, clear: bool) {
        if to_alt == self.alt_active {
            return;
        }
        if to_alt {
            if clear {
                let bg = self.pen.bg;
                let mut rows: Vec<Row> = (0..usize::from(self.rows)).map(|_| self.blank_row()).collect();
                for r in &mut rows {
                    for c in &mut r.cells {
                        c.bg = bg;
                    }
                }
                self.alt.lines = rows;
            }
            let cursor = Cursor::default();
            self.alt.cursor = cursor;
            self.alt.saved = cursor;
            self.alt.scroll_top = 0;
            self.alt.scroll_bottom = self.rows - 1;
            self.alt_active = true;
            self.origin_mode = false;
        } else {
            self.alt_active = false;
            self.origin_mode = false;
        }
        self.scroll_offset = 0;
        self.selection = None;
        self.sel_anchor = None;
        self.selecting = false;
    }

    pub(crate) fn reset(&mut self) {
        let cols = self.cols;
        let rows = self.rows;
        *self = Self::new(cols, rows);
    }

    // ---- Selection ---------------------------------------------------------------------------

    fn clamp_abs(&self, line: usize, col: u16) -> (usize, u16) {
        let total = self.total_lines();
        let line = line.min(total.saturating_sub(1));
        let cols = usize::from(self.cols);
        let c = usize::from(col).min(cols - 1) as u16;
        (line, c)
    }

    pub fn selection_begin(&mut self, line: usize, col: u16) {
        let p = self.clamp_abs(line, col);
        self.selection = Some(Selection::normalized(p, p));
        self.sel_anchor = Some(p);
        self.selecting = true;
    }

    pub fn selection_update(&mut self, line: usize, col: u16) {
        let p = self.clamp_abs(line, col);
        let anchor = self.sel_anchor.unwrap_or(p);
        let anchor = self.clamp_abs(anchor.0, anchor.1);
        self.selection = Some(Selection::normalized(anchor, p));
        self.selecting = true;
    }

    pub fn selection_extend_from(&mut self, anchor: (usize, u16), line: usize, col: u16) {
        let p = self.clamp_abs(line, col);
        let anchor = self.clamp_abs(anchor.0, anchor.1);
        self.sel_anchor = Some(anchor);
        self.selection = Some(Selection::normalized(anchor, p));
    }

    pub fn selection_word(&mut self, line: usize, col: u16) {
        let (line, col) = self.clamp_abs(line, col);
        let Some(row) = self.line(line) else { return };
        let cells = &row.cells;
        let is_word = |c: &Cell| {
            let s = c.glyph();
            s.chars().next().is_some_and(|ch| ch != ' ' && !ch.is_control())
        };
        if col as usize >= cells.len() {
            return;
        }
        let target = if cells[col as usize].is_wide_tail() && col > 0 { col - 1 } else { col };
        let word = cells.get(target as usize).is_some_and(is_word);
        let mut a = target as usize;
        let mut b = target as usize;
        if word {
            while a > 0 && is_word(&cells[a - 1]) {
                a -= 1;
            }
            while b + 1 < cells.len() && is_word(&cells[b + 1]) {
                b += 1;
            }
        }
        self.selection = Some(Selection { start_line: line, start_col: a as u16, end_line: line, end_col: b as u16 });
        self.sel_anchor = None;
        self.selecting = false;
    }

    pub fn selection_line(&mut self, line: usize) {
        let line = line.min(self.total_lines().saturating_sub(1));
        self.selection = Some(Selection { start_line: line, start_col: 0, end_line: line, end_col: self.cols - 1 });
        self.sel_anchor = None;
        self.selecting = false;
    }

    pub fn selection_clear(&mut self) {
        self.selection = None;
        self.sel_anchor = None;
        self.selecting = false;
    }

    pub fn selection_anchor(&self) -> Option<(usize, u16)> {
        self.selection.map(|s| (s.start_line, s.start_col))
    }

    /// Inclusive selected column range on absolute row `abs`, for highlight rendering.
    pub fn selection_range_on(&self, abs: usize) -> Option<(u16, u16)> {
        let sel = self.selection?;
        if abs < sel.start_line || abs > sel.end_line {
            return None;
        }
        let a = if abs == sel.start_line { sel.start_col } else { 0 };
        let b = if abs == sel.end_line { sel.end_col } else { self.cols - 1 };
        (a <= b).then_some((a, b))
    }

    fn text_for(&self, sel: Selection) -> String {
        let mut out = String::new();
        for line in sel.start_line..=sel.end_line {
            let Some(row) = self.line(line) else { continue };
            let a = if line == sel.start_line { usize::from(sel.start_col) } else { 0 };
            let b = if line == sel.end_line { usize::from(sel.end_col) } else { usize::from(self.cols).saturating_sub(1) };
            let mut line_text = String::new();
            let mut c = a;
            while c <= b && c < row.cells.len() {
                let cell = &row.cells[c];
                if cell.is_wide_tail() {
                    c += 1;
                    continue;
                }
                line_text.push_str(cell.glyph());
                c += usize::from(cell.width.max(1));
            }
            let trimmed = line_text.trim_end_matches(' ');
            out.push_str(trimmed);
            if line < sel.end_line {
                if !row.wrapped {
                    out.push('\n');
                }
            }
        }
        out
    }

    // ---- Resize ------------------------------------------------------------------------------

    pub fn resize(&mut self, cols: u16, rows: u16) {
        let cols = cols.clamp(2, 500);
        let rows = rows.clamp(1, 300);
        if cols == self.cols && rows == self.rows {
            return;
        }
        let old_rows = usize::from(self.rows);
        let new_rows = usize::from(rows);
        for row in &mut self.main.lines {
            row.resize(usize::from(cols));
        }
        for row in &mut self.alt.lines {
            row.resize(usize::from(cols));
        }
        if new_rows < old_rows {
            let drop = old_rows - new_rows;
            let removed: Vec<Row> = self.main.lines.drain(0..drop.min(self.main.lines.len())).collect();
            for row in removed {
                self.push_scrollback(row);
            }
            if self.alt.lines.len() >= drop {
                self.alt.lines.drain(0..drop);
            } else {
                self.alt.lines.clear();
            }
            self.main.cursor.row = self.main.cursor.row.saturating_sub(drop as u16);
            self.alt.cursor.row = self.alt.cursor.row.saturating_sub(drop as u16);
        } else if new_rows > old_rows {
            let add = new_rows - old_rows;
            for _ in 0..add {
                let r = self.blank_row();
                self.main.lines.push(r);
            }
            for _ in 0..add {
                let r = self.blank_row();
                self.alt.lines.push(r);
            }
        }
        self.cols = cols;
        self.rows = rows;
        for s in [&mut self.main, &mut self.alt] {
            s.scroll_top = 0;
            s.scroll_bottom = rows - 1;
            s.cursor.col = s.cursor.col.min(cols - 1);
            s.cursor.row = s.cursor.row.min(rows - 1);
            s.cursor.wrap = false;
            s.saved.col = s.saved.col.min(cols - 1);
            s.saved.row = s.saved.row.min(rows - 1);
        }
        self.origin_mode = false;
        self.tabs = tab_stops(cols);
        self.scroll_offset = self.scroll_offset.min(self.scrollback.len());
        self.selection = None;
        self.sel_anchor = None;
        self.selecting = false;
        // Lines may no longer be the new height (should be), enforce lengths defensively.
        while self.main.lines.len() < new_rows {
            let r = self.blank_row();
            self.main.lines.push(r);
        }
        while self.alt.lines.len() < new_rows {
            let r = self.blank_row();
            self.alt.lines.push(r);
        }
        self.main.lines.truncate(new_rows);
        self.alt.lines.truncate(new_rows);
    }

    pub(crate) fn reply(&mut self, bytes: &[u8]) {
        self.replies.extend_from_slice(bytes);
    }
}

impl Screen {
    fn new(rows: u16, cols: u16, next_id: &mut u64) -> Self {
        let mut lines = Vec::with_capacity(usize::from(rows));
        for _ in 0..usize::from(rows) {
            let id = *next_id;
            *next_id += 1;
            lines.push(Row::new(id, usize::from(cols)));
        }
        Self {
            lines,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            cursor: Cursor::default(),
            saved: Cursor::default(),
        }
    }
}

fn tab_stops(cols: u16) -> Vec<bool> {
    (0..usize::from(cols)).map(|i| i > 0 && i % 8 == 0).collect()
}

/// DEC Special Graphics (charset `0`) mapping for the characters it replaces.
fn dec_special(c: char) -> char {
    match c {
        '`' => '◆',
        'a' => '▒',
        'b' => '␉',
        'c' => '␌',
        'd' => '␍',
        'e' => '␊',
        'f' => '°',
        'g' => '±',
        'h' => '␤',
        'i' => '␋',
        'j' => '┘',
        'k' => '┐',
        'l' => '┌',
        'm' => '└',
        'n' => '┼',
        'o' => '⎺',
        'p' => '⎻',
        'q' => '─',
        'r' => '⎼',
        's' => '⎽',
        't' => '├',
        'u' => '┤',
        'v' => '┴',
        'w' => '┬',
        'x' => '│',
        'y' => '≤',
        'z' => '≥',
        '{' => 'π',
        '|' => '≠',
        '}' => '£',
        '~' => '·',
        _ => c,
    }
}
