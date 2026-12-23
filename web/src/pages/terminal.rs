//! Terminal page: a shell on the Pi that fills the window.

use rune::{Cx, El, col};

use crate::app::State;
use crate::terminal::panel;
use crate::theme::*;

pub fn view(s: &State, p: &Palette, h: f32, narrow: bool, cx: &mut Cx<State>) -> El {
    // Leave room for the top bar, bottom nav, page padding, the status line and the mobile keys.
    let height = if narrow { h - 250.0 } else { h - 110.0 };
    col().w_full().child(panel(s, p, narrow, height.max(160.0), cx))
}
