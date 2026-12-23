//! Overview: a quiet metric row, then one status list.

use rune::{Color, El, col, el, row};

use super::PageOut;
use crate::app::{self, Page, Phase, State};
use crate::theme::*;
use crate::ui::*;

pub fn format_os(name: &str, version: &str) -> String {
    if name.is_empty() {
        return if version.is_empty() { "—".to_string() } else { version.to_string() };
    }
    if version.is_empty() || name.contains(version) {
        name.to_string()
    } else {
        format!("{name} {version}")
    }
}

fn metric(p: &Palette, narrow: bool, label: &str, value: String, frac: f32, bar: Color) -> El {
    col()
        .grow(1.0)
        .flex_basis(if narrow { 130.0 } else { 0.0 })
        .min_w(120.0)
        .gap(6.0)
        .child(body(label.to_string(), TEXT_META, p.text_secondary))
        .child(strong(value, TEXT_LARGE, p.text).w_full().wrap())
        .child(
            el().w_full().h(3.0).radius(1.5).fill(p.divider).a11y_hidden()
                .child(el().h(3.0).radius(1.5).w_frac(frac.clamp(0.02, 1.0)).fill(bar)),
        )
}

fn link_row(p: &Palette, key: &str, label: &str, value: String, page: Page, last: bool) -> El {
    let mut r = row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .hit()
        .w_full()
        .min_h(46.0)
        .py(11.0)
        .items_center()
        .justify_between()
        .gap(16.0)
        .hover_fill(p.row_hover)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| app::nav(s, page, tx))
        .child(body(label.to_string(), TEXT_BODY, p.text))
        .child(
            row().items_center().gap(8.0)
                .child(txt(value, TEXT_BODY, 400.0, p.text_secondary).shrink().truncate())
                .child(icon(ICON_CHEVRON_RIGHT, 10.0, p.text_muted)),
        );
    if !last {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    r
}

fn status_plain(p: &Palette, label: &str, dot_color: Color, value: &str, value_color: Color, last: bool) -> El {
    let mut r = row()
        .w_full()
        .min_h(46.0)
        .py(11.0)
        .items_center()
        .justify_between()
        .gap(16.0)
        .child(body(label.to_string(), TEXT_BODY, p.text))
        .child(status_value(p, dot_color, value, value_color));
    if !last {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    r
}

pub fn view(s: &State, p: &Palette, _w: f32, _h: f32, narrow: bool) -> PageOut {
    let mut page = col().w_full().child(page_header(p, "Overview", narrow));

    let Some(o) = s.overview.data.as_ref() else {
        let panel = if s.overview.phase == Phase::Error {
            state_panel(p, ICON_WARN, "Could not load the overview", &s.overview.error, Some(button(p, "overview-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_overview)), narrow)
        } else {
            state_panel(p, ICON_GAUGE, "Reading the Pi", "Fetching the latest status from nyx-server.", None, narrow)
        };
        return PageOut::body(page.child(panel));
    };

    let sys = &o.system;
    let temp_high = sys.temperature_c.unwrap_or(0.0) >= 75.0;
    let temp_warn = sys.temperature_c.unwrap_or(0.0) >= 65.0;
    let temp_bar = if temp_high { p.danger_dot } else if temp_warn { p.warn_dot } else { p.accent_top };
    let metrics = glass(p, 16.0).w_full().padding(18.0).child(row().w_full().gap(20.0).flex_wrap()
        .child(metric(p, narrow, "CPU", format!("{}%", num(sys.cpu_percent, 1)), (sys.cpu_percent / 100.0) as f32, p.accent_top))
        .child(metric(p, narrow, "Temperature", format_temp(sys.temperature_c), (sys.temperature_c.unwrap_or(0.0) / 100.0) as f32, temp_bar))
        .child(metric(p, narrow, "Memory", format!("{}%", num(sys.ram_percent, 0)), (sys.ram_percent / 100.0) as f32, p.accent_top))
        .child(metric(p, narrow, "Storage", format!("{}%", num(sys.disk_percent, 0)), (sys.disk_percent / 100.0) as f32, p.accent_top)));
    page = page.child(metrics);

    let refresh = button(p, "overview-refresh", "Refresh", BtnKind::SmallGhost, Some(ICON_REFRESH)).on_press(app::retry_overview);
    page = page.child(section_label(p, "Status", Some(refresh)));

    let net = &o.network;
    let net_value = if net.connected {
        if net.ipv4.is_empty() { net.ssid.clone() } else { format!("{} · {}", net.ssid, net.ipv4) }
    } else {
        "Not connected".to_string()
    };
    let bt = &o.bluetooth;
    let bt_value = if !bt.powered {
        "Off".to_string()
    } else if bt.connected_count > 0 {
        format!("{} connected", bt.connected_count)
    } else if bt.paired_count > 0 {
        format!("{} paired", bt.paired_count)
    } else {
        "No devices".to_string()
    };
    let (rec_dot, rec_text, rec_color) = if o.recovery.active {
        (p.ok_dot, format!("Active · {}", o.recovery.ssid), p.ok_text)
    } else if o.recovery.ready {
        (p.ok_dot, format!("Ready · {}", o.recovery.ssid), p.text_secondary)
    } else {
        (p.neutral_dot, "Not set up".to_string(), p.text_secondary)
    };
    page = page.child(panel(p, vec![
        link_row(p, "overview-network", "Network", net_value, Page::Network, false),
        link_row(p, "overview-bluetooth", "Bluetooth", bt_value, Page::Bluetooth, false),
        status_plain(p, "SSH", if o.services.ssh { p.ok_dot } else { p.neutral_dot }, if o.services.ssh { "Running" } else { "Stopped" }, if o.services.ssh { p.ok_text } else { p.text_secondary }, false),
        status_plain(p, "Manager", if o.services.manager { p.ok_dot } else { p.neutral_dot }, if o.services.manager { "Running" } else { "Stopped" }, if o.services.manager { p.ok_text } else { p.text_secondary }, false),
        status_plain(p, "Recovery hotspot", rec_dot, &rec_text, rec_color, true),
    ]));

    PageOut::body(page)
}
