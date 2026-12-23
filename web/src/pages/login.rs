//! Login and first-visit password setup.

use rune::{El, col, el, text_input};

use crate::app::{self, SessionPhase, State};
use crate::theme::*;
use crate::ui::*;

fn login_card(p: &Palette, narrow: bool, w: f32) -> El {
    glass_strong(p, 14.0)
        .key("login-card")
        .w(380.0)
        .max_w((w - 32.0).max(240.0))
        .padding(if narrow { 20.0 } else { 28.0 })
        .gap(0.0)
}

fn stage(p: &Palette, w: f32, h: f32, card: El, theme: ThemeChoice) -> El {
    col()
        .key("login")
        .size(w, h)
        .center()
        .padding(16.0)
        .gap(0.0)
        .child(card)
        .child(el().h(18.0))
        .child(el().w(200.0).child(app::theme_segment_active(p, theme)))
}

/// Shown while the first `GET /api/session` is in flight.
pub fn checking_view(p: &Palette, w: f32, h: f32, _narrow: bool, theme: ThemeChoice) -> El {
    let card = login_card(p, true, w)
        .child(strong("Nyx-Pi", TEXT_LARGE, p.text))
        .child(el().h(6.0))
        .child(body("Connecting to the Pi…", TEXT_BODY, p.text_secondary));
    stage(p, w, h, card, theme)
}

pub fn view(s: &State, p: &Palette, w: f32, h: f32, narrow: bool) -> El {
    let mut card = login_card(p, narrow, w);

    if s.session_phase == SessionPhase::Error {
        card = card
            .child(strong("Cannot reach the Pi", TEXT_TITLE, p.text))
            .child(el().h(6.0))
            .child(body("The manager could not check your session.", TEXT_BODY, p.text_secondary).wrap())
            .child(el().h(12.0))
            .child(banner(p, BannerKind::Danger, &s.session_error))
            .child(el().h(16.0))
            .child(button(p, "session-retry", "Try again", BtnKind::Secondary, Some(ICON_REFRESH)).w_full().on_press(app::check_session));
        return stage(p, w, h, card, s.theme);
    }

    if !s.configured {
        card = card
            .child(strong("Choose a password", TEXT_LARGE, p.text))
            .child(el().h(6.0))
            .child(body("This is your first visit. The password you choose will be needed from now on.", TEXT_BODY, p.text_secondary).wrap());
        if let Some(err) = &s.setup_error {
            card = card.child(el().h(12.0)).child(banner(p, BannerKind::Danger, err));
        }
        card = card
            .child(el().h(16.0))
            .child(field_label(p, "New password"))
            .child(el().h(6.0))
            .child(
                input_style(
                    text_input(&s.setup_password, regular(TEXT_BODY))
                        .key("setup-password")
                        .label("New password")
                        .placeholder("New password", p.text_muted)
                        .autofocus()
                        .on_edit(|st: &mut State| &mut st.setup_password)
                        .on_submit(app::setup_focus_repeat),
                    p,
                )
                .w_full(),
            )
            .child(el().h(6.0))
            .child(body("10 characters or more", TEXT_META, p.text_muted))
            .child(el().h(12.0))
            .child(field_label(p, "Repeat password"))
            .child(el().h(6.0))
            .child(
                input_style(
                    text_input(&s.setup_repeat, regular(TEXT_BODY))
                        .key("setup-repeat")
                        .label("Repeat password")
                        .placeholder("Repeat password", p.text_muted)
                        .on_edit(|st: &mut State| &mut st.setup_repeat)
                        .on_submit(app::setup_attempt),
                    p,
                )
                .w_full(),
            )
            .child(el().h(16.0))
            .child(
                button(p, "setup-submit", if s.setup_busy { "Saving…" } else { "Save and enter" }, BtnKind::Primary, Some(ICON_LOCK))
                    .w_full()
                    .h(44.0)
                    .disabled(s.setup_busy)
                    .on_press(app::setup_attempt),
            );
        return stage(p, w, h, card, s.theme);
    }

    card = card
        .child(strong("Nyx-Pi", TEXT_LARGE, p.text))
        .child(el().h(16.0))
        .child(field_label(p, "Password"));
    if let Some(notice) = &s.login_notice {
        card = card.child(el().h(12.0)).child(banner(p, BannerKind::Info, notice));
    }
    if let Some(err) = &s.login_error {
        card = card.child(el().h(12.0)).child(banner(p, BannerKind::Danger, err));
    }
    card = card
        .child(el().h(6.0))
        .child(
            input_style(
                text_input(&s.password, regular(TEXT_BODY))
                    .key("login-password")
                    .label("Password")
                    .placeholder("Password", p.text_muted)
                    .autofocus()
                    .on_edit(|st: &mut State| &mut st.password)
                    .on_submit(app::login_attempt),
                p,
            )
            .w_full(),
        )
        .child(el().h(14.0))
        .child(
            button(p, "login-submit", if s.login_busy { "Signing in…" } else { "Sign in" }, BtnKind::Primary, Some(ICON_LOCK))
                .w_full()
                .h(44.0)
                .disabled(s.login_busy)
                .on_press(app::login_attempt),
        )
        .child(el().h(12.0))
        .child(body("The password stays on the Pi.", TEXT_META, p.text_secondary).wrap());

    stage(p, w, h, card, s.theme)
}
