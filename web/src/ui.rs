//! Shared visual building blocks: surfaces, the backdrop, rows, buttons and states.

use rune::{BackdropBlur, Color, El, ScrollSpec, col, el, row, text};

use crate::theme::*;

pub const CONTENT_MAX: f32 = 920.0;

pub fn icon(glyph: &str, size: f32, color: Color) -> El {
    text(glyph.to_string()).font(icon_font(size)).color(color)
}

/// Text in OpenMono at the given weight and colour.
pub fn txt(s: impl Into<String>, size: f32, weight: f32, color: Color) -> El {
    text(s.into()).font(font(size, weight)).color(color)
}

pub fn strong(s: impl Into<String>, size: f32, color: Color) -> El {
    txt(s, size, 700.0, color)
}

pub fn body(s: impl Into<String>, size: f32, color: Color) -> El {
    txt(s, size, 400.0, color)
}

/// A restrained translucent surface: hairline border, small radius, no glow.
pub fn glass(p: &Palette, radius: f32) -> El {
    col()
        .radius(radius)
        .fill(p.surface)
        .backdrop_blur(BackdropBlur::new(18.0).saturate(1.15))
        .border(1.0, p.border)
}

pub fn glass_strong(p: &Palette, radius: f32) -> El {
    glass(p, radius).fill(p.surface_strong)
}

/// A flat neutral backdrop with one very faint vertical wash.
pub fn backdrop(p: &Palette, w: f32, h: f32) -> El {
    el()
        .key("backdrop")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(p.bg)
        .a11y_hidden()
}

pub fn page_header(p: &Palette, title: &str, narrow: bool) -> El {
    // The mobile top bar already carries the page title.
    if narrow {
        return el().h(0.0);
    }
    col()
        .w_full()
        .gap(0.0)
        .child(text(title.to_string()).font(font(TEXT_LARGE, 700.0).tracking(-0.4)).color(p.text))
        .mb(20.0)
}

/// A quiet section title with an optional action on the right.
pub fn section_label(p: &Palette, label: &str, action: Option<El>) -> El {
    let mut r = row().w_full().items_center().justify_between().gap(10.0).flex_wrap();
    r = r.pt(18.0).pb(8.0).child(strong(label.to_string(), TEXT_TITLE, p.text));
    if let Some(action) = action {
        r = r.child(action);
    }
    r
}

/// A plain list: rows carry their own hairlines, the panel adds no box.
pub fn panel(p: &Palette, children: Vec<El>) -> El {
    let _ = p;
    col().w_full().children(children)
}

pub fn dot(color: Color) -> El {
    el().size(7.0, 7.0).radius(3.5).fill(color).a11y_hidden()
}

/// Dot plus text, laid out inline.
pub fn status_value(p: &Palette, dot_color: Color, label: &str, text_color: Color) -> El {
    let _ = p;
    row().items_center().gap(7.0).child(dot(dot_color)).child(txt(label.to_string(), TEXT_BODY, 400.0, text_color))
}

fn value_el(p: &Palette, value: String, narrow: bool) -> El {
    let t = txt(value, TEXT_BODY, 700.0, p.text).wrap();
    if narrow { t.w_full() } else { t.shrink().max_w(520.0) }
}

/// A label/value row with a hairline underneath; stacks vertically on narrow screens.
pub fn detail_row(p: &Palette, narrow: bool, label: &str, value: El, last: bool) -> El {
    let mut r = if narrow {
        col().w_full().py(11.0).gap(3.0).items_start()
    } else {
        row().w_full().min_h(46.0).py(11.0).items_center().justify_between().gap(18.0)
    };
    if !last {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    r.child(body(label.to_string(), TEXT_BODY, p.text_secondary).shrink().wrap()).child(value)
}

pub fn kv_row(p: &Palette, narrow: bool, label: &str, value: &str, last: bool) -> El {
    let v = value_el(p, value.to_string(), narrow);
    detail_row(p, narrow, label, v, last)
}

pub fn status_row(p: &Palette, narrow: bool, label: &str, dot_color: Color, state: &str, text_color: Color, last: bool) -> El {
    let v = status_value(p, dot_color, state, text_color);
    detail_row(p, narrow, label, v, last)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Soft,
    SmallPrimary,
    SmallSecondary,
    SmallGhost,
    SmallDanger,
    SmallSoft,
    SmallDangerGhost,
}

impl BtnKind {
    fn small(self) -> bool {
        matches!(self, Self::SmallPrimary | Self::SmallSecondary | Self::SmallGhost | Self::SmallDanger | Self::SmallSoft | Self::SmallDangerGhost)
    }
}

/// A button with a 40 pt (or 34 pt small) touch target and a visible label.
pub fn button(p: &Palette, key: &str, label: &str, kind: BtnKind, icon_glyph: Option<&str>) -> El {
    let small = kind.small();
    let (fg, bg, border) = match kind {
        BtnKind::Primary | BtnKind::SmallPrimary => (p.on_accent, Some(p.accent_top), None),
        BtnKind::Danger | BtnKind::SmallDanger => (p.on_accent, Some(p.danger), None),
        BtnKind::Secondary | BtnKind::SmallSecondary | BtnKind::Soft | BtnKind::SmallSoft => (p.text, None, Some(p.border)),
        BtnKind::Ghost | BtnKind::SmallGhost => (p.text_secondary, None, None),
        BtnKind::SmallDangerGhost => (p.danger_text, None, None),
    };
    let mut b = row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .h(if small { 34.0 } else { 40.0 })
        .px(if small { 11.0 } else { 15.0 })
        .radius(12.0)
        .gap(7.0)
        .items_center()
        .justify_center();
    if let Some(fill) = bg {
        b = b.fill(fill);
    } else {
        b = b.fill(Color::TRANSPARENT);
    }
    if let Some(border) = border {
        b = b.border(1.0, border);
    }
    let hover = match kind {
        BtnKind::Primary | BtnKind::SmallPrimary => p.accent_bottom,
        BtnKind::Danger | BtnKind::SmallDanger => p.danger,
        _ => p.row_hover,
    };
    b = b.hover_fill(hover);
    if let Some(glyph) = icon_glyph {
        b = b.child(icon(glyph, if small { 12.0 } else { 14.0 }, fg));
    }
    b.child(txt(label.to_string(), if small { TEXT_META } else { TEXT_BODY }, 700.0, fg))
}

/// A button that looks off and takes no press: the disabled state of `button`.
pub fn button_disabled(p: &Palette, key: &str, label: &str, icon_glyph: Option<&str>) -> El {
    let mut b = row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .h(34.0)
        .px(11.0)
        .radius(12.0)
        .gap(7.0)
        .items_center()
        .justify_center()
        .fill(p.disabled_fill)
        .disabled(true);
    if let Some(glyph) = icon_glyph {
        b = b.child(icon(glyph, 12.0, p.disabled_text));
    }
    b.child(txt(label.to_string(), TEXT_META, 700.0, p.disabled_text))
}

pub fn icon_button(p: &Palette, key: &str, glyph: &str, label: &str, size: f32) -> El {
    el()
        .key(key)
        .role("button")
        .label(label.to_string())
        .help(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .size(size, size)
        .radius(10.0)
        .center()
        .fill(Color::TRANSPARENT)
        .hover_fill(p.row_hover)
        .child(icon(glyph, (size * 0.42).round(), p.text_secondary))
}

pub fn field_label(p: &Palette, label: &str) -> El {
    txt(label.to_string(), TEXT_META, 700.0, p.text_secondary)
}

pub fn input_style(edit_el: El, p: &Palette) -> El {
    edit_el
        .single_line()
        .h(44.0)
        .padding(12.0)
        .radius(12.0)
        .fill(p.input_fill)
        .border(1.0, p.input_border)
        .font(regular(TEXT_BODY))
        .color(p.text)
}

/// A tinted notice strip with an icon and wrapping text.
pub fn banner(p: &Palette, kind: BannerKind, message: &str) -> El {
    let (bg, fg, glyph) = match kind {
        BannerKind::Warn => (p.warn_soft, p.warn_text, ICON_WARN),
        BannerKind::Danger => (p.danger_soft, p.danger_text, ICON_WARN),
        BannerKind::Info => (p.neutral_soft, p.text_secondary, ICON_INFO),
        BannerKind::Ok => (p.neutral_soft, p.ok_text, ICON_CHECK),
    };
    row()
        .w_full()
        .items_start()
        .gap(9.0)
        .padding(11.0)
        .radius(12.0)
        .fill(bg)
        .child(el().mt(1.0).child(icon(glyph, 12.0, fg)))
        .child(txt(message.to_string(), TEXT_META, 400.0, fg).wrap().grow(1.0))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Warn,
    Danger,
    Info,
    Ok,
}

pub fn badge(p: &Palette, label: &str, _tone: BannerKind) -> El {
    el().h(22.0).px(7.0).radius(6.0).center().fill(p.badge_fill).child(txt(label.to_string(), TEXT_META, 700.0, p.text_secondary))
}

/// Loading, empty or error panel shown in place of a page's content.
pub fn state_panel(p: &Palette, glyph: &str, title: &str, message: &str, action: Option<El>, narrow: bool) -> El {
    let mut content = col().grow(1.0).shrink().gap(4.0)
        .child(strong(title.to_string(), TEXT_TITLE, p.text))
        .child(body(message.to_string(), TEXT_BODY, p.text_secondary).wrap());
    if let Some(action) = action {
        content = content.child(el().h(6.0)).child(row().items_center().child(action));
    }
    let inner = if narrow {
        col().w_full().gap(10.0).items_start().child(icon(glyph, 18.0, p.text_secondary)).child(content)
    } else {
        row().w_full().gap(12.0).items_center().child(icon(glyph, 18.0, p.text_secondary)).child(content)
    };
    glass(p, 12.0).w_full().padding(16.0).child(inner)
}

pub fn scroll_col(key: &str) -> El {
    col().key(key).w_full().h_full().min_h(0.0).items_center().scroll(ScrollSpec { stick_bottom: false })
}

pub fn format_temp(t: Option<f64>) -> String {
    match t {
        Some(v) => format!("{v:.1}°C"),
        None => "—".to_string(),
    }
}

pub fn opt_f64(v: Option<f64>, unit: &str) -> String {
    match v {
        Some(x) => format!("{x:.0}{unit}"),
        None => "—".to_string(),
    }
}

/// Trim a float for display: `12.4` → "12.4", `10.0` → "10".
pub fn num(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    if s.contains('.') {
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        s
    } else {
        s
    }
}
