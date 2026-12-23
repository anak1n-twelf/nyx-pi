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

fn usb_row(p: &Palette, narrow: bool, d: &crate::api::UsbDevice, last: bool) -> El {
    let name = if d.name.is_empty() { format!("USB device {}", d.id) } else { d.name.clone() };
    let tags = row().items_center().gap(6.0).flex_wrap();
    let tags = if d.hub {
        tags.child(txt("Hub", TEXT_META, 400.0, p.text_muted))
    } else if d.internal {
        tags.child(txt("Internal", TEXT_META, 400.0, p.text_muted))
    } else {
        tags
    };
    let ident = col().grow(1.0).min_w(0.0).gap(3.0).items_start()
        .child(row().w_full().items_center().gap(7.0).flex_wrap().child(strong(name, TEXT_BODY, p.text)).child(tags))
        .child(body(format!("Port {} · {}", if d.port.is_empty() { "—" } else { &d.port }, if d.id.is_empty() { "no id" } else { &d.id }), TEXT_META, p.text_secondary).wrap());
    let specs = col().items_end().gap(3.0)
        .child(strong(speed_text(d.speed_mbps), TEXT_META, p.text))
        .child(body(power_text(d.power_ma), TEXT_META, p.text_secondary));
    let mut r = if narrow {
        col().w_full().py(11.0).gap(6.0).items_start()
            .child(row().w_full().items_center().gap(8.0).child(icon(ICON_USB, 14.0, p.text_secondary)).child(ident))
            .child(row().w_full().justify_end().child(specs))
    } else {
        row().w_full().min_h(52.0).py(10.0).gap(12.0).items_center()
            .child(icon(ICON_USB, 14.0, p.text_secondary))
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
    let head = row().w_full().gap(24.0).flex_wrap()
        .child(col().gap(4.0).child(body("Devices", TEXT_META, p.text_secondary)).child(strong(format!("{devices}"), TEXT_LARGE, p.text)))
        .child(col().gap(4.0).child(body("Free ports", TEXT_META, p.text_secondary)).child(strong(format!("{}", info.free_ports), TEXT_LARGE, p.text)));
    let mut page = col().w_full().child(head).child(section_label(p, "Attached", None));
    if info.devices.is_empty() {
        page = page.child(state_panel(p, ICON_USB, "No USB devices", &format!("Nothing is plugged in right now. {} {ports_word} free.", info.free_ports), None, narrow));
    } else {
        let n = info.devices.len();
        let rows: Vec<El> = info.devices.iter().enumerate().map(|(i, d)| usb_row(p, narrow, d, i + 1 == n)).collect();
        page = page.child(panel(p, rows));
    }
    page
}

pub fn view(s: &State, p: &Palette, _w: f32, _h: f32, narrow: bool) -> PageOut {
    let mut page = col().w_full().child(page_header(p, "USB", narrow));
    let refresh = button(p, "usb-refresh", "Refresh", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_usb);
    match &s.usb.data {
        None => {
            let panel = if s.usb.phase == Phase::Error {
                state_panel(p, ICON_WARN, "Could not load USB devices", &s.usb.error, Some(button(p, "usb-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_usb)), narrow)
            } else {
                state_panel(p, ICON_USB, "Reading USB devices", "Listing the devices and ports on the Pi.", None, narrow)
            };
            page = page.child(panel);
        }
        Some(info) => {
            page = page.child(row().w_full().items_center().justify_end().child(refresh)).child(el().h(6.0)).child(content(p, narrow, info));
        }
    }
    PageOut::body(page)
}
