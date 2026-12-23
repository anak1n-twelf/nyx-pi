//! Terminal colour themes.

use rune::Color;

/// Colours for a terminal. `background` may be translucent (alpha below 1).
#[derive(Clone, Debug, PartialEq)]
pub struct TermTheme {
    pub background: Color,
    pub foreground: Color,
    pub cursor: Color,
    pub selection: Color,
    /// ANSI colours 0..15 (black, red, green, yellow, blue, magenta, cyan, white, then bright).
    pub ansi: [Color; 16],
}

const fn rgb(hex: u32) -> u32 { hex }

impl TermTheme {
    /// Dark theme with readable ANSI colours (all normal/bright inks contrast the background).
    pub fn dark() -> Self {
        Self {
            background: Color::srgb(rgb(0x12141a)),
            foreground: Color::srgb(0xd8dee9),
            cursor: Color::srgb(0xf2f4f8),
            selection: Color::srgba(0x78a0ff_59),
            ansi: [
                Color::srgb(0x4c566a),
                Color::srgb(0xf07178),
                Color::srgb(0xa6d189),
                Color::srgb(0xe5c07b),
                Color::srgb(0x6ca4f8),
                Color::srgb(0xc678dd),
                Color::srgb(0x56b6c2),
                Color::srgb(0xc8ccd4),
                Color::srgb(0x6e7a90),
                Color::srgb(0xff8b92),
                Color::srgb(0xb9e59f),
                Color::srgb(0xf4d69b),
                Color::srgb(0x8ab8ff),
                Color::srgb(0xd79aea),
                Color::srgb(0x78c9d3),
                Color::srgb(0xf2f4f8),
            ],
        }
    }

    /// Light theme with readable ANSI colours on a paper-white background.
    pub fn light() -> Self {
        Self {
            background: Color::srgb(0xfbfaf7),
            foreground: Color::srgb(0x1f2328),
            cursor: Color::srgb(0x1f2328),
            selection: Color::srgba(0x2864dc_38),
            ansi: [
                Color::srgb(0x24292f),
                Color::srgb(0xc93b43),
                Color::srgb(0x2e7d32),
                Color::srgb(0x9e6a03),
                Color::srgb(0x1f6feb),
                Color::srgb(0x893fb2),
                Color::srgb(0x0b7c8c),
                Color::srgb(0x57606a),
                Color::srgb(0x57606a),
                Color::srgb(0xd94850),
                Color::srgb(0x388e3c),
                Color::srgb(0xb57b05),
                Color::srgb(0x2b7fff),
                Color::srgb(0x9c51c7),
                Color::srgb(0x1590a2),
                Color::srgb(0x1f2328),
            ],
        }
    }

    /// Resolve a palette index 0..255: 0..15 from the theme, 16..231 the xterm 6x6x6 cube,
    /// 232..255 the grey ramp.
    pub fn indexed(&self, i: u8) -> Color {
        if let Some(c) = self.ansi.get(usize::from(i)) {
            return *c;
        }
        let (r, g, b) = if i < 232 {
            let n = i - 16;
            let levels = [0u8, 95, 135, 175, 215, 255];
            (levels[(n / 36) as usize], levels[((n / 6) % 6) as usize], levels[(n % 6) as usize])
        } else {
            let v = 8 + (i - 232) * 10;
            (v, v, v)
        };
        Color::srgb_u8(r, g, b)
    }

    pub(crate) fn hash64(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mut mix = |c: Color| {
            for v in [c.r, c.g, c.b, c.a] {
                h ^= u64::from(v.to_bits());
                h = h.wrapping_mul(0x100000001b3);
            }
        };
        mix(self.background);
        mix(self.foreground);
        mix(self.cursor);
        mix(self.selection);
        for c in self.ansi {
            mix(c);
        }
        h
    }
}

impl Default for TermTheme {
    fn default() -> Self {
        Self::dark()
    }
}
