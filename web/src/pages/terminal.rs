//! Terminal page: a shell on the Pi that fills the window.

use rune::{Cx, El, col};

use crate::app::State;
use crate::terminal::panel;
use crate::theme::*;
use crate::ui::*;

pub fn view(s: &State, p: &Palette, h: f32, narrow: bool, cx: &mut Cx<State>) -> El {
    let height = if narrow { h - 370.0 } else { h - 250.0 };
    col().w_full()
        .child(page_header(p, "Nyx-Pi", "Terminal", Some("A shell on the Pi, in this browser.".to_string()), narrow))
        .child(panel(s, p, narrow, height.max(220.0), cx))
}
