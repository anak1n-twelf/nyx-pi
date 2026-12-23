//! Shared visual building blocks: glass surfaces, the gradient backdrop, tiles, rows, buttons.

use rune::{BackdropBlur, Color, El, ScrollSpec, col, el, row, text};

use crate::theme::*;

pub const CONTENT_MAX: f32 = 1040.0;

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

pub fn icon_tile(glyph: &str, tone: Tone, p: &Palette, size: f32) -> El {
    let (bg, fg) = p.tile(tone);
    el()
        .size(size, size)
        .radius(size * 0.3)
        .center()
        .fill(bg)
        .a11y_hidden()
        .child(icon(glyph, (size * 0.48).round(), fg))
}

/// A frosted glass card: translucent fill, real backdrop blur, light top rim, soft shadow.
pub fn glass(p: &Palette, radius: f32) -> El {
    let blur = if p.dark { 30.0 } else { 24.0 };
    col()
        .radius(radius)
        .fill(p.glass)
        .backdrop_blur(BackdropBlur::new(blur).saturate(1.7))
        .border_gradient(1.0, p.glass_border_top, p.glass_border_bottom)
        .shadow(16.0, 36.0, p.card_shadow)
}

pub fn glass_strong(p: &Palette, radius: f32) -> El {
    glass(p, radius).fill(p.glass_strong)
}

fn blob(x: f32, y: f32, w: f32, h: f32, color: Color) -> El {
    let clear = Color { a: 0.0, ..color };
    let soft = Color { a: color.a * 0.45, ..color };
    el()
        .absolute(x, y)
        .size(w, h)
        .a11y_hidden()
        .radial_gradient([0.5, 0.5], [w * 0.5, h * 0.5], [(0.0, color), (0.55, soft), (1.0, clear)])
}

/// The soft colourful gradient behind everything: a diagonal base plus four colour clouds.
pub fn backdrop(p: &Palette, w: f32, h: f32) -> El {
    let (blue, violet, green) = (300.0, 320.0, 300.0);
    el()
        .key("backdrop")
        .absolute(0.0, 0.0)
        .size(w, h)
        .fill(p.bg)
        .linear_gradient(160f32.to_radians(), [(0.0, p.bg_top), (1.0, p.bg_bottom)])
        .a11y_hidden()
        .child(blob(-150.0, -170.0, 760.0, 660.0, p.blob_blue))
        .child(blob(w - violet - 320.0, -190.0, 800.0, 700.0, p.blob_violet))
        .child(blob(w - green - 300.0, h - 520.0, 760.0, 680.0, p.blob_green))
        .child(blob(-170.0, h - blue - 210.0, 700.0, 620.0, p.blob_amber))
}

pub fn page_header(p: &Palette, eyebrow: &str, title: &str, lede: Option<String>, narrow: bool) -> El {
    let mut head = col().w_full().gap(5.0);
    if !eyebrow.is_empty() {
        head = head.child(body(eyebrow, 12.5, p.text_secondary));
    }
    let title_size = if narrow { 25.0 } else { 31.0 };
    let title_style = font(title_size, 700.0).tracking(if narrow { -0.4 } else { -0.7 });
    head = head.child(text(title.to_string()).font(title_style).color(p.text));
    if let Some(lede) = lede {
        head = head.child(body(lede, 12.5, p.text_secondary).w_full().wrap());
    }
    head.mb(if narrow { 14.0 } else { 20.0 })
}

/// A section heading row: uppercase label on the left, optional action on the right.
pub fn section_label(p: &Palette, label: &str, action: Option<El>, narrow: bool) -> El {
    let mut label_el = text(label.to_uppercase()).font(bold(11.0).tracking(0.7)).color(p.text_secondary);
    if narrow {
        label_el = strong(label.to_string(), 12.5, p.text_secondary);
    }
    let mut r = row().w_full().items_center().justify_between().gap(10.0);
    r = r.pt(if narrow { 16.0 } else { 22.0 }).pb(if narrow { 8.0 } else { 10.0 }).px(4.0);
    r = r.child(label_el);
    if let Some(action) = action {
        r = r.child(action);
    }
    r
}

/// A glass group that clips its rows to the rounded corners.
pub fn panel(p: &Palette, children: Vec<El>) -> El {
    glass(p, 20.0).w_full().clip_rounded(20.0).child(col().w_full().children(children))
}

pub fn dot(color: Color) -> El {
    el().size(8.0, 8.0).radius(4.0).fill(color).a11y_hidden()
}

/// Dot plus text, laid out inline.
pub fn status_value(p: &Palette, dot_color: Color, label: &str, text_color: Color) -> El {
    let _ = p;
    row().items_center().gap(7.0).child(dot(dot_color)).child(txt(label.to_string(), 13.0, 700.0, text_color))
}

fn value_el(p: &Palette, value: String, narrow: bool) -> El {
    let t = strong(value, 13.0, p.text).wrap();
    if narrow { t.w_full() } else { t.shrink().max_w(520.0) }
}

/// A label/value detail row; stacks vertically on narrow screens.
pub fn detail_row(p: &Palette, narrow: bool, label: &str, value: El, last: bool) -> El {
    let mut r = if narrow {
        col().w_full().px(18.0).py(11.0).gap(3.0).items_start()
    } else {
        row().w_full().min_h(50.0).px(20.0).py(11.0).items_center().justify_between().gap(18.0)
    };
    if !last {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    r.child(body(label.to_string(), 12.5, p.text_secondary).shrink().wrap()).child(value)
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
        BtnKind::Primary | BtnKind::SmallPrimary => (p.on_accent, Some((p.accent_top, p.accent_bottom)), None),
        BtnKind::Secondary | BtnKind::SmallSecondary => (p.text, None, Some(p.divider)),
        BtnKind::Ghost | BtnKind::SmallGhost => (p.accent_text, None, None),
        BtnKind::SmallDangerGhost => (p.danger_text, None, None),
        BtnKind::Danger | BtnKind::SmallDanger => (p.on_accent, Some((p.danger, p.danger)), None),
        BtnKind::Soft | BtnKind::SmallSoft => (p.accent_text, None, None),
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
        .radius(if small { 10.0 } else { 12.0 })
        .gap(7.0)
        .items_center()
        .justify_center();
    if let Some((top, bottom)) = bg {
        if top == bottom {
            b = b.fill(top);
        } else {
            b = b.gradient(top, bottom);
        }
    } else {
        b = b.fill(Color::TRANSPARENT);
    }
    if let Some(border) = border {
        b = b.border(1.0, border);
    }
    if matches!(kind, BtnKind::Soft | BtnKind::SmallSoft) {
        b = b.fill(p.accent_soft);
    }
    // `hover_fill` replaces the fill, so solid buttons hover to a deeper solid of their own.
    let hover = match kind {
        BtnKind::Primary | BtnKind::SmallPrimary => p.accent_bottom,
        BtnKind::Danger | BtnKind::SmallDanger => Color { r: p.danger.r * 0.82, g: p.danger.g * 0.82, b: p.danger.b * 0.82, a: 1.0 },
        BtnKind::Soft => p.accent_soft,
        _ => p.nav_hover,
    };
    b = b.hover_fill(hover);
    if let Some(glyph) = icon_glyph {
        b = b.child(icon(glyph, if small { 12.0 } else { 14.0 }, fg));
    }
    b.child(txt(label.to_string(), if small { 12.0 } else { 13.0 }, 700.0, fg))
}

/// A button that looks off and takes no press: the disabled state of `button`.
pub fn button_disabled(p: &Palette, key: &str, label: &str, icon_glyph: Option<&str>) -> El {
    let mut b = row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .h(34.0)
        .px(11.0)
        .radius(10.0)
        .gap(7.0)
        .items_center()
        .justify_center()
        .fill(p.disabled_fill)
        .disabled(true);
    if let Some(glyph) = icon_glyph {
        b = b.child(icon(glyph, 12.0, p.disabled_text));
    }
    b.child(txt(label.to_string(), 12.0, 700.0, p.disabled_text))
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
        .radius(size * 0.32)
        .center()
        .fill(Color::TRANSPARENT)
        .hover_fill(p.nav_hover)
        .child(icon(glyph, (size * 0.42).round(), p.text_secondary))
}

pub fn field_label(p: &Palette, label: &str) -> El {
    txt(label.to_string(), 12.0, 700.0, p.text_secondary)
}

pub fn input_style(edit_el: El, p: &Palette) -> El {
    edit_el
        .single_line()
        .h(46.0)
        .padding(12.0)
        .radius(12.0)
        .fill(p.input_fill)
        .border(1.0, p.input_border)
        .font(regular(14.0))
        .color(p.text)
}

/// A tinted notice strip with an icon and wrapping text.
pub fn banner(p: &Palette, kind: BannerKind, message: &str) -> El {
    let (bg, fg, glyph) = match kind {
        BannerKind::Warn => (p.warn_soft, p.warn_text, ICON_WARN),
        BannerKind::Danger => (p.danger_soft, p.danger_text, ICON_WARN),
        BannerKind::Info => (p.accent_soft, p.accent_text, ICON_INFO),
        BannerKind::Ok => (p.ok_dot.alpha(0.16), p.ok_text, ICON_CHECK),
    };
    row()
        .w_full()
        .items_start()
        .gap(10.0)
        .padding(12.0)
        .radius(12.0)
        .fill(bg)
        .child(el().mt(1.0).child(icon(glyph, 13.0, fg)))
        .child(txt(message.to_string(), 12.0, 400.0, fg).wrap().grow(1.0))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Warn,
    Danger,
    Info,
    Ok,
}

pub fn badge(p: &Palette, label: &str, tone: BannerKind) -> El {
    let (bg, fg) = match tone {
        BannerKind::Warn => (p.warn_soft, p.warn_text),
        BannerKind::Danger => (p.danger_soft, p.danger_text),
        BannerKind::Info => (p.accent_soft, p.accent_text),
        BannerKind::Ok => (p.ok_dot.alpha(0.16), p.ok_text),
    };
    el().h(24.0).px(8.0).radius(8.0).center().fill(bg).child(txt(label.to_string(), 10.5, 700.0, fg))
}

/// Loading, empty or error panel shown in place of a page's content.
pub fn state_panel(p: &Palette, glyph: &str, tone: Tone, title: &str, message: &str, action: Option<El>, narrow: bool) -> El {
    let mut content = col().grow(1.0).shrink().gap(4.0).child(strong(title.to_string(), 14.5, p.text)).child(body(message.to_string(), 12.5, p.text_secondary).wrap());
    if let Some(action) = action {
        content = content.child(el().h(6.0)).child(row().items_center().child(action));
    }
    let inner = if narrow {
        col().w_full().gap(12.0).items_start().child(icon_tile(glyph, tone, p, 38.0)).child(content)
    } else {
        row().w_full().gap(14.0).items_center().child(icon_tile(glyph, tone, p, 40.0)).child(content)
    };
    glass(p, 20.0).w_full().padding(20.0).child(inner)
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
