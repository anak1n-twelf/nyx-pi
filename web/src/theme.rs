//! Nyx-Pi palette: light and dark themes, four accents, OpenMono type and icon glyphs.

use rune::{Color, Family, TextStyle};

/// sRGB hex helper: `solid(0x0A84FF)` is opaque, `rgba(0x0A84FF, 0.3)` has alpha.
/// Rune's `Color` is linear sRGB, so the hex channels (authored as sRGB) are converted here.
pub fn rgba(hex: u32, a: f32) -> Color {
    fn lin(v: f32) -> f32 {
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    }
    Color {
        r: lin(((hex >> 16) & 0xFF) as f32 / 255.0),
        g: lin(((hex >> 8) & 0xFF) as f32 / 255.0),
        b: lin((hex & 0xFF) as f32 / 255.0),
        a,
    }
}

pub fn solid(hex: u32) -> Color {
    rgba(hex, 1.0)
}

/// The four type sizes the app uses.
pub const TEXT_META: f32 = 11.0;
pub const TEXT_BODY: f32 = 13.0;
pub const TEXT_TITLE: f32 = 16.0;
pub const TEXT_LARGE: f32 = 22.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeChoice {
    Light,
    Dark,
    Auto,
}

impl ThemeChoice {
    pub fn from_key(s: &str) -> Self {
        match s {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Auto => "auto",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::Auto => "Auto",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Light => ICON_SUN,
            Self::Dark => ICON_MOON,
            Self::Auto => ICON_AUTO,
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Auto,
            Self::Auto => Self::Light,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accent {
    Blue,
    Violet,
    Green,
    Amber,
}

impl Accent {
    pub const ALL: [Accent; 4] = [Accent::Blue, Accent::Violet, Accent::Green, Accent::Amber];

    pub fn from_key(s: &str) -> Self {
        match s {
            "violet" => Self::Violet,
            "green" => Self::Green,
            "amber" => Self::Amber,
            _ => Self::Blue,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Violet => "violet",
            Self::Green => "green",
            Self::Amber => "amber",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Violet => "Violet",
            Self::Green => "Green",
            Self::Amber => "Amber",
        }
    }
    /// The swatch colour itself.
    pub fn swatch(self) -> Color {
        match self {
            Self::Blue => solid(0x2F86F6),
            Self::Violet => solid(0x7A68EE),
            Self::Green => solid(0x22A05C),
            Self::Amber => solid(0xD08A10),
        }
    }
    /// Solid fill under white text (contrast >= 4.5:1 in both themes).
    pub fn fill_top(self) -> Color {
        match self {
            Self::Blue => solid(0x0E74E0),
            Self::Violet => solid(0x6152D9),
            Self::Green => solid(0x1B8450),
            Self::Amber => solid(0xA46205),
        }
    }
    pub fn fill_bottom(self) -> Color {
        match self {
            Self::Blue => solid(0x0A66C9),
            Self::Violet => solid(0x5244C6),
            Self::Green => solid(0x156E42),
            Self::Amber => solid(0x8C5200),
        }
    }
}

/// Icon glyphs from OpenMono-Icons (subset built by `web/fonts/subset-icons.ps1`).
pub const ICON_HOME: &str = "\u{f015}";
pub const ICON_WIFI: &str = "\u{f1eb}";
pub const ICON_BLUETOOTH: &str = "\u{f294}";
pub const ICON_TERMINAL: &str = "\u{f120}";
pub const ICON_CHIP: &str = "\u{f2db}";
pub const ICON_USB: &str = "\u{f287}";
pub const ICON_SIGNOUT: &str = "\u{f08b}";
#[allow(dead_code)]
pub const ICON_SIGN_OUT: &str = ICON_SIGNOUT;
pub const ICON_PLUS: &str = "\u{f067}";
pub const ICON_REFRESH: &str = "\u{f021}";
pub const ICON_LOCK: &str = "\u{f023}";
pub const ICON_SHIELD: &str = "\u{f132}";
pub const ICON_GEAR: &str = "\u{f013}";
pub const ICON_SUN: &str = "\u{f185}";
pub const ICON_MOON: &str = "\u{f186}";
pub const ICON_AUTO: &str = "\u{f042}";
pub const ICON_CHECK: &str = "\u{f00c}";
pub const ICON_CLOSE: &str = "\u{f00d}";
pub const ICON_WARN: &str = "\u{f071}";
pub const ICON_INFO: &str = "\u{f129}";
pub const ICON_CHEVRON_RIGHT: &str = "\u{f054}";
pub const ICON_SEARCH: &str = "\u{f002}";
pub const ICON_THERMO: &str = "\u{f2c9}";
pub const ICON_BOLT: &str = "\u{f0e7}";
pub const ICON_SIGNAL: &str = "\u{f012}";
pub const ICON_GAUGE: &str = "\u{f0e4}";
pub const ICON_USER: &str = "\u{f007}";
pub const ICON_KEY: &str = "\u{f084}";
pub const ICON_PI: &str = "\u{f315}";
pub const ICON_HDD: &str = "\u{f0a0}";
pub const ICON_SERVER: &str = "\u{f233}";
pub const ICON_PLUG: &str = "\u{f1e6}";
pub const ICON_SITEMAP: &str = "\u{f0e8}";

pub const FONT_FAMILY: &str = "OpenMono";
pub const ICON_FAMILY: &str = "OpenMono Icons";

pub fn font(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named(FONT_FAMILY))
}

pub fn bold(size: f32) -> TextStyle {
    font(size, 700.0)
}

pub fn regular(size: f32) -> TextStyle {
    font(size, 400.0)
}

pub fn italic(size: f32) -> TextStyle {
    font(size, 400.0).italic()
}

pub fn icon_font(size: f32) -> TextStyle {
    TextStyle::new(size, 400.0).family(Family::Named(ICON_FAMILY))
}

pub struct Palette {
    pub dark: bool,
    pub accent: Accent,
    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub bg: Color,
    pub surface: Color,
    pub surface_strong: Color,
    pub border: Color,
    pub divider: Color,
    pub row_hover: Color,
    pub input_fill: Color,
    pub input_border: Color,
    pub accent_top: Color,
    pub accent_bottom: Color,
    pub accent_text: Color,
    pub accent_soft: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub danger_text: Color,
    pub danger_soft: Color,
    pub warn_text: Color,
    pub warn_soft: Color,
    pub ok_text: Color,
    pub ok_dot: Color,
    pub warn_dot: Color,
    pub danger_dot: Color,
    pub neutral_dot: Color,
    pub neutral_soft: Color,
    pub segment_track: Color,
    pub segment_active: Color,
    pub modal_backdrop: Color,
    pub disabled_text: Color,
    pub disabled_fill: Color,
    pub badge_fill: Color,
    pub terminal_bg: Color,
    pub terminal_text: Color,
    pub focus: Color,
    pub rim_top: Color,
    pub rim_bottom: Color,
    pub raised_top: Color,
    pub raised_bottom: Color,
    pub raised_rim_top: Color,
    pub raised_rim_bottom: Color,
    pub raised_shine: Color,
    pub sunken_shadow: Color,
    pub press_shade: Color,
    pub shadow_near: Color,
    pub shadow_far: Color,
    pub cloud_a: Color,
    pub cloud_b: Color,
}

impl Palette {
    pub fn new(dark: bool, accent: Accent) -> Self {
        if dark {
            Self {
                dark,
                accent,
                text: solid(0xF2F2F3),
                text_secondary: solid(0xB4B5B9),
                text_muted: solid(0x8E9095),
                bg: solid(0x0B0B0C),
                surface: rgba(0xFFFFFF, 0.055),
                surface_strong: rgba(0xFFFFFF, 0.09),
                border: rgba(0xFFFFFF, 0.12),
                divider: rgba(0xFFFFFF, 0.08),
                row_hover: rgba(0xFFFFFF, 0.05),
                input_fill: rgba(0xFFFFFF, 0.05),
                input_border: rgba(0xFFFFFF, 0.14),
                accent_top: accent.fill_top(),
                accent_bottom: accent.fill_bottom(),
                accent_text: match accent {
                    Accent::Blue => solid(0x8FC0FF),
                    Accent::Violet => solid(0xBFAFFF),
                    Accent::Green => solid(0x7FE3A5),
                    Accent::Amber => solid(0xF3C173),
                },
                accent_soft: match accent {
                    Accent::Blue => rgba(0x4D9BFF, 0.14),
                    Accent::Violet => rgba(0x9787FF, 0.14),
                    Accent::Green => rgba(0x4ADE80, 0.12),
                    Accent::Amber => rgba(0xF5A623, 0.14),
                },
                on_accent: solid(0xFFFFFF),
                danger: solid(0xB3261E),
                danger_text: solid(0xFF9A90),
                danger_soft: rgba(0xFF6B6B, 0.14),
                warn_text: solid(0xF0B45C),
                warn_soft: rgba(0xF5A623, 0.12),
                ok_text: solid(0x7BDDA0),
                ok_dot: solid(0x4ADE80),
                warn_dot: solid(0xF5B041),
                danger_dot: solid(0xFF7B72),
                neutral_dot: solid(0x9096A2),
                neutral_soft: rgba(0xFFFFFF, 0.06),
                segment_track: rgba(0xFFFFFF, 0.06),
                segment_active: rgba(0xFFFFFF, 0.12),
                modal_backdrop: rgba(0x000000, 0.50),
                disabled_text: rgba(0xFFFFFF, 0.32),
                disabled_fill: rgba(0xFFFFFF, 0.06),
                badge_fill: rgba(0xFFFFFF, 0.07),
                rim_top: rgba(0xFFFFFF, 0.22),
                rim_bottom: rgba(0xFFFFFF, 0.06),
                raised_top: rgba(0xFFFFFF, 0.15),
                raised_bottom: rgba(0xFFFFFF, 0.06),
                raised_rim_top: rgba(0xFFFFFF, 0.20),
                raised_rim_bottom: rgba(0xFFFFFF, 0.07),
                raised_shine: rgba(0xFFFFFF, 0.08),
                sunken_shadow: rgba(0x000000, 0.45),
                press_shade: rgba(0x000000, 0.22),
                shadow_near: rgba(0x000000, 0.40),
                shadow_far: rgba(0x000000, 0.26),
                cloud_a: accent.swatch().alpha(0.20),
                cloud_b: accent.swatch().alpha(0.13),
                terminal_bg: rgba(0x08090B, 0.72),
                terminal_text: solid(0xDCE3EE),
                focus: match accent {
                    Accent::Blue => solid(0x8FC0FF),
                    Accent::Violet => solid(0xBFAFFF),
                    Accent::Green => solid(0x7FE3A5),
                    Accent::Amber => solid(0xF3C173),
                },
            }
        } else {
            Self {
                dark,
                accent,
                text: solid(0x121316),
                text_secondary: solid(0x55575E),
                text_muted: solid(0x6B6D74),
                bg: solid(0xF1F2F5),
                surface: rgba(0xFFFFFF, 0.58),
                surface_strong: rgba(0xFFFFFF, 0.82),
                border: rgba(0x121316, 0.12),
                divider: rgba(0x121316, 0.08),
                row_hover: rgba(0x121316, 0.04),
                input_fill: rgba(0xFFFFFF, 0.75),
                input_border: rgba(0x121316, 0.16),
                accent_top: accent.fill_top(),
                accent_bottom: accent.fill_bottom(),
                accent_text: match accent {
                    Accent::Blue => solid(0x0A5FC0),
                    Accent::Violet => solid(0x5041C0),
                    Accent::Green => solid(0x136B3F),
                    Accent::Amber => solid(0x8A5000),
                },
                accent_soft: match accent {
                    Accent::Blue => rgba(0x0A84FF, 0.10),
                    Accent::Violet => rgba(0x6D5CE6, 0.10),
                    Accent::Green => rgba(0x22A05C, 0.10),
                    Accent::Amber => rgba(0xD98A0B, 0.12),
                },
                on_accent: solid(0xFFFFFF),
                danger: solid(0xB3261E),
                danger_text: solid(0xA61E14),
                danger_soft: rgba(0xD93025, 0.10),
                warn_text: solid(0x8A4B00),
                warn_soft: rgba(0xD97706, 0.12),
                ok_text: solid(0x146C3A),
                ok_dot: solid(0x189A4C),
                warn_dot: solid(0xD97706),
                danger_dot: solid(0xD93025),
                neutral_dot: solid(0x8A909C),
                neutral_soft: rgba(0x121316, 0.05),
                segment_track: rgba(0x121316, 0.06),
                segment_active: rgba(0xFFFFFF, 0.95),
                modal_backdrop: rgba(0x121316, 0.28),
                disabled_text: rgba(0x121316, 0.36),
                disabled_fill: rgba(0x121316, 0.06),
                badge_fill: rgba(0x121316, 0.05),
                rim_top: rgba(0xFFFFFF, 0.95),
                rim_bottom: rgba(0x121316, 0.10),
                raised_top: solid(0xFFFFFF),
                raised_bottom: solid(0xEEEFF3),
                raised_rim_top: rgba(0x121316, 0.09),
                raised_rim_bottom: rgba(0x121316, 0.20),
                raised_shine: solid(0xFFFFFF),
                sunken_shadow: rgba(0x121316, 0.14),
                press_shade: rgba(0x121316, 0.08),
                shadow_near: rgba(0x121316, 0.10),
                shadow_far: rgba(0x121316, 0.07),
                cloud_a: accent.swatch().alpha(0.24),
                cloud_b: accent.swatch().alpha(0.16),
                terminal_bg: rgba(0xFFFFFF, 0.80),
                terminal_text: solid(0x1D1E22),
                focus: match accent {
                    Accent::Blue => solid(0x0A5FC0),
                    Accent::Violet => solid(0x5041C0),
                    Accent::Green => solid(0x136B3F),
                    Accent::Amber => solid(0x8A5000),
                },
            }
        }
    }
}
