//! Grid rows for the terminal screen: cell colours, text spans, vector box drawing, background
//! and selection fills, wide/combining pins, and a per-row cache.
//!
//! The row-building approach follows OpenCode's terminal-surface (`grid/rows.rs`), Copyright (c)
//! 2026 Anomaly, MIT licence, adapted to nyx-term's own VT cells and theme.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Family, GridRow, LineCap, Shape, Span, TextStyle};

use crate::draw::{draw_cell_art, draw_special_underline};
use crate::theme::TermTheme;
use crate::vt::{underline_of, Cell, CellColor, Row, Vt, BOLD, DIM, HIDDEN, INVERSE, ITALIC, STRIKE};

/// Cell metrics and the text style derived from the terminal font at a display scale.
#[derive(Clone)]
pub(crate) struct Metrics {
    /// Cell width in view points (a whole number of device pixels).
    pub(crate) cell_w: f32,
    /// Cell height in view points (OpenMono's ascent + descent, rounded per device pixel).
    pub(crate) cell_h: f32,
    /// Device pixels per view point.
    pub(crate) scale: f32,
    /// The base row style: family, size, line height and tracking set so glyphs sit one cell apart.
    pub(crate) style: TextStyle,
    /// Cache key mixing the style, cell size and font epoch.
    pub(crate) key: u64,
}

fn mix(h: &mut u64, v: u64) {
    *h ^= v.wrapping_mul(0x9e3779b97f4a7c15);
    *h = h.rotate_left(27).wrapping_mul(0x3c79ac492ba7b653).wrapping_add(0x1c69b3f74ac4ae35);
}

/// Measures the cell for `family` at `size` points and `scale` device pixels per point.
pub(crate) fn metrics(family: &'static str, size: f32, scale: f32) -> Metrics {
    let scale = if scale > 0.0 && scale.is_finite() { scale } else { 1.0 };
    let mut st = TextStyle::new(size, 400.0).lh((size * 1.3).round().max(1.0));
    st.family = Family::Named(family);
    // Keep ligatures / contextual alternates from changing cell advances on the grid.
    st.features = "'calt' 0, 'liga' 0";
    let plain = st.tracking(0.0);
    let advance = rune::text::advance("MMMMMMMMMM", plain) / 10.0;
    let advance = if advance > 1.0 && advance.is_finite() { advance } else { (size * 0.6).max(6.0) };
    let cell_w = (advance * scale).round().max(1.0) / scale;
    // OpenMono's font box: hhea 965 up, 220 down at 1000 UPM, each side rounded to a device pixel.
    let px = size * scale;
    let cell_h = ((px * 0.965).round() + (px * 0.22).round()).max(1.0) / scale;
    let style = st.tracking(cell_w - advance).lh(cell_h);
    let mut h = 0xcbf29ce484222325u64;
    let mut bytes = [0u8; 24];
    bytes[0..4].copy_from_slice(&size.to_bits().to_le_bytes());
    bytes[4..8].copy_from_slice(&scale.to_bits().to_le_bytes());
    bytes[8..12].copy_from_slice(&cell_w.to_bits().to_le_bytes());
    bytes[12..16].copy_from_slice(&cell_h.to_bits().to_le_bytes());
    bytes[16..20].copy_from_slice(&(rune::text::font_epoch() as u32).to_le_bytes());
    bytes[20..24].copy_from_slice(&(family.as_ptr() as usize as u32).to_le_bytes());
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    Metrics { cell_w, cell_h, scale, style, key: h }
}

type RowKey = (u64, u64, u64, u64);

thread_local! {
    /// The shaped grid rows of the last frame; a row still on screen unchanged is handed back to
    /// the grid as the same `Rc`, so Rune keeps its layout.
    static ROW_CACHE: RefCell<HashMap<RowKey, Rc<GridRow>>> = RefCell::new(HashMap::new());
}

fn row_hash(row: &Row, sel: Option<(u16, u16)>) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    mix(&mut h, u64::from(row.wrapped));
    mix(&mut h, sel.map_or(u64::MAX, |(a, b)| (u64::from(a) << 32) | u64::from(b)));
    for c in &row.cells {
        for b in c.text.as_str().bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
        let mut fg = 0u8;
        match c.fg {
            CellColor::Default => {}
            CellColor::Indexed(i) => {
                fg = 1;
                mix(&mut h, u64::from(i));
            }
            CellColor::Rgb(r, g, b) => {
                fg = 2;
                mix(&mut h, u64::from(r) << 16 | u64::from(g) << 8 | u64::from(b));
            }
        }
        let mut bg = 0u8;
        match c.bg {
            CellColor::Default => {}
            CellColor::Indexed(i) => {
                bg = 1;
                mix(&mut h, u64::from(i));
            }
            CellColor::Rgb(r, g, b) => {
                bg = 2;
                mix(&mut h, u64::from(r) << 16 | u64::from(g) << 8 | u64::from(b));
            }
        }
        mix(&mut h, u64::from(fg) << 40 | u64::from(bg) << 32 | u64::from(c.flags) << 8 | u64::from(c.width) | (u64::from(!c.text.is_empty()) << 63));
    }
    h
}

/// Builds the visible rows of `vt` (viewport at its current scroll offset).
pub(crate) fn build_rows(vt: &Vt, theme: &TermTheme, m: &Metrics) -> Vec<Rc<GridRow>> {
    let n = usize::from(vt.rows);
    let top = vt.top_line();
    let theme_hash = theme.hash64();
    let empty = Rc::new(GridRow::new(String::new(), Vec::new(), m.style));
    ROW_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let old = std::mem::take(&mut *cache);
        let mut kept: HashMap<RowKey, Rc<GridRow>> = HashMap::with_capacity(n);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let abs = top + i;
            let Some(row) = vt.line(abs) else {
                out.push(empty.clone());
                continue;
            };
            let sel = vt.selection_range_on(abs);
            let key = (row.id, row_hash(row, sel), theme_hash, m.key);
            let rc = old.get(&key).or_else(|| kept.get(&key)).cloned().unwrap_or_else(|| Rc::new(build_row(row, sel, theme, m)));
            kept.insert(key, rc.clone());
            out.push(rc);
        }
        *cache = kept;
        out
    })
}

/// Resolves a cell's text and background colours with the theme, applying inverse and dim.
fn cell_colors(cell: &Cell, theme: &TermTheme) -> (Color, Option<Color>) {
    let fg = match cell.fg {
        CellColor::Default => theme.foreground,
        CellColor::Indexed(i) => theme.indexed(i),
        CellColor::Rgb(r, g, b) => Color::srgb_u8(r, g, b),
    };
    let bg = match cell.bg {
        CellColor::Default => None,
        CellColor::Indexed(i) => Some(theme.indexed(i)),
        CellColor::Rgb(r, g, b) => Some(Color::srgb_u8(r, g, b)),
    };
    let (mut fg, bg) = if cell.flags & INVERSE != 0 {
        (bg.unwrap_or(theme.background.alpha(1.0)), Some(fg))
    } else {
        (fg, bg)
    };
    if cell.flags & DIM != 0 {
        fg = fg.alpha(fg.a * 0.55);
    }
    (fg, bg)
}

fn single_char(s: &str) -> Option<char> {
    let mut it = s.chars();
    let ch = it.next()?;
    it.next().is_none().then_some(ch)
}

/// A single character whose advance is safe to set in the row's monospaced line; everything else
/// (wide glyphs, emoji, combining clusters, other scripts) is pinned to its exact column.
fn is_grid_safe(s: &str) -> bool {
    let Some(ch) = single_char(s) else { return false };
    ch.is_ascii_graphic() || ch == ' ' || ('\u{00A0}'..='\u{024F}').contains(&ch)
}

fn build_row(row: &Row, sel: Option<(u16, u16)>, theme: &TermTheme, m: &Metrics) -> GridRow {
    let (cell_w, cell_h, scale) = (m.cell_w, m.cell_h, m.scale);
    let cols = row.cells.len();
    let mut shape = Shape::new();
    let mut text = String::with_capacity(cols);
    let mut spans: Vec<Span> = Vec::new();
    let mut pinned: Vec<(u16, u16, String, TextStyle, Color)> = Vec::new();
    let mut fills: Vec<(u16, u16, Color)> = Vec::new();
    let mut run: Option<(u16, Color)> = None;

    for (idx, cell) in row.cells.iter().enumerate() {
        let col = idx as u16;
        let (fg, bg) = cell_colors(cell, theme);
        // Background run tracking.
        match (&run, bg) {
            (Some((_, c)), Some(b)) if *c == b => {}
            _ => {
                if let Some((s, c)) = run.take() {
                    if col > s {
                        fills.push((s, col, c));
                    }
                }
                if let Some(b) = bg {
                    run = Some((col, b));
                }
            }
        }
        if cell.is_wide_tail() {
            text.push(' ');
            continue;
        }
        let bold = cell.flags & BOLD != 0;
        let italic = cell.flags & ITALIC != 0;
        let hidden = cell.flags & HIDDEN != 0;
        let width_cells = cell.width.max(1);
        let x0 = f32::from(col) * cell_w;
        let w_px = f32::from(width_cells) * cell_w;
        if cell.flags & STRIKE != 0 {
            let ym = (cell_h * 0.52).round();
            shape = shape.line([x0, ym], [x0 + w_px, ym], 1.0, LineCap::Butt, fg);
        }
        let ul = underline_of(cell.flags);
        if ul >= 2 {
            shape = draw_special_underline(shape, ul, x0, w_px, cell_h, fg);
        }
        let glyph = if hidden { " " } else { cell.glyph() };
        if let Some(ch) = single_char(glyph) {
            if draw_cell_art(&mut shape, ch, x0, cell_w, cell_h, scale, fg) {
                text.push(' ');
                continue;
            }
        }
        if width_cells != 1 || !is_grid_safe(glyph) {
            text.push(' ');
            if !hidden && !glyph.is_empty() && glyph != " " {
                let mut st = m.style;
                st.weight = if bold { 700.0 } else { 400.0 };
                st.italic = italic;
                pinned.push((col, width_cells as u16, glyph.to_owned(), st, fg));
                if ul == 1 {
                    let y = (cell_h - 2.0).max(1.0);
                    shape = shape.line([x0, y], [x0 + w_px, y], 1.0, LineCap::Butt, fg);
                }
            }
            continue;
        }
        let start = text.len();
        text.push_str(glyph);
        let end = text.len();
        let weight = bold.then_some(700.0);
        let underline = (ul == 1).then_some(fg);
        if let Some(last) = spans.last_mut() {
            if last.end as usize == start && last.color == Some(fg) && last.weight == weight && last.italic == italic && last.underline == underline {
                last.end = end as u32;
                continue;
            }
        }
        let mut sp = Span::new(start, end).color(fg);
        sp.weight = weight;
        sp.italic = italic;
        sp.underline = underline;
        spans.push(sp);
    }
    if let Some((s, c)) = run.take() {
        if cols > usize::from(s) {
            fills.push((s, cols as u16, c));
        }
    }
    // The selection paints over the cells' own backgrounds.
    if let Some((a, b)) = sel {
        fills.push((a, (b + 1).min(cols as u16), theme.selection));
    }

    let trimmed_len = text.trim_end_matches(' ').len();
    text.truncate(trimmed_len);
    spans.retain_mut(|sp| {
        if sp.start as usize >= trimmed_len {
            return false;
        }
        sp.end = sp.end.min(trimmed_len as u32);
        sp.end > sp.start
    });

    let mut out = GridRow::new(text, spans, m.style).wraps(row.wrapped);
    for (s, e, c) in fills {
        if e > s {
            out = out.fill(s, e, c);
        }
    }
    for (col, width, glyph, st, fg) in pinned {
        out = out.cell(col, width, glyph, st, fg);
    }
    out.shape(shape)
}
