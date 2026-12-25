//! Login and first-visit password setup: one sheet of fogged glass over soft colour.

use rune::{BackdropBlur, El, Spring, Transition, col, el, row, text, text_input};

use crate::app::{self, SessionPhase, State};
use crate::theme::*;
use crate::ui::*;

const PILL_H: f32 = 52.0;
const GO: f32 = 40.0;

fn spring() -> Spring {
    Spring::new(0.38, 0.18)
}

/// Content that replaces or joins other content melts in instead of jumping.
fn melt() -> Transition {
    Transition::blur(6.0).combined(Transition::scale(0.94))
}

fn login_card(p: &Palette, w: f32) -> El {
    // Three shadows lift the card: a tight one for contact, two wide ones for height.
    let shade = |light: f32, dark: f32| rgba(if p.dark { 0x000000 } else { 0x1B2440 }, if p.dark { dark } else { light });
    col()
        .key("login-card")
        .w(340.0)
        .max_w((w - 32.0).max(240.0))
        .padding(26.0)
        .gap(0.0)
        .items_center()
        .radius(32.0)
        .fill(rgba(0xFFFFFF, if p.dark { 0.075 } else { 0.62 }))
        .backdrop_blur(BackdropBlur::new(48.0).saturate(1.7))
        .border_gradient(1.0, p.rim_top, p.rim_bottom)
        .shadow(2.0, 6.0, shade(0.07, 0.35))
        .shadow(14.0, 30.0, shade(0.10, 0.40))
        .shadow(44.0, 90.0, shade(0.18, 0.55))
        .motion(spring())
        .transition(melt())
}

fn wordmark(p: &Palette) -> El {
    text("Nyx-Pi").font(font(TEXT_LARGE, 700.0).tracking(-0.6)).color(p.text)
}

fn caption(message: &str, color: rune::Color) -> El {
    body(message.to_string(), TEXT_META, color).wrap()
}

fn stage(p: &Palette, w: f32, h: f32, card: El) -> El {
    col()
        .key("login")
        .size(w, h)
        .center()
        .padding(16.0)
        .gap(0.0)
        .child(card)
        .child(el().h(40.0))
        .child(app::theme_toggle(p, 34.0))
}

/// The glass capsule that holds a password field and, once there is something to send, its button.
fn pill(p: &Palette, field: El, go: Option<El>) -> El {
    let slot = el().h(GO).animated_width(if go.is_some() { GO } else { 0.0 }, spring());
    let slot = match go {
        Some(button) => slot.child(button),
        None => slot,
    };
    sunken(p, row())
        .w_full()
        .h(PILL_H)
        .padding(5.0)
        .gap(4.0)
        .items_center()
        .radius(PILL_H / 2.0)
        .fill(rgba(0xFFFFFF, if p.dark { 0.05 } else { 0.55 }))
        .border(1.0, p.input_border)
        .child(field)
        .child(slot)
}

fn field(p: &Palette, edit: El) -> El {
    edit.single_line()
        .grow(1.0)
        .shrink()
        .h(GO)
        .px(14.0)
        .py(10.0)
        .radius(GO / 2.0)
        .font(regular(TEXT_BODY))
        .color(p.text)
}

/// The round button inside the capsule. Its glyph morphs while the request is in flight.
fn go_button(p: &Palette, key: &str, label: &str, busy: bool) -> El {
    let (glyph_key, glyph) = if busy { ("go-busy", ICON_REFRESH) } else { ("go-ready", ICON_CHEVRON_RIGHT) };
    let b = el()
        .key(key)
        .role("button")
        .label(label.to_string())
        .help(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .size(GO, GO)
        .radius(GO / 2.0)
        .center()
        .fill(p.accent_bottom)
        .disabled(busy)
        .child(el().key(glyph_key).transition(melt()).child(icon(glyph, 13.0, p.on_accent)))
        .transition(Transition::scale(0.5).allow_small_scale().combined(Transition::blur(4.0)));
    pressable(p, b)
}

/// Shown while the first `GET /api/session` is in flight.
pub fn checking_view(p: &Palette, w: f32, h: f32, _narrow: bool) -> El {
    let card = login_card(p, w)
        .child(wordmark(p))
        .child(el().h(8.0))
        .child(caption("Connecting\u{2026}", p.text_secondary));
    stage(p, w, h, card)
}

pub fn view(s: &State, p: &Palette, w: f32, h: f32, _narrow: bool) -> El {
    let mut card = login_card(p, w);

    if s.session_phase == SessionPhase::Error {
        card = card
            .child(strong("Cannot reach the Pi", TEXT_TITLE, p.text))
            .child(el().h(8.0))
            .child(caption(&s.session_error, p.danger_text))
            .child(el().h(18.0))
            .child(button(p, "session-retry", "Try again", BtnKind::Secondary, Some(ICON_REFRESH)).w_full().on_press(app::check_session));
        return stage(p, w, h, card);
    }

    if !s.configured {
        let new_password = text_input(&s.setup_password, regular(TEXT_BODY))
            .key("setup-password")
            .label("New password")
            .placeholder("New password", p.text_muted)
            .autofocus()
            .on_edit(|st: &mut State| &mut st.setup_password)
            .on_submit(app::setup_focus_repeat);
        let repeat = text_input(&s.setup_repeat, regular(TEXT_BODY))
            .key("setup-repeat")
            .label("Repeat password")
            .placeholder("Repeat password", p.text_muted)
            .on_edit(|st: &mut State| &mut st.setup_repeat)
            .on_submit(app::setup_attempt);
        let go = (!s.setup_repeat.text.is_empty() || s.setup_busy)
            .then(|| go_button(p, "setup-submit", "Save and enter", s.setup_busy).on_press(app::setup_attempt));

        card = card
            .child(wordmark(p))
            .child(el().h(8.0))
            .child(caption("Choose a password", p.text_secondary))
            .child(el().h(20.0))
            .child(pill(p, field(p, new_password), None))
            .child(el().h(8.0))
            .child(pill(p, field(p, repeat), go))
            .child(el().h(12.0));
        card = match &s.setup_error {
            Some(err) => card.child(caption(err, p.danger_text).key("setup-error").transition(melt())),
            None => card.child(caption("10 characters or more", p.text_muted).key("setup-hint").transition(melt())),
        };
        return stage(p, w, h, card);
    }

    let password = text_input(&s.password, regular(TEXT_BODY))
        .key("login-password")
        .label("Password")
        .placeholder("Password", p.text_muted)
        .autofocus()
        .on_edit(|st: &mut State| &mut st.password)
        .on_submit(app::login_attempt);
    let go = (!s.password.text.is_empty() || s.login_busy)
        .then(|| go_button(p, "login-submit", "Sign in", s.login_busy).on_press(app::login_attempt));

    card = card.child(wordmark(p)).child(el().h(20.0)).child(pill(p, field(p, password), go));
    if let Some(err) = &s.login_error {
        card = card.child(el().h(12.0)).child(caption(err, p.danger_text).key("login-error").transition(melt()));
    } else if let Some(notice) = &s.login_notice {
        card = card.child(el().h(12.0)).child(caption(notice, p.text_secondary).key("login-notice").transition(melt()));
    }

    stage(p, w, h, card)
}
