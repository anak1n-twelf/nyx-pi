//! USB: attached devices and free ports.

use rune::{El, col, el, row};

use super::PageOut;
use crate::api::UsbInfo;
use crate::app::{self, Phase, State};
use crate::theme::*;
use crate::ui::*;

fn speed_text(mbps: u64) -> String {
    if mbps >= 1000 && mbps % 1000 == 0 {
        format!("{} Gbit/s", mbps / 1000)
    } else if mbps > 0 {
        format!("{mbps} Mbit/s")
    } else {
        "—".to_string()
    }
}

fn power_text(ma: u64) -> String {
    if ma > 0 { format!("{ma} mA") } else { "—".to_string() }
}

fn count_card(p: &Palette, narrow: bool, glyph: &str, tone: Tone, label: &str, value: String, sub: &str) -> El {
    glass(p, 20.0)
        .grow(1.0)
        .flex_basis(if narrow { 150.0 } else { 220.0 })
        .min_w(if narrow { 148.0 } else { 220.0 })
        .padding(16.0)
        .child(
            row().w_full().items_center().gap(9.0)
                .child(icon_tile(glyph, tone, p, 32.0))
                .child(body(label.to_string(), 12.0, p.text_secondary)),
        )
        .child(el().h(10.0))
        .child(strong(value, if narrow { 21.0 } else { 24.0 }, p.text))
        .child(el().h(3.0))
        .child(body(sub.to_string(), 11.5, p.text_secondary).wrap())
}

fn usb_row(p: &Palette, narrow: bool, d: &crate::api::UsbDevice, last: bool) -> El {
    let name = if d.name.is_empty() { format!("USB device {}", d.id) } else { d.name.clone() };
    let mut tags = row().items_center().gap(6.0).flex_wrap();
    if d.hub {
        tags = tags.child(badge(p, "Hub", BannerKind::Info));
    }
    if d.internal {
        tags = tags.child(badge(p, "Internal", BannerKind::Info));
    }
    let speed = speed_text(d.speed_mbps);
    let power = power_text(d.power_ma);
    let ident = col().grow(1.0).min_w(0.0).gap(4.0).items_start()
        .child(row().w_full().items_center().gap(7.0).flex_wrap().child(strong(name, 13.5, p.text)).child(tags))
        .child(body(format!("Port {} · {}", if d.port.is_empty() { "—" } else { &d.port }, if d.id.is_empty() { "no id" } else { &d.id }), 11.5, p.text_secondary).wrap());
    let tile = icon_tile(if d.hub { ICON_SITEMAP } else { ICON_USB }, if d.hub { Tone::Teal } else { Tone::Orange }, p, 36.0);
    let specs = col().items_end().gap(3.0)
        .child(strong(speed, 12.0, p.text))
        .child(body(format!("{power} · {}", if d.internal { "internal" } else { "external" }), 11.0, p.text_secondary));
    let mut r = if narrow {
        col().w_full().px(14.0).py(12.0).gap(8.0).items_start()
            .child(row().w_full().items_center().gap(10.0).child(tile).child(ident))
            .child(row().w_full().justify_end().child(specs))
    } else {
        row().w_full().min_h(62.0).px(18.0).py(10.0).gap(12.0).items_center()
            .child(tile)
            .child(ident)
            .child(specs)
    };
    if !last {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], p.divider);
    }
    r
}

fn content(p: &Palette, narrow: bool, info: &UsbInfo) -> El {
    let devices = info.devices.len();
    let ports_word = if info.free_ports == 1 { "port" } else { "ports" };
    let head = row().w_full().gap(12.0).flex_wrap()
        .child(count_card(p, narrow, ICON_USB, Tone::Orange, "Devices attached", format!("{devices}"), if devices == 1 { "One device on the bus" } else { "Devices on the USB bus" }))
        .child(count_card(p, narrow, ICON_PLUG, Tone::Green, "Free ports", format!("{}", info.free_ports), if info.free_ports == 1 { "One open port" } else { "Open ports for new devices" }));
    let mut page = col().w_full().child(head).child(section_label(p, "Devices", None, narrow));
    if info.devices.is_empty() {
        page = page.child(state_panel(
            p,
            ICON_USB,
            Tone::Orange,
            "No USB devices",
            &format!("Nothing is plugged in right now. {} {ports_word} free.", info.free_ports),
            None,
            narrow,
        ));
    } else {
        let n = info.devices.len();
        let rows: Vec<El> = info.devices.iter().enumerate().map(|(i, d)| usb_row(p, narrow, d, i + 1 == n)).collect();
        page = page.child(panel(p, rows));
    }
    page.child(col().w_full().pt(12.0).px(4.0).child(body("Port names follow the Linux USB bus, for example 1-2.1.", 11.0, p.text_secondary).w_full().wrap()))
}

fn usb_view_page(p: &Palette, narrow: bool, info: &UsbInfo) -> El {
    content(p, narrow, info)
}

pub fn view(s: &State, p: &Palette, _w: f32, _h: f32, narrow: bool) -> PageOut {
    let mut page = col().w_full().child(page_header(p, "Nyx-Pi", "USB", Some("Devices on the Pi's USB ports and how many ports are free.".to_string()), narrow));
    let refresh = button(p, "usb-refresh", "Refresh", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_usb);
    match &s.usb.data {
        None => {
            let panel = if s.usb.phase == Phase::Error {
                state_panel(p, ICON_WARN, Tone::Orange, "Could not load USB devices", &s.usb.error, Some(button(p, "usb-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_usb)), narrow)
            } else {
                state_panel(p, ICON_USB, Tone::Orange, "Reading USB devices", "Listing the devices and ports on the Pi.", None, narrow)
            };
            page = page.child(panel);
        }
        Some(info) => {
            page = page.child(row().w_full().items_center().justify_end().child(refresh)).child(el().h(10.0)).child(usb_view_page(p, narrow, info));
        }
    }
    PageOut::body(page)
}
