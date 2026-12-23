//! Bluetooth: adapter status, scan, and pair/connect/disconnect/forget actions.

use rune::{El, Tx, col, el, row};

use super::{dialog_shell, modal_layer, PageOut};
use crate::api::BtDevice;
use crate::app::{self, Phase, State};
use crate::theme::*;
use crate::ui::*;

fn mac_key(mac: &str) -> String {
    mac.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

fn pending_label(action: &str) -> &'static str {
    match action {
        "pair" => "Pairing…",
        "connect" => "Connecting…",
        "disconnect" => "Disconnecting…",
        _ => "Forgetting…",
    }
}

fn forget_dismiss(s: &mut State) {
    s.bt_forget_target = None;
}

fn forget_dialog(p: &Palette, s: &State, narrow: bool, w: f32) -> El {
    let Some(d) = &s.bt_forget_target else { return el() };
    let name = if d.name.is_empty() { d.mac.clone() } else { d.name.clone() };
    let mut card = dialog_shell(p, "forget-dialog", "Forget this Bluetooth device?")
        .w(if narrow { w - 24.0 } else { 400.0 })
        .max_w((w - 24.0).max(240.0))
        .child(strong("Forget this Bluetooth device?", TEXT_TITLE, p.text).wrap())
        .child(el().h(6.0))
        .child(body(format!("{name} · {}", d.mac), TEXT_BODY, p.text_secondary).wrap())
        .child(el().h(14.0))
        .child(body(format!("The Pi will remove {name} from its paired devices. To use it again, pair it from scratch."), TEXT_BODY, p.text_secondary).wrap());
    if d.connected {
        card = card.child(el().h(12.0)).child(banner(p, BannerKind::Warn, "This device is connected. Forgetting it will disconnect it first."));
    }
    card = card
        .child(el().h(18.0))
        .child(
            row().w_full().items_center().justify_end().gap(8.0)
                .child(button(p, "forget-cancel", "Cancel", BtnKind::Secondary, None).on_press(app::bt_close_forget))
                .child(button(p, "forget-confirm", "Forget device", BtnKind::Danger, Some(ICON_CLOSE)).on_press(app::bt_confirm_forget)),
        );
    card
}

fn action_buttons(p: &Palette, s: &State, d: &BtDevice, k: &str) -> El {
    let busy_other = s.bt_action.is_some() || s.bt_scanning;
    let mut actions = row().items_center().gap(6.0).flex_wrap();
    if let Some((mac, action)) = &s.bt_action {
        if mac == &d.mac {
            return row().items_center().gap(7.0)
                .child(dot(p.neutral_dot))
                .child(txt(pending_label(action), TEXT_META, 400.0, p.text_secondary));
        }
    }
    let mac = d.mac.clone();
    if d.connected {
        let m = mac.clone();
        actions = actions
            .child(button(p, &format!("bt-disconnect-{k}"), "Disconnect", BtnKind::SmallSecondary, None).disabled(busy_other).on_press(move |st: &mut State, tx: &mut Tx| app::bt_disconnect(st, m.clone(), tx)))
            .child(button(p, &format!("bt-forget-{k}"), "Forget", BtnKind::SmallDangerGhost, None).disabled(busy_other).on_press({
                let dev = d.clone();
                move |st: &mut State, tx: &mut Tx| app::bt_ask_forget(st, dev.clone(), tx)
            }));
    } else if d.paired {
        let m = mac.clone();
        actions = actions
            .child(button(p, &format!("bt-connect-{k}"), "Connect", BtnKind::SmallSecondary, None).disabled(busy_other).on_press(move |st: &mut State, tx: &mut Tx| app::bt_connect(st, m.clone(), tx)))
            .child(button(p, &format!("bt-forget-{k}"), "Forget", BtnKind::SmallDangerGhost, None).disabled(busy_other).on_press({
                let dev = d.clone();
                move |st: &mut State, tx: &mut Tx| app::bt_ask_forget(st, dev.clone(), tx)
            }));
    } else {
        actions = actions
            .child(button(p, &format!("bt-pair-{k}"), "Pair", BtnKind::SmallSecondary, Some(ICON_PLUS)).disabled(busy_other).on_press(move |st: &mut State, tx: &mut Tx| app::bt_pair(st, mac.clone(), tx)));
    }
    actions
}

fn device_row(p: &Palette, s: &State, narrow: bool, d: &BtDevice, last: bool) -> El {
    let name = if d.name.is_empty() { d.mac.clone() } else { d.name.clone() };
    let k = mac_key(&d.mac);
    let state = if d.connected {
        ("Connected", p.ok_dot, p.ok_text)
    } else if d.paired {
        ("Paired", p.neutral_dot, p.text_secondary)
    } else {
        ("Available", p.neutral_dot, p.text_secondary)
    };
    let ident = col().grow(1.0).min_w(0.0).gap(3.0).items_start()
        .child(row().w_full().items_center().gap(8.0).flex_wrap()
            .child(strong(name, TEXT_BODY, p.text))
            .child(status_value(p, state.1, state.0, state.2)))
        .child(body(format!("{} · {}", d.mac, if d.trusted { "Trusted" } else { "Not trusted" }), TEXT_META, p.text_secondary).wrap());
    let actions = action_buttons(p, s, d, &k);

    let mut r = if narrow {
        col().w_full().py(11.0).gap(8.0).items_start()
            .child(ident)
            .child(row().w_full().justify_end().child(actions))
    } else {
        row().w_full().min_h(56.0).py(10.0).gap(12.0).items_center()
            .child(ident)
            .child(actions)
    };
    if !last {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    r
}

pub fn view(s: &State, p: &Palette, w: f32, _h: f32, narrow: bool) -> PageOut {
    let mut page = col().w_full().child(page_header(p, "Bluetooth", narrow));

    let data = s.bt.data.as_ref();
    match data {
        None => {
            let panel = if s.bt_scanning {
                state_panel(p, ICON_SEARCH, "Scanning for devices…", "Looking for Bluetooth devices in range. This can take about ten seconds.", None, narrow)
            } else if s.bt.phase == Phase::Error {
                state_panel(p, ICON_WARN, "Could not load Bluetooth", &s.bt.error, Some(button(p, "bt-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_bt)), narrow)
            } else {
                state_panel(p, ICON_BLUETOOTH, "Checking Bluetooth", "Reading the adapter status from the Pi.", None, narrow)
            };
            page = page.child(panel);
        }
        Some(status) => {
            let (headline, state_dot, state_text) = if !status.powered {
                ("Bluetooth is off".to_string(), p.neutral_dot, "Off".to_string())
            } else if status.devices.is_empty() {
                ("Bluetooth is on".to_string(), p.ok_dot, "No devices".to_string())
            } else {
                let dot = if status.discoverable { p.ok_dot } else { p.neutral_dot };
                (format!("Bluetooth is on · {} {}", status.devices.len(), if status.devices.len() == 1 { "device" } else { "devices" }), dot, if status.discoverable { "Discoverable".to_string() } else { "Not discoverable".to_string() })
            };
            page = page.child(
                row().w_full().items_center().justify_between().gap(8.0).flex_wrap()
                    .child(strong(headline, if narrow { TEXT_TITLE } else { TEXT_LARGE }, p.text))
                    .child(status_value(p, state_dot, &state_text, p.text_secondary)),
            );

            if let Some(err) = &s.bt_error {
                page = page.child(el().h(12.0)).child(banner(p, BannerKind::Danger, err));
            } else if let Some(notice) = &s.bt_notice {
                page = page.child(el().h(12.0)).child(banner(p, BannerKind::Info, notice));
            }

            let scan_disabled = s.bt_scanning || s.bt_action.is_some() || !status.powered;
            let scan_btn = if s.bt_scanning {
                button_disabled(p, "bt-scan", "Scanning…", Some(ICON_SEARCH))
            } else {
                button(p, "bt-scan", "Scan", BtnKind::SmallSecondary, Some(ICON_SEARCH)).disabled(scan_disabled).on_press(app::bt_scan)
            };
            let refresh_btn = if s.bt_scanning {
                button_disabled(p, "bt-refresh", "Refresh", Some(ICON_REFRESH))
            } else {
                button(p, "bt-refresh", "Refresh", BtnKind::SmallGhost, Some(ICON_REFRESH)).on_press(app::refresh_bt)
            };
            let actions = row().items_center().gap(4.0).child(refresh_btn).child(scan_btn);
            page = page.child(section_label(p, "Devices", Some(actions)));

            if let Some(err) = &s.bt_scan_error {
                page = page.child(banner(p, BannerKind::Danger, err)).child(el().h(10.0));
            }

            if status.devices.is_empty() {
                let panel = if s.bt_scanning {
                    state_panel(p, ICON_SEARCH, "Scanning…", "Looking for Bluetooth devices in range. Put your device in pairing mode and wait.", None, narrow)
                } else {
                    state_panel(p, ICON_BLUETOOTH, "No devices yet", if status.powered { "Put the device in pairing mode, then scan for nearby devices." } else { "Turn Bluetooth on, then scan for nearby devices." }, None, narrow)
                };
                page = page.child(panel);
            } else {
                let mut list: Vec<BtDevice> = status.devices.clone();
                list.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.paired.cmp(&a.paired)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
                let n = list.len();
                let rows: Vec<El> = list.iter().enumerate().map(|(i, d)| device_row(p, s, narrow, d, i + 1 == n)).collect();
                page = page.child(panel(p, rows));
                if s.bt_scanning {
                    page = page.child(el().h(10.0)).child(state_panel(p, ICON_SEARCH, "Scanning…", "New devices appear here when the scan finishes.", None, narrow));
                }
            }
        }
    }

    let overlay = if s.bt_forget_target.is_some() {
        Some(modal_layer(p, forget_dialog(p, s, narrow, w), forget_dismiss))
    } else {
        None
    };
    PageOut { body: page, overlay }
}
