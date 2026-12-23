//! Page views. Each returns its scrollable content and an optional modal layer.

pub mod bluetooth;
pub mod login;
pub mod network;
pub mod overview;
pub mod system;
pub mod terminal;
pub mod usb;

use rune::{El, el};

use crate::app::State;
use crate::theme::*;

pub struct PageOut {
    pub body: El,
    pub overlay: Option<El>,
}

impl PageOut {
    pub fn body(body: El) -> Self {
        Self { body, overlay: None }
    }
    pub fn with_overlay(body: El, overlay: El) -> Self {
        Self { body, overlay: Some(overlay) }
    }
}

/// A modal layer: dimmed, softly blurred scrim with the card centred. The card traps focus,
/// dismisses on a click outside or Escape, and restores focus to the triggering control.
pub fn modal_layer(p: &Palette, card: El, dismiss: fn(&mut State)) -> El {
    el()
        .key("modal-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(p.modal_backdrop)
        .backdrop_blur(7.0)
        .a11y_hidden()
        .child(card.modal(true, dismiss))
}

/// Shared style for modal cards.
pub fn modal_card(p: &Palette, key: &str, title: &str) -> El {
    let _ = (key, title);
    crate::ui::glass_strong(p, 24.0).padding(22.0).gap(0.0)
}

pub fn dialog_shell(p: &Palette, key: &str, title: &str) -> El {
    crate::ui::glass_strong(p, 24.0).key(key).role("dialog").label(title.to_string()).padding(22.0).gap(0.0)
}

pub fn icon_button_el(p: &Palette, key: &str, glyph: &str, label: &str, tone: Tone) -> El {
    let (bg, fg) = p.tile(tone);
    el()
        .key(key)
        .role("button")
        .label(label.to_string())
        .help(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .size(34.0, 34.0)
        .radius(10.0)
        .center()
        .fill(bg)
        .hover_fill(p.nav_hover)
        .child(crate::ui::icon(glyph, 13.0, fg))
}
