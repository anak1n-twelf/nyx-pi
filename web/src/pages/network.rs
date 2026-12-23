//! Network: Wi-Fi status, details, a scan list and the join dialog.

use rune::{El, col, el, row, text_input, Tx};

use super::{dialog_shell, modal_layer, PageOut};
use crate::api::WifiNetwork;
use crate::app::{self, Phase, State};
use crate::theme::*;
use crate::ui::*;

fn signal_tone(signal: u64) -> Tone {
    if signal >= 70 {
        Tone::Teal
    } else if signal >= 45 {
        Tone::Blue
    } else {
        Tone::Gray
    }
}

fn signal_text(n: &WifiNetwork) -> String {
    format!("{} · {}% signal", n.security, n.signal)
}

fn network_row(p: &Palette, narrow: bool, n: &WifiNetwork, last: bool) -> El {
    let meta = row().items_center().gap(7.0).flex_wrap()
        .child(body(signal_text(n), 11.5, p.text_secondary))
        .child(if n.active { badge(p, "Connected", BannerKind::Ok) } else { el() })
        .child(if n.saved && !n.active { badge(p, "Saved", BannerKind::Info) } else { el() });

    let mut name_row = row().w_full().items_center().gap(7.0);
    name_row = name_row.child(strong(n.ssid.clone(), 13.5, p.text).truncate()).child(if n.saved { icon(ICON_LOCK, 10.0, p.text_secondary) } else { el() });

    let tile = icon_tile(ICON_WIFI, signal_tone(n.signal), p, 34.0);
    let mut row_body = if narrow {
        col().w_full().px(14.0).py(12.0).gap(8.0).items_start()
            .child(row().w_full().items_center().gap(10.0).child(tile).child(col().grow(1.0).min_w(0.0).gap(3.0).items_start().child(name_row).child(meta)))
    } else {
        row().w_full().min_h(58.0).px(18.0).py(10.0).gap(12.0).items_center()
            .child(tile)
            .child(col().grow(1.0).min_w(0.0).gap(3.0).items_start().child(name_row).child(meta))
    };
    if !n.active {
        let net = n.clone();
        let key = format!("join-{}", n.ssid);
        let join = button(p, &key, "Join", BtnKind::SmallSoft, None).on_press(move |s: &mut State, tx: &mut Tx| app::open_wifi(s, net.clone(), tx));
        row_body = if narrow { row_body.child(row().w_full().justify_end().child(join)) } else { row_body.child(join) };
    }
    if narrow {
        if !last {
            row_body = row_body.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
        }
        row_body
    } else if last {
        row_body
    } else {
        row_body.border_sides([0.0, 0.0, 1.0, 0.0], p.divider)
    }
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
        .w(if narrow { w - 24.0 } else { 430.0 })
        .max_w((w - 24.0).max(240.0));

    let head = row().w_full().items_center().gap(11.0)
        .child(icon_tile(ICON_WIFI, Tone::Teal, p, 38.0))
        .child(col().grow(1.0).min_w(0.0).gap(2.0).items_start()
            .child(strong("Join Wi-Fi", 17.0, p.text))
            .child(body(t.ssid.clone(), 12.5, p.text_secondary).truncate()))
        .child(icon_button(p, "wifi-close", ICON_CLOSE, "Close", 34.0).on_press(|st: &mut State, tx: &mut Tx| app::close_wifi(st, tx)));

    let mut card = card.child(head).child(el().h(14.0));
    if let Some(cur) = current {
        if cur != t.ssid {
            card = card.child(body(format!("The Pi will leave {cur} and join {}.", t.ssid), 12.5, p.text_secondary).wrap()).child(el().h(10.0));
        }
    }
    card = card
        .child(banner(p, BannerKind::Warn, "Changing the network can cut this connection. If the Pi's address changes, reconnect to it at the new address."))
        .child(el().h(12.0));

    let details = panel(p, vec![
        kv_row(p, narrow, "Security", &t.security, false),
        kv_row(p, narrow, "Signal", &format!("{}%", t.signal), true),
    ]);
    card = card.child(details).child(el().h(14.0));

    if protected {
        card = card
            .child(field_label(p, "Password"))
            .child(el().h(6.0))
            .child(
                input_style(
                    text_input(&s.wifi_password, regular(14.0))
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
            card = card.child(el().h(8.0)).child(body("Saved on this Pi before. Enter the password again to join.", 11.5, p.text_secondary).wrap());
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
    let mut page = col().w_full().child(page_header(p, "Nyx-Pi", "Network", Some("Wi-Fi status, address details and nearby networks.".to_string()), narrow));

    if let Some(ssid) = &s.wifi_notice {
        page = page.child(banner(p, BannerKind::Info, &format!("Joining {ssid}. The connection may drop for a moment while the Pi switches networks."))).child(el().h(12.0));
    }

    // Status card
    match &s.network.data {
        None => {
            let panel = if s.network.phase == Phase::Error {
                state_panel(p, ICON_WARN, Tone::Orange, "Could not load the network", &s.network.error, Some(button(p, "network-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_network)), narrow)
            } else {
                state_panel(p, ICON_WIFI, Tone::Teal, "Checking the network", "Reading the Wi-Fi status from the Pi.", None, narrow)
            };
            page = page.child(panel);
        }
        Some(n) => {
            let status_badge = if n.connected { badge(p, "Connected", BannerKind::Ok) } else { badge(p, "Offline", BannerKind::Danger) };
            let head_core = row().items_center().gap(12.0)
                .child(icon_tile(ICON_WIFI, Tone::Teal, p, 44.0))
                .child(col().grow(1.0).min_w(0.0).gap(3.0).items_start()
                    .child(strong(if n.connected && !n.ssid.is_empty() { n.ssid.clone() } else { "Not connected".to_string() }, if narrow { 17.0 } else { 19.0 }, p.text).wrap())
                    .child(body(
                        if n.connected {
                            format!("{} · {} · {}", n.interface, n.ipv4, n.mac)
                        } else {
                            "This Pi has no Wi-Fi connection.".to_string()
                        },
                        12.0,
                        p.text_secondary,
                    ).wrap()));
            let status_head = if narrow {
                col().w_full().gap(10.0).items_start().child(head_core.w_full()).child(status_badge)
            } else {
                row().w_full().items_center().gap(12.0).child(head_core.grow(1.0).min_w(0.0)).child(status_badge)
            };
            page = page.child(glass(p, 22.0).w_full().padding(18.0).child(status_head));

            let sig = match (n.signal_dbm, n.signal_percent) {
                (Some(dbm), Some(pct)) => format!("{} dBm · {}%", num(dbm, 0), num(pct, 0)),
                (Some(dbm), None) => format!("{} dBm", num(dbm, 0)),
                (None, Some(pct)) => format!("{}%", num(pct, 0)),
                _ => "—".to_string(),
            };
            let freq = match (n.frequency_mhz, n.channel) {
                (Some(mhz), Some(ch)) => format!("{mhz} MHz · channel {ch}"),
                (Some(mhz), None) => format!("{mhz} MHz"),
                (None, Some(ch)) => format!("channel {ch}"),
                _ => "—".to_string(),
            };
            let dash = |v: &str| if v.is_empty() { "—".to_string() } else { v.to_string() };
            page = page.child(el().h(12.0)).child(panel(p, vec![
                detail_row(p, narrow, "Status", status_value(p, if n.connected { p.ok_dot } else { p.danger_dot }, if n.connected { "Connected" } else { "Not connected" }, if n.connected { p.ok_text } else { p.danger_text }), false),
                kv_row(p, narrow, "Network (SSID)", &dash(&n.ssid), false),
                kv_row(p, narrow, "Interface", &dash(&n.interface), false),
                kv_row(p, narrow, "IPv4 address", &dash(&n.ipv4), false),
                kv_row(p, narrow, "Gateway", &dash(&n.gateway), false),
                kv_row(p, narrow, "DNS", &dash(&n.dns), false),
                kv_row(p, narrow, "MAC address", &dash(&n.mac), false),
                kv_row(p, narrow, "Signal", &sig, false),
                kv_row(p, narrow, "Frequency", &freq, false),
                kv_row(p, narrow, "Bitrate", &dash(&n.bitrate), true),
            ]));
        }
    }

    // Nearby networks
    let scan_btn = if s.scan_busy {
        button_disabled(p, "network-scan", "Scanning…", Some(ICON_SEARCH))
    } else {
        button(p, "network-scan", "Scan", BtnKind::SmallSecondary, Some(ICON_SEARCH)).on_press(app::scan_networks)
    };
    let refresh_btn = button(p, "network-refresh", "Refresh status", BtnKind::SmallGhost, Some(ICON_REFRESH)).on_press(app::refresh_network);
    let actions = row().items_center().gap(4.0).child(refresh_btn).child(scan_btn);
    page = page.child(section_label(p, "Nearby networks", Some(actions), narrow));

    let list_panel: El = if s.scan_busy {
        state_panel(p, ICON_SEARCH, Tone::Teal, "Scanning…", "Looking for Wi-Fi networks in range. This can take around ten seconds.", None, narrow)
    } else if let Some(err) = &s.scan_error {
        state_panel(p, ICON_WARN, Tone::Orange, "Scan failed", err, Some(button(p, "scan-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::scan_networks)), narrow)
    } else {
        match &s.scan {
            None => state_panel(
                p,
                ICON_SEARCH,
                Tone::Teal,
                "No scan yet",
                "Scan to see the Wi-Fi networks in range of the Pi.",
                Some(button(p, "scan-start", "Scan networks", BtnKind::SmallSecondary, Some(ICON_SEARCH)).on_press(app::scan_networks)),
                narrow,
            ),
            Some(list) if list.is_empty() => state_panel(
                p,
                ICON_WIFI,
                Tone::Gray,
                "No networks found",
                "No Wi-Fi networks are in range. Move the Pi closer to the router, then scan again.",
                Some(button(p, "scan-again", "Scan again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::scan_networks)),
                narrow,
            ),
            Some(list) => {
                let n = list.len();
                let mut rows = Vec::with_capacity(n + 1);
                for (i, net) in list.iter().enumerate() {
                    rows.push(network_row(p, narrow, net, i + 1 == n));
                }
                panel(p, rows).key("network-list")
            }
        }
    };
    page = page.child(list_panel);
    page = page.child(col().w_full().pt(12.0).px(4.0).child(body("Signals move as doors and walls change. A scan takes a moment.", 11.0, p.text_secondary).w_full().wrap()));

    let overlay = if s.wifi_dialog && s.wifi_target.is_some() {
        Some(modal_layer(p, wifi_dialog(p, s, narrow, w), wifi_dismiss))
    } else {
        None
    };
    PageOut { body: page, overlay }
}
