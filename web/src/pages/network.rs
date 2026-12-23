//! Network: Wi-Fi status, the useful details, a scan list and the join dialog.

use rune::{El, Tx, col, el, row, text_input};

use super::{dialog_shell, modal_layer, PageOut};
use crate::api::WifiNetwork;
use crate::app::{self, Phase, State};
use crate::theme::*;
use crate::ui::*;

fn network_row(p: &Palette, narrow: bool, n: &WifiNetwork, last: bool) -> El {
    let mut name_row = row().w_full().items_center().gap(7.0);
    name_row = name_row
        .child(strong(n.ssid.clone(), TEXT_BODY, p.text).truncate())
        .child(if n.active {
            status_value(p, p.ok_dot, "Connected", p.text_secondary)
        } else if n.saved {
            txt("Saved", TEXT_META, 400.0, p.text_muted)
        } else {
            el()
        });
    let meta = row().items_center().gap(7.0).flex_wrap()
        .child(body(format!("{} · {}%", n.security, n.signal), TEXT_META, p.text_secondary));

    let mut row_body = if narrow {
        col().w_full().py(11.0).gap(7.0).items_start()
            .child(col().w_full().gap(3.0).items_start().child(name_row).child(meta))
    } else {
        row().w_full().min_h(52.0).py(10.0).gap(12.0).items_center()
            .child(col().grow(1.0).min_w(0.0).gap(3.0).items_start().child(name_row).child(meta))
    };
    if !n.active {
        let net = n.clone();
        let key = format!("join-{}", n.ssid);
        let join = button(p, &key, "Join", BtnKind::SmallSecondary, None)
            .on_press(move |s: &mut State, tx: &mut Tx| app::open_wifi(s, net.clone(), tx));
        row_body = if narrow { row_body.child(row().w_full().justify_end().child(join)) } else { row_body.child(join) };
    }
    if !last {
        row_body = row_body.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    row_body
}

fn wifi_dismiss(s: &mut State) {
    if s.wifi_busy {
        return;
    }
    s.wifi_dialog = false;
    s.wifi_error = None;
    s.wifi_target = None;
    s.wifi_password = rune::TextEdit::default().secure();
}

fn wifi_dialog(p: &Palette, s: &State, narrow: bool, w: f32) -> El {
    let Some(t) = &s.wifi_target else { return el() };
    let protected = !app::is_open_security(&t.security);
    let current = s.network.data.as_ref().map(|n| n.ssid.clone()).filter(|x| !x.is_empty());
    let card = dialog_shell(p, "wifi-dialog", "Join Wi-Fi")
        .w(if narrow { w - 24.0 } else { 400.0 })
        .max_w((w - 24.0).max(240.0));

    let head = row().w_full().items_center().gap(8.0)
        .child(col().grow(1.0).min_w(0.0).gap(2.0).items_start()
            .child(strong("Join Wi-Fi", TEXT_TITLE, p.text))
            .child(body(t.ssid.clone(), TEXT_BODY, p.text_secondary).truncate()))
        .child(icon_button(p, "wifi-close", ICON_CLOSE, "Close", 32.0).on_press(|st: &mut State, tx: &mut Tx| app::close_wifi(st, tx)));

    let mut card = card.child(head).child(el().h(14.0));
    if let Some(cur) = current {
        if cur != t.ssid {
            card = card.child(body(format!("The Pi will leave {cur} and join {}.", t.ssid), TEXT_BODY, p.text_secondary).wrap()).child(el().h(10.0));
        }
    }
    card = card
        .child(banner(p, BannerKind::Warn, "Changing the network can cut this connection. If the Pi's address changes, reconnect to it at the new address."))
        .child(el().h(12.0));

    card = card
        .child(kv_row(p, narrow, "Security", &t.security, false))
        .child(kv_row(p, narrow, "Signal", &format!("{}%", t.signal), true))
        .child(el().h(14.0));

    if protected {
        card = card
            .child(field_label(p, "Password"))
            .child(el().h(6.0))
            .child(
                input_style(
                    text_input(&s.wifi_password, regular(TEXT_BODY))
                        .key("wifi-password")
                        .label("Network password")
                        .placeholder("Network password", p.text_muted)
                        .autofocus()
                        .on_edit(|st: &mut State| &mut st.wifi_password)
                        .on_submit(app::wifi_connect),
                    p,
                )
                .w_full(),
            );
        if t.saved {
            card = card.child(el().h(8.0)).child(body("Saved on this Pi before. Enter the password again to join.", TEXT_META, p.text_secondary).wrap());
        }
    } else {
        card = card.child(banner(p, BannerKind::Info, "This network is open. Its traffic is not encrypted."));
    }

    if let Some(err) = &s.wifi_error {
        card = card.child(el().h(12.0)).child(banner(p, BannerKind::Danger, err));
    }

    let actions = row().w_full().items_center().justify_end().gap(8.0).flex_wrap()
        .child(button(p, "wifi-cancel", "Cancel", BtnKind::Secondary, None).disabled(s.wifi_busy).on_press(|st: &mut State, tx: &mut Tx| app::close_wifi(st, tx)))
        .child(
            button(p, "wifi-submit", if s.wifi_busy { "Joining…" } else { "Join network" }, BtnKind::Primary, Some(ICON_CHECK))
                .disabled(s.wifi_busy)
                .on_press(app::wifi_connect),
        );
    card.child(el().h(18.0)).child(actions)
}

pub fn view(s: &State, p: &Palette, w: f32, _h: f32, narrow: bool) -> PageOut {
    let mut page = col().w_full().child(page_header(p, "Network", narrow));

    if let Some(ssid) = &s.wifi_notice {
        page = page.child(banner(p, BannerKind::Info, &format!("Joining {ssid}. The connection may drop for a moment while the Pi switches networks."))).child(el().h(12.0));
    }

    match &s.network.data {
        None => {
            let panel = if s.network.phase == Phase::Error {
                state_panel(p, ICON_WARN, "Could not load the network", &s.network.error, Some(button(p, "network-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_network)), narrow)
            } else {
                state_panel(p, ICON_WIFI, "Checking the network", "Reading the Wi-Fi status from the Pi.", None, narrow)
            };
            page = page.child(panel);
        }
        Some(n) => {
            let connected = n.connected;
            let head = row().w_full().items_center().gap(10.0)
                .child(strong(if connected && !n.ssid.is_empty() { n.ssid.clone() } else { "Not connected".to_string() }, TEXT_LARGE, p.text).wrap())
                .child(el().grow(1.0))
                .child(status_value(p, if connected { p.ok_dot } else { p.neutral_dot }, if connected { "Connected" } else { "Offline" }, p.text_secondary));
            page = page.child(head).child(el().h(10.0));
            let dash = |v: &str| if v.is_empty() { "—".to_string() } else { v.to_string() };
            let sig = match (n.signal_dbm, n.signal_percent) {
                (Some(dbm), Some(pct)) => format!("{} dBm · {}%", num(dbm, 0), num(pct, 0)),
                (Some(dbm), None) => format!("{} dBm", num(dbm, 0)),
                (None, Some(pct)) => format!("{}%", num(pct, 0)),
                _ => "—".to_string(),
            };
            page = page.child(panel(p, vec![
                kv_row(p, narrow, "Address", &dash(&n.ipv4), false),
                kv_row(p, narrow, "Gateway", &dash(&n.gateway), false),
                kv_row(p, narrow, "DNS", &dash(&n.dns), false),
                kv_row(p, narrow, "Signal", &sig, false),
                kv_row(p, narrow, "MAC", &dash(&n.mac), true),
            ]));
        }
    }

    let scan_btn = if s.scan_busy {
        button_disabled(p, "network-scan", "Scanning…", Some(ICON_SEARCH))
    } else {
        button(p, "network-scan", "Scan", BtnKind::SmallSecondary, Some(ICON_SEARCH)).on_press(app::scan_networks)
    };
    let refresh_btn = button(p, "network-refresh", "Refresh status", BtnKind::SmallGhost, Some(ICON_REFRESH)).on_press(app::refresh_network);
    let actions = row().items_center().gap(4.0).child(refresh_btn).child(scan_btn);
    page = page.child(section_label(p, "Nearby networks", Some(actions)));

    let list_panel: El = if s.scan_busy {
        state_panel(p, ICON_SEARCH, "Scanning…", "Looking for Wi-Fi networks in range. This can take around ten seconds.", None, narrow)
    } else if let Some(err) = &s.scan_error {
        state_panel(p, ICON_WARN, "Scan failed", err, Some(button(p, "scan-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::scan_networks)), narrow)
    } else {
        match &s.scan {
            None => state_panel(p, ICON_SEARCH, "No scan yet", "Scan to see the Wi-Fi networks in range of the Pi.", None, narrow),
            Some(list) if list.is_empty() => state_panel(p, ICON_WIFI, "No networks found", "No Wi-Fi networks are in range. Move the Pi closer to the router, then scan again.", None, narrow),
            Some(list) => {
                let n = list.len();
                let mut rows = Vec::with_capacity(n);
                for (i, net) in list.iter().enumerate() {
                    rows.push(network_row(p, narrow, net, i + 1 == n));
                }
                panel(p, rows).key("network-list")
            }
        }
    };
    page = page.child(list_panel);

    let overlay = if s.wifi_dialog && s.wifi_target.is_some() {
        Some(modal_layer(p, wifi_dialog(p, s, narrow, w), wifi_dismiss))
    } else {
        None
    };
    PageOut { body: page, overlay }
}
