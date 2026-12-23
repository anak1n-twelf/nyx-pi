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
#[allow(dead_code)]
pub const ICON_PLUS: &str = "\u{f067}";
pub const ICON_REFRESH: &str = "\u{f021}";
pub const ICON_LOCK: &str = "\u{f023}";
pub const ICON_SHIELD: &str = "\u{f132}";
pub const ICON_POWER: &str = "\u{f011}";
pub const ICON_GEAR: &str = "\u{f013}";
pub const ICON_SUN: &str = "\u{f185}";
pub const ICON_MOON: &str = "\u{f186}";
pub const ICON_AUTO: &str = "\u{f042}";
pub const ICON_DOT: &str = "\u{f111}";
pub const ICON_CHECK: &str = "\u{f00c}";
pub const ICON_CLOSE: &str = "\u{f00d}";
pub const ICON_WARN: &str = "\u{f071}";
pub const ICON_INFO: &str = "\u{f129}";
pub const ICON_CHEVRON_RIGHT: &str = "\u{f054}";
pub const ICON_CHEVRON_DOWN: &str = "\u{f078}";
pub const ICON_SEARCH: &str = "\u{f002}";
pub const ICON_THERMO: &str = "\u{f2c9}";
pub const ICON_CLOCK: &str = "\u{f017}";
pub const ICON_BOLT: &str = "\u{f0e7}";
pub const ICON_SIGNAL: &str = "\u{f012}";
pub const ICON_GLOBE: &str = "\u{f0ac}";
pub const ICON_GAUGE: &str = "\u{f0e4}";
pub const ICON_LIST: &str = "\u{f03a}";
pub const ICON_USER: &str = "\u{f007}";
pub const ICON_KEY: &str = "\u{f084}";
pub const ICON_PI: &str = "\u{f315}";
pub const ICON_HDD: &str = "\u{f0a0}";
pub const ICON_SERVER: &str = "\u{f233}";
pub const ICON_DATABASE: &str = "\u{f1c0}";
pub const ICON_PLUG: &str = "\u{f1e6}";
pub const ICON_CALENDAR: &str = "\u{f073}";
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

#[derive(Clone, Copy)]
pub enum Tone {
    Blue,
    Indigo,
    Teal,
    Orange,
    Gray,
    Green,
}

pub struct Palette {
    pub dark: bool,
    pub accent: Accent,
    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub bg: Color,
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub blob_blue: Color,
    pub blob_violet: Color,
    pub blob_green: Color,
    pub blob_amber: Color,
    pub glass: Color,
    pub glass_strong: Color,
    pub glass_border_top: Color,
    pub glass_border_bottom: Color,
    pub divider: Color,
    pub card_shadow: Color,
    pub nav_hover: Color,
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
}

impl Palette {
    pub fn new(dark: bool, accent: Accent) -> Self {
        if dark {
            Self {
                dark,
                accent,
                text: solid(0xF2F5FC),
                text_secondary: solid(0xB8C2D6),
                text_muted: solid(0x96A2BA),
                bg: solid(0x080C17),
                bg_top: solid(0x0C1324),
                bg_bottom: solid(0x070B14),
                blob_blue: rgba(0x2F7DFF, 0.34),
                blob_violet: rgba(0x7C5CFF, 0.26),
                blob_green: rgba(0x2FBF7A, 0.16),
                blob_amber: rgba(0xFF9A3C, 0.14),
                glass: rgba(0x16203A, 0.60),
                glass_strong: rgba(0x1C2846, 0.76),
                glass_border_top: rgba(0xFFFFFF, 0.16),
                glass_border_bottom: rgba(0xFFFFFF, 0.05),
                divider: rgba(0xFFFFFF, 0.09),
                card_shadow: rgba(0x000000, 0.42),
                nav_hover: rgba(0xFFFFFF, 0.07),
                row_hover: rgba(0xFFFFFF, 0.05),
                input_fill: rgba(0x070B15, 0.60),
                input_border: rgba(0xFFFFFF, 0.16),
                accent_top: accent.fill_top(),
                accent_bottom: accent.fill_bottom(),
                accent_text: match accent {
                    Accent::Blue => solid(0x7DB9FF),
                    Accent::Violet => solid(0xB4A7FF),
                    Accent::Green => solid(0x6FE39D),
                    Accent::Amber => solid(0xF6BD62),
                },
                accent_soft: match accent {
                    Accent::Blue => rgba(0x4D9BFF, 0.20),
                    Accent::Violet => rgba(0x9787FF, 0.22),
                    Accent::Green => rgba(0x4ADE80, 0.18),
                    Accent::Amber => rgba(0xF5A623, 0.20),
                },
                on_accent: solid(0xFFFFFF),
                danger: solid(0xB3261E),
                danger_text: solid(0xFF9A90),
                danger_soft: rgba(0xFF6B6B, 0.16),
                warn_text: solid(0xF6C16A),
                warn_soft: rgba(0xF5A623, 0.16),
                ok_text: solid(0x67E391),
                ok_dot: solid(0x4ADE80),
                warn_dot: solid(0xF5B041),
                danger_dot: solid(0xFF7B72),
                neutral_dot: solid(0x8E9AB3),
                neutral_soft: rgba(0xFFFFFF, 0.08),
                segment_track: rgba(0xFFFFFF, 0.07),
                segment_active: rgba(0xFFFFFF, 0.16),
                modal_backdrop: rgba(0x02040A, 0.58),
                disabled_text: rgba(0xFFFFFF, 0.36),
                disabled_fill: rgba(0xFFFFFF, 0.08),
                badge_fill: rgba(0xFFFFFF, 0.09),
                terminal_bg: solid(0x05080F),
                terminal_text: solid(0xCFE3FF),
            }
        } else {
            Self {
                dark,
                accent,
                text: solid(0x101114),
                text_secondary: solid(0x4A4E5C),
                text_muted: solid(0x5A6070),
                bg: solid(0xE9ECF1),
                bg_top: solid(0xEEF1F6),
                bg_bottom: solid(0xE2E6EE),
                blob_blue: rgba(0x0A84FF, 0.36),
                blob_violet: rgba(0x5E5CE6, 0.30),
                blob_green: rgba(0x30B058, 0.24),
                blob_amber: rgba(0xFF9500, 0.22),
                glass: rgba(0xFFFFFF, 0.48),
                glass_strong: rgba(0xFFFFFF, 0.68),
                glass_border_top: rgba(0xFFFFFF, 0.86),
                glass_border_bottom: rgba(0xFFFFFF, 0.34),
                divider: rgba(0xFFFFFF, 0.60),
                card_shadow: rgba(0x142032, 0.20),
                nav_hover: rgba(0xFFFFFF, 0.48),
                row_hover: rgba(0xFFFFFF, 0.32),
                input_fill: rgba(0xFFFFFF, 0.70),
                input_border: rgba(0xFFFFFF, 0.85),
                accent_top: accent.fill_top(),
                accent_bottom: accent.fill_bottom(),
                accent_text: match accent {
                    Accent::Blue => solid(0x0A5FC0),
                    Accent::Violet => solid(0x5041C0),
                    Accent::Green => solid(0x136B3F),
                    Accent::Amber => solid(0x8A5000),
                },
                accent_soft: match accent {
                    Accent::Blue => rgba(0x0A84FF, 0.15),
                    Accent::Violet => rgba(0x6D5CE6, 0.15),
                    Accent::Green => rgba(0x22A05C, 0.15),
                    Accent::Amber => rgba(0xD98A0B, 0.18),
                },
                on_accent: solid(0xFFFFFF),
                danger: solid(0xB3261E),
                danger_text: solid(0xA61E14),
                danger_soft: rgba(0xD93025, 0.12),
                warn_text: solid(0x8A4B00),
                warn_soft: rgba(0xF59E0B, 0.16),
                ok_text: solid(0x116434),
                ok_dot: solid(0x189A4C),
                warn_dot: solid(0xD97706),
                danger_dot: solid(0xD93025),
                neutral_dot: solid(0x8A909C),
                neutral_soft: rgba(0x46474D, 0.10),
                segment_track: rgba(0x46474D, 0.11),
                segment_active: rgba(0xFFFFFF, 0.90),
                modal_backdrop: rgba(0x1E2430, 0.34),
                disabled_text: rgba(0x101114, 0.38),
                disabled_fill: rgba(0x101114, 0.08),
                badge_fill: rgba(0x101114, 0.07),
                terminal_bg: solid(0x0B1220),
                terminal_text: solid(0xD8ECFF),
            }
        }
    }

    /// Soft tile background and icon colour for a decorative icon tile.
    pub fn tile(&self, tone: Tone) -> (Color, Color) {
        if self.dark {
            match tone {
                Tone::Blue => (rgba(0x3B8BFF, 0.20), solid(0x7DB9FF)),
                Tone::Indigo => (rgba(0x8B7BFF, 0.20), solid(0xB4A7FF)),
                Tone::Teal => (rgba(0x3CC5DD, 0.18), solid(0x6FD6E8)),
                Tone::Orange => (rgba(0xFFA52E, 0.18), solid(0xF6BD62)),
                Tone::Gray => (rgba(0xFFFFFF, 0.09), solid(0xB8C2D6)),
                Tone::Green => (rgba(0x4ADE80, 0.18), solid(0x6FE39D)),
            }
        } else {
            match tone {
                Tone::Blue => (rgba(0x0A84FF, 0.15), solid(0x0A63C8)),
                Tone::Indigo => (rgba(0x5E5CE6, 0.15), solid(0x5041C0)),
                Tone::Teal => (rgba(0x30B0C7, 0.17), solid(0x11778C)),
                Tone::Orange => (rgba(0xFF9500, 0.17), solid(0x9A5500)),
                Tone::Gray => (rgba(0x46474D, 0.11), solid(0x3E414C)),
                Tone::Green => (rgba(0x22A05C, 0.16), solid(0x136B3F)),
            }
        }
    }
}
