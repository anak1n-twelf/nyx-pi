//! Overview: health at a glance, then links into the other pages.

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

fn stat_card(p: &Palette, narrow: bool, glyph: &str, tone: Tone, label: &str, value: String, sub: String, frac: f32, bar: Color) -> El {
    glass(p, 20.0)
        .grow(1.0)
        .flex_basis(if narrow { 148.0 } else { 200.0 })
        .min_w(if narrow { 148.0 } else { 200.0 })
        .padding(16.0)
        .child(
            row().w_full().items_center().gap(9.0)
                .child(icon_tile(glyph, tone, p, 32.0))
                .child(body(label.to_string(), 12.0, p.text_secondary)),
        )
        .child(el().h(12.0))
        .child(strong(value.clone(), if narrow { if value.len() > 9 { 15.5 } else { 19.0 } } else if value.len() > 12 { 19.0 } else { 22.0 }, p.text).w_full().wrap())
        .child(el().h(4.0))
        .child(body(sub, 11.5, p.text_secondary).wrap())
        .child(el().h(10.0))
        .child(
            el().w_full().h(6.0).radius(3.0).fill(p.neutral_soft).a11y_hidden()
                .child(el().h(6.0).radius(3.0).w_frac(frac.clamp(0.04, 1.0)).fill(bar)),
        )
}

fn summary_card(p: &Palette, narrow: bool, glyph: &str, tone: Tone, title: &str, headline: String, sub: String, action_label: &str, page: Page) -> El {
    glass(p, 22.0)
        .grow(1.0)
        .flex_basis(if narrow { 280.0 } else { 300.0 })
        .min_w(if narrow { 260.0 } else { 300.0 })
        .padding(18.0)
        .child(
            row().w_full().items_center().gap(11.0)
                .child(icon_tile(glyph, tone, p, 38.0))
                .child(strong(title.to_string(), 14.5, p.text))
                .child(el().grow(1.0))
                .child(icon(ICON_CHEVRON_RIGHT, 12.0, p.text_secondary)),
        )
        .child(el().h(14.0))
        .child(strong(headline, 18.0, p.text).wrap())
        .child(el().h(4.0))
        .child(body(sub, 12.0, p.text_secondary).wrap())
        .child(el().h(14.0))
        .child(
            row().items_center()
                .child(button(p, &format!("open-{}", page.key()), action_label, BtnKind::Ghost, Some(ICON_CHEVRON_RIGHT)).ml(-11.0).on_press(move |s: &mut State, tx: &mut rune::Tx| app::nav(s, page, tx))),
        )
}

pub fn view(s: &State, p: &Palette, _w: f32, _h: f32, narrow: bool) -> PageOut {
    let data = s.overview.data.as_ref();
    let eyebrow = data.map(|o| o.device.display_name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Nyx-Pi".to_string());
    let lede = data.map(|o| format!("{} · Uptime {}", o.device.model, o.device.uptime)).unwrap_or_else(|| "Status of this Raspberry Pi.".to_string());
    let mut page = col().w_full().child(page_header(p, &eyebrow, "Overview", Some(lede), narrow));

    let Some(o) = data else {
        let panel = if s.overview.phase == Phase::Error {
            state_panel(p, ICON_WARN, Tone::Orange, "Could not load the overview", &s.overview.error, Some(button(p, "overview-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_overview)), narrow)
        } else {
            state_panel(p, ICON_GAUGE, Tone::Blue, "Reading the Pi", "Fetching the latest status from nyx-server.", None, narrow)
        };
        return PageOut::body(page.child(panel));
    };

    let refresh = button(p, "overview-refresh", "Refresh", BtnKind::SmallGhost, Some(ICON_REFRESH)).on_press(app::retry_overview);
    page = page.child(section_label(p, "At a glance", Some(refresh), narrow));

    let sys = &o.system;
    let temp_high = sys.temperature_c.unwrap_or(0.0) >= 75.0;
    let temp_warn = sys.temperature_c.unwrap_or(0.0) >= 65.0;
    let temp_sub = if temp_high { "Running hot · throttle risk" } else if temp_warn { "Warm" } else { "CPU temperature" };
    let temp_bar = if temp_high { p.danger_dot } else if temp_warn { p.warn_dot } else { p.ok_dot };
    let mem_frac = (sys.ram_percent / 100.0) as f32;
    let disk_frac = (sys.disk_percent / 100.0) as f32;
    let stats = row().w_full().gap(12.0).flex_wrap()
        .child(stat_card(p, narrow, ICON_GAUGE, Tone::Blue, "CPU", format!("{}%", num(sys.cpu_percent, 1)), format!("Load average {}", num(sys.load, 2)), (sys.cpu_percent / 100.0) as f32, p.accent_top))
        .child(stat_card(p, narrow, ICON_THERMO, Tone::Orange, "Temperature", format_temp(sys.temperature_c), temp_sub.to_string(), (sys.temperature_c.unwrap_or(0.0) / 100.0) as f32, temp_bar))
        .child(stat_card(p, narrow, ICON_SERVER, Tone::Indigo, "Memory", format!("{} / {} GB", num(sys.ram_used_gb, 1), num(sys.ram_total_gb, 1)), format!("{}% in use", num(sys.ram_percent, 0)), mem_frac, p.accent_top))
        .child(stat_card(p, narrow, ICON_HDD, Tone::Teal, "Storage", format!("{} / {} GB", num(sys.disk_used_gb, 1), num(sys.disk_total_gb, 1)), format!("{}% in use", num(sys.disk_percent, 0)), disk_frac, p.accent_top));
    page = page.child(stats);

    // Connections
    page = page.child(section_label(p, "Connections", None, narrow));
    let net = &o.network;
    let (net_head, net_sub) = if net.connected {
        (net.ssid.clone(), format!("{} · {} · {}", net.ipv4, net.interface, opt_f64(net.signal_percent, "% signal")))
    } else {
        ("Not connected".to_string(), "This Pi is offline. Join a Wi-Fi network from the Network page.".to_string())
    };
    let bt = &o.bluetooth;
    let (bt_head, bt_sub) = if !bt.powered {
        ("Bluetooth is off".to_string(), "Turn it on from the Bluetooth page.".to_string())
    } else if bt.connected_count > 0 {
        let names = if bt.connected_names.is_empty() { String::new() } else { format!(": {}", bt.connected_names.join(", ")) };
        (format!("{} connected{}", bt.connected_count, names), format!("{} paired in total", bt.paired_count))
    } else {
        ("No devices connected".to_string(), format!("{} paired. Connect or pair a device from the Bluetooth page.", bt.paired_count))
    };
    let cards = row().w_full().gap(12.0).flex_wrap()
        .child(summary_card(p, narrow, ICON_WIFI, Tone::Teal, "Network", net_head, net_sub, "Open network", Page::Network))
        .child(summary_card(p, narrow, ICON_BLUETOOTH, Tone::Indigo, "Bluetooth", bt_head, bt_sub, "Open Bluetooth", Page::Bluetooth));
    page = page.child(cards);

    // Services
    page = page.child(section_label(p, "Services", None, narrow));
    let ok_or_bad = |on: bool| if on { (p.ok_dot, "Running", p.ok_text) } else { (p.danger_dot, "Stopped", p.danger_text) };
    let (ssh_dot, ssh_txt, ssh_col) = ok_or_bad(o.services.ssh);
    let (mgr_dot, mgr_txt, mgr_col) = ok_or_bad(o.services.manager);
    let (rec_dot, rec_txt, rec_col) = if o.recovery.active {
        (p.ok_dot, format!("Active · {} at {}", o.recovery.ssid, o.recovery.ip), p.ok_text)
    } else if o.recovery.ready {
        (p.ok_dot, format!("Ready · hotspot {}", o.recovery.ssid), p.ok_text)
    } else {
        (p.danger_dot, "Not ready".to_string(), p.danger_text)
    };
    page = page.child(panel(p, vec![
        status_row(p, narrow, "SSH", ssh_dot, ssh_txt, ssh_col, false),
        status_row(p, narrow, "Manager", mgr_dot, mgr_txt, mgr_col, false),
        detail_row(p, narrow, "Recovery hotspot", status_value(p, rec_dot, &rec_txt, rec_col), true),
    ]));

    // Device
    page = page.child(section_label(p, "Device", None, narrow));
    let os_name = format_os(&sys.name, &sys.version);
    page = page.child(panel(p, vec![
        kv_row(p, narrow, "Hostname", if o.device.hostname.is_empty() { "—" } else { &o.device.hostname }, false),
        kv_row(p, narrow, "Model", if o.device.model.is_empty() { "—" } else { &o.device.model }, false),
        kv_row(p, narrow, "System", &os_name, false),
        kv_row(p, narrow, "Kernel", if sys.kernel.is_empty() { "—" } else { &sys.kernel }, false),
        kv_row(p, narrow, "Uptime", if o.device.uptime.is_empty() { "—" } else { &o.device.uptime }, true),
    ]));

    page = page.child(col().w_full().pt(14.0).px(4.0).child(body("Refreshes every 5 seconds while this page is visible.", 11.0, p.text_secondary).w_full().wrap()));
    PageOut::body(page)
}
