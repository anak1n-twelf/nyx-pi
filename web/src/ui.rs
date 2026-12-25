//! Shared visual building blocks: surfaces, the backdrop, rows, buttons and states.

use std::{cell::RefCell, f32::consts::PI};

use rune::{BackdropBlur, Color, El, Pixels, ScrollSpec, Shadow, col, el, row, text};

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

/// Frosted glass: blurs what is behind it, with a rim lit from above and a soft shadow.
pub fn glass(p: &Palette, radius: f32) -> El {
    frost(p, col().radius(radius))
        .border_gradient(1.0, p.rim_top, p.rim_bottom)
        .shadow(1.0, 2.0, p.shadow_near)
        .shadow(10.0, 30.0, p.shadow_far)
}

/// The frosted fill alone, for bars that run edge to edge.
pub fn frost(p: &Palette, e: El) -> El {
    e.fill(p.surface).backdrop_blur(BackdropBlur::new(26.0).saturate(1.5))
}

fn inset(y: f32, blur: f32, color: Color) -> Shadow {
    Shadow { x: 0.0, y, blur, spread: 0.0, color, inset: true }
}

/// Neutral relief: lit top edge, shaded bottom edge, short shadow. It sinks a little when pressed.
pub fn raised(p: &Palette, e: El) -> El {
    e.fill(Color::TRANSPARENT)
        .linear_gradient(PI, [(0.0, p.raised_top), (1.0, p.raised_bottom)])
        .border_gradient(1.0, p.raised_rim_top, p.raised_rim_bottom)
        .shadow(1.0, 2.0, p.shadow_near)
        .shadow(3.0, 8.0, p.shadow_far)
        .box_shadow(inset(1.0, 0.0, p.raised_shine))
}

/// The same relief in a solid colour, under white text.
fn raised_solid(p: &Palette, e: El, top: Color, bottom: Color) -> El {
    e.fill(bottom)
        .linear_gradient(PI, [(0.0, top), (1.0, bottom)])
        .border_gradient(1.0, rgba(0xFFFFFF, 0.14), rgba(0x000000, 0.08))
        .shadow(1.0, 2.0, p.shadow_near)
}

/// Hover and press feedback shared by everything raised.
pub fn pressable(p: &Palette, e: El) -> El {
    e.hover(p.row_hover).press(p.press_shade).press_offset(0.0, 1.0)
}

/// A surface carved into the glass: inputs and the segment track.
pub fn sunken(p: &Palette, e: El) -> El {
    e.box_shadow(inset(1.0, 3.0, p.sunken_shadow))
}

/// The last backdrop drawn, with the size and colours it was drawn for.
type Baked = ((u32, u32, bool, &'static str, bool), Pixels);

thread_local! {
    static BACKDROP: RefCell<Option<Baked>> = const { RefCell::new(None) };
}

fn srgb8(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b].map(|v| 255.0 * if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 })
}

/// Offset from the centre, radius and sRGB colour of each shape behind the login card.
const AURA: [(f32, f32, f32, [f32; 3]); 3] = [
    (-140.0, -90.0, 150.0, [59.0, 130.0, 246.0]),
    (150.0, -20.0, 135.0, [139.0, 92.0, 246.0]),
    (-20.0, 120.0, 120.0, [45.0, 212.0, 191.0]),
];

/// Where each of those colours sits once signed in, as a fraction of the window.
const EDGES: [(f32, f32); 3] = [(0.0, 0.0), (1.0, 0.3), (0.45, 1.05)];

/// Paints the backdrop into pixels. Rune's web renderer does not dither gradients, so wide faint
/// ones show rings; one grey level of noise per pixel hides them.
fn bake_backdrop(p: &Palette, w: u32, h: u32, aura: f32) -> Pixels {
    let side = w.max(h) as f32;
    let falloff = |len: u32, centre: f32, sigma: f32| -> Vec<f32> {
        (0..len).map(|i| (-((i as f32 - centre) / sigma).powi(2)).exp()).collect()
    };
    let (ax, ay) = (falloff(w, w as f32 * 0.5, side * 0.62), falloff(h, 0.0, side * 0.34));
    let (bx, by) = (falloff(w, w as f32 * 0.5, side * 0.62), falloff(h, h as f32, side * 0.34));
    let (bg, a, b) = (srgb8(p.bg), srgb8(p.cloud_a), srgb8(p.cloud_b));
    let mut seed = 0x9E37_79B9_u32;
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h as usize {
        for x in 0..w as usize {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let noise = ((seed & 0xFFFF) + (seed >> 16)) as f32 / 65_535.0 - 1.0;
            let (ka, kb) = (p.cloud_a.a * ax[x] * ay[y], p.cloud_b.a * bx[x] * by[y]);
            let mut px = [0.0_f32; 3];
            for i in 0..3 {
                let v = bg[i] + (a[i] - bg[i]) * ka;
                px[i] = v + (b[i] - v) * kb;
            }
            // Soft colour shapes around the middle, for the login glass to fog over.
            if aura > 0.0 {
                for (dx, dy, r, rgb) in AURA {
                    let ox = x as f32 - (w as f32 * 0.5 + dx * aura);
                    let oy = y as f32 - (h as f32 * 0.5 + dy * aura);
                    let t = ((r * aura * 1.75 - (ox * ox + oy * oy).sqrt()) / (r * aura * 1.6)).clamp(0.0, 1.0);
                    let k = t * t * (3.0 - 2.0 * t) * if p.dark { 0.16 } else { 0.20 };
                    for i in 0..3 {
                        px[i] += (rgb[i] - px[i]) * k;
                    }
                }
            }
            // Signed in: the same colours, barely there and only along the edges.
            if aura == 0.0 {
                for (&(fx, fy), (_, _, _, rgb)) in EDGES.iter().zip(AURA) {
                    let ox = x as f32 - w as f32 * fx;
                    let oy = y as f32 - h as f32 * fy;
                    let t = (1.0 - (ox * ox + oy * oy).sqrt() / (side * 0.46)).clamp(0.0, 1.0);
                    let k = t * t * (3.0 - 2.0 * t) * if p.dark { 0.06 } else { 0.07 };
                    for i in 0..3 {
                        px[i] += (rgb[i] - px[i]) * k;
                    }
                }
            }
            for v in px {
                out.push((v + noise + 0.5) as u8);
            }
            out.push(255);
        }
    }
    Pixels::from_rgba(w, h, out)
}

pub fn glass_strong(p: &Palette, radius: f32) -> El {
    glass(p, radius).fill(p.surface_strong)
}

/// A neutral backdrop: a breath of accent light from above, a little shade below.
pub fn backdrop(p: &Palette, w: f32, h: f32, aura: bool) -> El {
    // Whole steps of 64 points, so dragging the window edge does not repaint on every frame;
    // very large windows are painted at half size.
    let step = |v: f32| ((v.clamp(64.0, 7680.0) / 64.0).ceil() * 64.0) as u32;
    let (fw, fh) = (step(w), step(h));
    let div = if fw * fh > 2_500_000 { 2 } else { 1 };
    let id = (fw / div, fh / div, p.dark, p.accent.key(), aura);
    let scale = if aura { 1.0 / div as f32 } else { 0.0 };
    let pixels = BACKDROP.with_borrow_mut(|slot| match slot {
        Some((have, pixels)) if *have == id => pixels.clone(),
        _ => slot.insert((id, bake_backdrop(p, id.0, id.1, scale))).1.clone(),
    });
    el()
        .key("backdrop")
        .absolute(0.0, 0.0)
        .size(fw as f32, fh as f32)
        .fill(p.bg)
        .pixels(&pixels)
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

/// A list on one sheet of glass; rows carry their own hairlines.
pub fn panel(p: &Palette, children: Vec<El>) -> El {
    glass(p, 16.0).w_full().px(18.0).py(4.0).children(children)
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
    let (fg, solid_fill) = match kind {
        BtnKind::Primary | BtnKind::SmallPrimary => (p.on_accent, Some((p.accent_top, p.accent_bottom))),
        BtnKind::Danger | BtnKind::SmallDanger => (p.on_accent, Some((p.danger, solid(0xAB241C)))),
        BtnKind::Secondary | BtnKind::SmallSecondary | BtnKind::Soft | BtnKind::SmallSoft => (p.text, None),
        BtnKind::Ghost | BtnKind::SmallGhost => (p.accent_text, None),
        BtnKind::SmallDangerGhost => (p.danger_text, None),
    };
    let mut b = row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .h(if small { 34.0 } else { 40.0 })
        .px(if small { 14.0 } else { 18.0 })
        .radius(if small { 17.0 } else { 20.0 })
        .gap(7.0)
        .items_center()
        .justify_center();
    b = match solid_fill {
        Some((top, bottom)) => raised_solid(p, b, top, bottom),
        // Secondary actions are plain text until hovered, as on Apple platforms.
        None if matches!(kind, BtnKind::Ghost | BtnKind::SmallGhost | BtnKind::SmallDangerGhost) => b,
        None => raised(p, b),
    };
    b = pressable(p, b);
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
        .px(14.0)
        .radius(17.0)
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
    let b = el()
        .key(key)
        .role("button")
        .label(label.to_string())
        .help(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .size(size, size)
        .radius(size / 2.0)
        .center()
        .child(icon(glyph, (size * 0.42).round(), p.text_secondary));
    pressable(p, raised(p, b))
}

pub fn field_label(p: &Palette, label: &str) -> El {
    txt(label.to_string(), TEXT_META, 700.0, p.text_secondary)
}

pub fn input_style(edit_el: El, p: &Palette) -> El {
    sunken(p, edit_el)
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
    glass(p, 16.0).w_full().padding(18.0).child(inner)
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
