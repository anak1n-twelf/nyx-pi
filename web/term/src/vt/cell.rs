//! Cells, inline grapheme storage and colour attributes.

/// Maximum bytes stored for one grapheme cluster. Zero heap allocation per cell and a hard bound
/// on memory for scrollback.
pub const INLINE_TEXT: usize = 24;

/// A small UTF-8 string stored inline (up to `INLINE_TEXT` bytes).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct InlineText {
    buf: [u8; INLINE_TEXT],
    len: u8,
}

impl Default for InlineText {
    fn default() -> Self {
        Self { buf: [0; INLINE_TEXT], len: 0 }
    }
}

impl std::fmt::Debug for InlineText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

impl InlineText {
    pub fn from_char(c: char) -> Self {
        let mut t = Self::default();
        t.push_char(c);
        t
    }

    pub fn from_str(s: &str) -> Self {
        let mut t = Self::default();
        for c in s.chars() {
            if !t.push_char(c) {
                break;
            }
        }
        t
    }

    /// Appends `c` when it fits; returns false when the inline buffer is full.
    pub fn push_char(&mut self, c: char) -> bool {
        let mut tmp = [0u8; 4];
        let bytes = c.encode_utf8(&mut tmp).as_bytes();
        let len = usize::from(self.len);
        if len + bytes.len() > INLINE_TEXT {
            return false;
        }
        self.buf[len..len + bytes.len()].copy_from_slice(bytes);
        self.len = (len + bytes.len()) as u8;
        true
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..usize::from(self.len)]).unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn char_count(&self) -> usize {
        self.as_str().chars().count()
    }
}

/// A terminal colour: the theme default, an ANSI-256 index, or 24-bit RGB.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CellColor {
    Default,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

pub const BOLD: u16 = 1 << 0;
pub const DIM: u16 = 1 << 1;
pub const ITALIC: u16 = 1 << 2;
pub const INVERSE: u16 = 1 << 3;
pub const STRIKE: u16 = 1 << 4;
pub const HIDDEN: u16 = 1 << 5;
pub const WIDE_TAIL: u16 = 1 << 6;
/// Underline style bits (bits 8..10): 0 none, 1 single, 2 double, 3 curly, 4 dotted, 5 dashed.
const UNDERLINE_SHIFT: u16 = 8;
const UNDERLINE_MASK: u16 = 0b111 << UNDERLINE_SHIFT;

pub fn underline_of(flags: u16) -> u8 {
    ((flags & UNDERLINE_MASK) >> UNDERLINE_SHIFT) as u8
}

pub fn set_underline(flags: &mut u16, kind: u8) {
    *flags = (*flags & !UNDERLINE_MASK) | ((kind.min(5) as u16) << UNDERLINE_SHIFT);
}

/// One grid cell.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Cell {
    pub text: InlineText,
    pub fg: CellColor,
    pub bg: CellColor,
    pub flags: u16,
    /// 1 for a normal cell, 2 for the first column of a wide character, 0 for its trailing column.
    pub width: u8,
}

impl Default for Cell {
    fn default() -> Self {
        Self::blank(CellColor::Default)
    }
}

impl Cell {
    pub fn blank(bg: CellColor) -> Self {
        Self { text: InlineText::default(), fg: CellColor::Default, bg, flags: 0, width: 1 }
    }

    pub fn is_wide_head(&self) -> bool {
        self.width == 2
    }

    pub fn is_wide_tail(&self) -> bool {
        self.width == 0 || (self.flags & WIDE_TAIL) != 0
    }

    /// The glyph to draw for this cell: a blank cell reads as a space.
    pub fn glyph(&self) -> &str {
        if self.text.is_empty() { " " } else { self.text.as_str() }
    }

    pub fn push_combining(&mut self, c: char) -> bool {
        if self.text.is_empty() {
            self.text = InlineText::from_char(' ');
        }
        self.text.push_char(c)
    }

    pub fn clear_wide_flags(&mut self) {
        self.flags &= !WIDE_TAIL;
        self.width = 1;
    }
}

/// Cursor shapes set by DECSCUSR (`CSI Ps SP q`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CursorShape {
    #[default]
    Block,
    Underline,
    Bar,
}

/// Mouse tracking protocol.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MouseMode {
    #[default]
    Off,
    /// X10 (?9): press only.
    X10,
    /// Normal (?1000): press and release.
    Normal,
    /// Button-event (?1002): press, release and drag with a button held.
    Button,
    /// Any-event (?1003): all motion.
    Any,
}

/// One row of cells.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: u64,
    pub cells: Vec<Cell>,
    /// True when the terminal soft-wrapped this row into the next one.
    pub wrapped: bool,
}

impl Row {
    pub fn new(id: u64, cols: usize) -> Self {
        Self { id, cells: vec![Cell::default(); cols], wrapped: false }
    }

    pub fn resize(&mut self, cols: usize) {
        self.cells.resize(cols, Cell::default());
        // A wide head whose tail was cut off becomes a plain cell; a dangling tail becomes blank.
        if self.cells.last().is_some_and(|c| c.is_wide_head()) {
            if let Some(last) = self.cells.last_mut() {
                last.width = 1;
            }
        }
    }

    pub fn clear(&mut self, bg: CellColor) {
        for c in &mut self.cells {
            *c = Cell::blank(bg);
        }
        self.wrapped = false;
    }
}
