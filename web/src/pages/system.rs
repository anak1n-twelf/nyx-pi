//! System: device identity, resources, services and appearance.

use rune::{col, row};

use super::PageOut;
use crate::app::{self, Phase, State};
use crate::theme::*;
use crate::ui::*;

pub fn view(s: &State, p: &Palette, _w: f32, _h: f32, narrow: bool) -> PageOut {
    let mut page = col().w_full().child(page_header(p, "System", narrow));

    let Some(o) = s.system.data.as_ref() else {
        let panel = if s.system.phase == Phase::Error {
            state_panel(p, ICON_WARN, "Could not load system details", &s.system.error, Some(button(p, "system-retry", "Try again", BtnKind::SmallSecondary, Some(ICON_REFRESH)).on_press(app::retry_system)), narrow)
        } else {
            state_panel(p, ICON_CHIP, "Reading system details", "Collecting device, resource and service information from the Pi.", None, narrow)
        };
        return PageOut::body(page.child(panel));
    };

    let dev = &o.device;
    let sys = &o.system;
    let refresh = button(p, "system-refresh", "Refresh", BtnKind::SmallGhost, Some(ICON_REFRESH)).on_press(app::retry_system);
    page = page.child(section_label(p, "Device", Some(refresh)));
    let os_name = super::overview::format_os(&sys.name, &sys.version);
    let dash = |v: &str| if v.is_empty() { "—".to_string() } else { v.to_string() };
    page = page.child(panel(p, vec![
        kv_row(p, narrow, "Hostname", &dash(&dev.hostname), false),
        kv_row(p, narrow, "Name", &dash(&dev.display_name), false),
        kv_row(p, narrow, "Model", &dash(&dev.model), false),
        kv_row(p, narrow, "System", &os_name, false),
        kv_row(p, narrow, "Kernel", &dash(&sys.kernel), false),
        kv_row(p, narrow, "Uptime", &dash(&dev.uptime), true),
    ]));

    page = page.child(section_label(p, "Resources", None));
    let temp_high = sys.temperature_c.unwrap_or(0.0) >= 75.0;
    let temp_warn = sys.temperature_c.unwrap_or(0.0) >= 65.0;
    let (temp_dot, temp_col) = if temp_high { (p.danger_dot, p.danger_text) } else if temp_warn { (p.warn_dot, p.warn_text) } else { (p.ok_dot, p.text_secondary) };
    let (mem_dot, mem_col) = if sys.ram_percent >= 90.0 { (p.danger_dot, p.danger_text) } else if sys.ram_percent >= 75.0 { (p.warn_dot, p.warn_text) } else { (p.ok_dot, p.text_secondary) };
    let (disk_dot, disk_col) = if sys.disk_percent >= 90.0 { (p.danger_dot, p.danger_text) } else if sys.disk_percent >= 80.0 { (p.warn_dot, p.warn_text) } else { (p.ok_dot, p.text_secondary) };
    page = page.child(panel(p, vec![
        detail_row(p, narrow, "CPU", strong(format!("{}% · load {}", num(sys.cpu_percent, 1), num(sys.load, 2)), TEXT_BODY, p.text), false),
        detail_row(p, narrow, "Temperature", status_value(p, temp_dot, &format_temp(sys.temperature_c), temp_col), false),
        detail_row(p, narrow, "Memory", status_value(p, mem_dot, &format!("{} / {} GB ({}%)", num(sys.ram_used_gb, 1), num(sys.ram_total_gb, 1), num(sys.ram_percent, 0)), mem_col), false),
        detail_row(p, narrow, "Storage", status_value(p, disk_dot, &format!("{} / {} GB ({}%)", num(sys.disk_used_gb, 1), num(sys.disk_total_gb, 1), num(sys.disk_percent, 0)), disk_col), true),
    ]));

    page = page.child(section_label(p, "Services", None));
    let ok_or_bad = |on: bool| if on { (p.ok_dot, "Running", p.ok_text) } else { (p.neutral_dot, "Stopped", p.text_secondary) };
    let (ssh_dot, ssh_txt, ssh_col) = ok_or_bad(o.services.ssh);
    let (mgr_dot, mgr_txt, mgr_col) = ok_or_bad(o.services.manager);
    let (rec_dot, rec_txt, rec_col) = if o.recovery.active {
        (p.ok_dot, format!("Active · {} at {}", o.recovery.ssid, o.recovery.ip), p.ok_text)
    } else if o.recovery.ready {
        (p.ok_dot, format!("Ready · hotspot {}", o.recovery.ssid), p.text_secondary)
    } else {
        (p.neutral_dot, "Not set up".to_string(), p.text_secondary)
    };
    page = page.child(panel(p, vec![
        status_row(p, narrow, "SSH", ssh_dot, ssh_txt, ssh_col, false),
        status_row(p, narrow, "Manager", mgr_dot, mgr_txt, mgr_col, false),
        detail_row(p, narrow, "Recovery hotspot", status_value(p, rec_dot, &rec_txt, rec_col), true),
    ]));

    page = page.child(section_label(p, "Appearance", None));
    page = page.child(
        panel(p, vec![row().w_full().min_h(46.0).items_center().justify_between().gap(12.0)
            .child(body("Accent", TEXT_BODY, p.text_secondary))
            .child(app::accent_picker(p, false))]),
    );

    if narrow {
        page = page.child(col().w_full().pt(20.0).child(button(p, "sign-out-mobile", "Sign out", BtnKind::Secondary, Some(ICON_SIGNOUT)).w_full().on_press(app::logout)));
    }

    PageOut::body(page)
}
