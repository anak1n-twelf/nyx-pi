//! Login: password only. Shows the setup sentence while the Pi has no password yet.

use rune::{El, col, el, row, text, text_input};

use crate::app::{self, SessionPhase, State};
use crate::theme::*;
use crate::ui::*;

fn login_card(p: &Palette, narrow: bool, w: f32) -> El {
    glass_strong(p, 28.0)
        .key("login-card")
        .w(430.0)
        .max_w((w - 28.0).max(240.0))
        .padding(if narrow { 22.0 } else { 28.0 })
        .gap(0.0)
}

fn brand_block(p: &Palette) -> El {
    let logo = el()
        .size(46.0, 46.0)
        .radius(14.0)
        .center()
        .gradient(p.accent_top, p.accent_bottom)
        .shadow(6.0, 16.0, solid(0x000000).alpha(0.18))
        .a11y_hidden()
        .child(icon(ICON_PI, 23.0, solid(0xFFFFFF)));
    row()
        .items_center()
        .gap(12.0)
        .child(logo)
        .child(
            col().gap(2.0).items_start()
                .child(text("Nyx-Pi").font(font(22.0, 700.0).tracking(-0.5)).color(p.text))
                .child(body("Raspberry Pi manager", 12.0, p.text_secondary)),
        )
}

fn stage(p: &Palette, w: f32, h: f32, card: El, footer: &str) -> El {
    col()
        .key("login")
        .size(w, h)
        .center()
        .padding(14.0)
        .gap(14.0)
        .child(card)
        .child(body(footer.to_string(), 11.0, p.text_secondary))
}

/// Shown while the first `GET /api/session` is in flight.
pub fn checking_view(p: &Palette, w: f32, h: f32, _narrow: bool) -> El {
    let card = login_card(p, true, w).child(
        row()
            .items_center()
            .gap(12.0)
            .child(icon_tile(ICON_PI, Tone::Blue, p, 42.0))
            .child(
                col().gap(3.0).items_start()
                    .child(strong("Nyx-Pi", 18.0, p.text))
                    .child(body("Connecting to the Pi…", 12.5, p.text_secondary)),
            ),
    );
    stage(p, w, h, card, "Checking the session")
}

pub fn view(s: &State, p: &Palette, w: f32, h: f32, narrow: bool) -> El {
    let mut card = login_card(p, narrow, w).child(brand_block(p)).child(el().h(22.0));

    if s.session_phase == SessionPhase::Error {
        card = card
            .child(strong("Cannot reach the Pi", 16.0, p.text))
            .child(el().h(6.0))
            .child(body("The manager could not check your session.", 12.5, p.text_secondary).wrap())
            .child(el().h(12.0))
            .child(banner(p, BannerKind::Danger, &s.session_error))
            .child(el().h(16.0))
            .child(button(p, "session-retry", "Try again", BtnKind::Secondary, Some(ICON_REFRESH)).w_full().on_press(app::check_session));
        return stage(p, w, h, card, "Nyx-Pi manager");
    }

    if !s.configured {
        card = card
            .child(strong("No password set yet", 16.0, p.text))
            .child(el().h(10.0))
            .child(
                row()
                    .w_full()
                    .items_start()
                    .gap(10.0)
                    .padding(13.0)
                    .radius(14.0)
                    .fill(p.warn_soft)
                    .child(el().mt(1.0).child(icon(ICON_LOCK, 14.0, p.warn_text)))
                    .child(txt("no password set yet, run nyx-server --set-password on the Pi", 12.5, 700.0, p.warn_text).wrap().grow(1.0)),
            )
            .child(el().h(12.0))
            .child(body("Set a password on the Pi, then check again.", 12.5, p.text_secondary).wrap())
            .child(el().h(18.0))
            .child(button(p, "session-check-again", "Check again", BtnKind::Secondary, Some(ICON_REFRESH)).w_full().on_press(app::check_session));
        return stage(p, w, h, card, "Nyx-Pi manager");
    }

    card = card
        .child(strong("Sign in", 18.0, p.text))
        .child(el().h(4.0))
        .child(body("Enter the password to manage this Pi.", 12.5, p.text_secondary).wrap());
    if let Some(notice) = &s.login_notice {
        card = card.child(el().h(12.0)).child(banner(p, BannerKind::Info, notice));
    }
    if let Some(err) = &s.login_error {
        card = card.child(el().h(12.0)).child(banner(p, BannerKind::Danger, err));
    }
    card = card
        .child(el().h(14.0))
        .child(field_label(p, "Password"))
        .child(el().h(6.0))
        .child(
            input_style(
                text_input(&s.password, regular(14.0))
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
                .h(46.0)
                .disabled(s.login_busy)
                .on_press(app::login_attempt),
        )
        .child(el().h(12.0))
        .child(body("Use the password set with nyx-server --set-password. It stays on the Pi.", 11.0, p.text_secondary).wrap());

    stage(p, w, h, card, "Nyx-Pi manager")
}
