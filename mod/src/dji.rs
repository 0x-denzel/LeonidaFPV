//! Formats live telemetry into the payload consumed by `DjiOsd.hx` (`root.fpv_osd("dji", ...)`).

use alloc::format;
use alloc::string::String;

use crate::bridge::{
    self, DjiTelemetry, FLAG_ARMED, FLAG_CRASHED, FLAG_FAILSAFE, FLAG_MODE_ANGLE,
    FLAG_MODE_HORIZON, FLAG_ON_GROUND, FLAG_TURTLE,
};
use crate::math::{hypotf, tanf};

pub const PAD_HOLDS: &str = "Disarm the drone to take over with the radio";
pub const MODE_NAMES: [&str; 3] = ["Angle mode", "Acro mode", "Camera mode"];
/// + or - was pressed in a mode without zoom.
pub const ZOOM_HINT: &str = "Zoom works in Camera mode";
/// The drone was swapped in the air and holds its place until the throttle is at its hover point.
pub const SWAP_HOLDS: [&str; 2] = ["Raise the throttle to take over", "Lower the throttle to take over"];

/// Camera mode's zoom as a DJI shows it, or nothing outside that mode.
pub fn zoom_text(zoom: Option<f32>) -> String {
    let Some(zoom) = zoom else { return String::new() };
    let tenths = (zoom * 10.0 + 0.5) as u32;
    if tenths % 10 == 0 { format!("{}x", tenths / 10) } else { format!("{}.{}x", tenths / 10, tenths % 10) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DjiVariant {
    Avata2,
    O4,
}

pub struct DjiOsdInput<'a> {
    pub variant: DjiVariant,
    pub telemetry: &'a DjiTelemetry,
    pub altitude: f32,
    pub ground_clearance: Option<f32>,
    pub gnss_sats: u32,
    pub home: Option<[f32; 2]>,
    pub wide: bool,
    pub digital: bool,
    pub session_secs: u32,
    pub gimbal_ladder: bool,
    pub player_marker: bool,
    pub pilot_pos: Option<[f32; 3]>,
    pub rc_connected: bool,
    pub rc_needs_setup: bool,
    pub radio_only: bool,
    pub arm_bound: bool,
    pub gamepad: bool,
    pub pad_holds: bool,
    pub arm_toast: Option<bool>,
    pub mode_toast: Option<&'static str>,
    pub gimbal_toast: Option<i32>,
}

fn norm3(v: [f32; 3]) -> Option<[f32; 3]> {
    let len = hypotf(hypotf(v[0], v[1]), v[2]);
    if !len.is_finite() || len < 1e-4 {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

pub fn is_upside_down(t: &DjiTelemetry) -> bool {
    let [x, y, z, w] = t.rotation;
    let norm2 = x * x + y * y + z * z + w * w;
    if !norm2.is_finite() || norm2 < 0.5 {
        return false;
    }
    let up_z = (w * w + z * z - x * x - y * y) / norm2;
    let settled = (t.flags & FLAG_ON_GROUND) != 0 || (t.speed_kmh < 6.0 && t.velocity[2].abs() < 1.8);
    up_z < 0.2 && settled
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Formats the DJI Goggles 3 / O4 OSD command payload for `root.fpv_osd("dji", payload, alerts)`.
pub fn dji_text(inp: DjiOsdInput<'_>) -> (String, String, String) {
    dji_text_with_hotkeys(inp, ["F2", "F3", "F1", "R", "F12"])
}

/// Formats the DJI Goggles 3 / O4 OSD command payload using the pilot's active quick-action hotkeys
/// (`[fly, flip, view, rth, menu]`).
pub fn dji_text_with_hotkeys(inp: DjiOsdInput<'_>, hotkeys: [&str; 5]) -> (String, String, String) {
    let t = inp.telemetry;
    let flags = t.flags;
    let is_o4 = inp.variant == DjiVariant::O4;
    let variant = if is_o4 { "o4" } else { "avata2" };

    let mode = if let Some(speed) = t.camera_mode {
        ["C", "N", "S"][speed.min(2) as usize]
    } else if flags & FLAG_MODE_HORIZON != 0 {
        "N"
    } else if flags & FLAG_MODE_ANGLE != 0 {
        "S"
    } else {
        "M"
    };

    let alt_str = if inp.altitude.abs() < 9.95 {
        format!("{:.1}m", inp.altitude)
    } else {
        format!("{:.0}m", inp.altitude)
    };

    let vs = t.velocity[2].abs();
    let vs_str = if is_o4 || vs < 9.95 {
        format!("{vs:.1}m/s")
    } else {
        format!("{vs:.0}m/s")
    };

    let hs = hypotf(t.velocity[0], t.velocity[1]);
    let hs_str = if is_o4 {
        format!("{:.1}km/h", t.speed_kmh.max(0.0))
    } else if hs < 9.95 {
        format!("{hs:.1}m/s")
    } else {
        format!("{hs:.0}m/s")
    };

    let home_dist = inp.home.map_or(0.0, |[hx, hy]| hypotf(t.position[0] - hx, t.position[1] - hy));
    let dist_str = if inp.gnss_sats < 6 {
        String::from("- - m")
    } else {
        format!("{home_dist:.0}m")
    };

    let ground_str = match inp.ground_clearance.filter(|&g| g < 10.0) {
        Some(g) => format!("{:.1}m", (g - 0.04).max(0.0)),
        None => String::new(),
    };

    let batt_pct: i32 = if t.capacity_mah > 1.0 && t.mah_drawn > 1.0 {
        ((1.0 - (t.mah_drawn / t.capacity_mah)).clamp(0.0, 1.0) * 100.0 + 0.5) as i32
    } else {
        100
    };
    let pack_v = if t.pack_voltage > 0.1 {
        t.pack_voltage
    } else {
        t.cell_voltage * t.cell_count.max(1) as f32
    };
    let batt_state: i32 = if (is_o4 && t.cell_voltage > 0.1 && t.cell_voltage <= 3.35) || batt_pct <= 15 {
        2
    } else if (is_o4 && t.cell_voltage > 0.1 && t.cell_voltage <= 3.55) || batt_pct <= 25 {
        1
    } else {
        0
    };
    let batt_str = if is_o4 {
        format!("{pack_v:.1}V")
    } else {
        format!("{batt_pct}")
    };

    let flight_time_str = if is_o4 {
        String::new()
    } else {
        let rem_s = if t.mah_drawn > 5.0 && t.armed_seconds > 5.0 && t.capacity_mah > t.mah_drawn {
            let rate = t.mah_drawn / t.armed_seconds;
            ((t.capacity_mah - t.mah_drawn) / rate.max(0.1)).clamp(0.0, 3599.0) as u32
        } else {
            (930 * batt_pct.clamp(0, 100) as u32) / 100
        };
        format!("{:02}'{:02}\"", rem_s / 60, rem_s % 60)
    };

    let rc_level = if t.rc_quality <= 0 {
        0
    } else if t.rc_quality >= 75 {
        4
    } else if t.rc_quality >= 50 {
        3
    } else if t.rc_quality >= 25 {
        2
    } else {
        1
    };

    let hd_q = ((1.0 - t.video_noise.clamp(0.0, 1.0)) * t.signal_strength.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let hd_level = if hd_q <= 0.05 {
        0
    } else if hd_q < 0.30 {
        1
    } else if hd_q < 0.55 {
        2
    } else if hd_q < 0.78 {
        3
    } else {
        4
    };
    let max_mbps = if inp.digital { 50.0 } else { 24.0 };
    let bitrate = ((hd_q * max_mbps) + 0.5) as i32;

    let vision = if mode == "M" {
        "off"
    } else if (flags & FLAG_ON_GROUND == 0) && inp.ground_clearance.is_some_and(|g| g < 1.3) {
        "warn"
    } else {
        "ok"
    };

    let goggles_pct = 100u32.saturating_sub((inp.session_secs / 90).min(25));
    let gimbal_deg = t.camera_tilt_deg.clamp(-90.0, 75.0);

    let rec_str = t.rec_seconds.map_or_else(String::new, |s| format!("{:02}:{:02}", s / 60, s % 60));

    let (sto_ac, sto_gog) = if is_o4 {
        (String::new(), String::new())
    } else {
        let used_min = (t.armed_seconds.max(0.0) as u32) / 60;
        (
            format!("{}min", 15u32.saturating_sub(used_min).max(1)),
            format!("{}min", 10u32.saturating_sub(used_min).max(1)),
        )
    };

    let home_str = if !is_o4 && !inp.player_marker && inp.gnss_sats >= 6 && home_dist >= 2.0 {
        let tgt = inp
            .pilot_pos
            .map(|[px, py, pz]| [px, py, pz + 1.45])
            .or_else(|| inp.home.map(|[hx, hy]| [hx, hy, t.position[2]]));
        if let (Some(tgt), Some(fwd), Some(right)) = (tgt, norm3(t.cam_forward), norm3(t.cam_right)) {
            if let Some(up) = norm3(cross3(right, fwd)) {
                let d = [tgt[0] - t.position[0], tgt[1] - t.position[1], tgt[2] - t.position[2]];
                let xc = dot3(d, right);
                let yc = dot3(d, up);
                let zc = dot3(d, fwd);
                let half_v = (t.camera_fov_y.clamp(3.0, 140.0) * 0.5).to_radians();
                let tan_v = tanf(half_v).max(0.02);
                let aspect = if inp.wide { 16.0 / 9.0 } else { 4.0 / 3.0 };
                let tan_h = tan_v * aspect;
                if zc > 1.0 {
                    let ndc_x = xc / (zc * tan_h);
                    let ndc_y = yc / (zc * tan_v);
                    if ndc_x < -1.0 {
                        String::from("L")
                    } else if ndc_x > 1.0 {
                        String::from("R")
                    } else {
                        let u = (0.5 + 0.5 * ndc_x).clamp(0.06, 0.94);
                        let v = (0.5 - 0.5 * ndc_y).clamp(0.08, 0.88);
                        format!("{u:.3},{v:.3}")
                    }
                } else if xc < 0.0 {
                    String::from("L")
                } else {
                    String::from("R")
                }
            } else {
                String::new()
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let gimbal_str = if inp.gimbal_ladder {
        format!("{gimbal_deg:.0}")
    } else {
        String::new()
    };

    // Keep field count aligned with `bridge::DjiTelemetry` & `DjiOsd.hx::parsePayload` (23 fields).
    let _ = bridge::OPT_OSD;
    let payload = format!(
        "{variant}\t{mode}\t{alt_str}\t{vs_str}\t{dist_str}\t{hs_str}\t{ground_str}\t{batt_str}\t{batt_state}\t{batt_pct}\t{flight_time_str}\t{rc_level}\t{hd_level}\t{bitrate}\t{vision}\t{}\t{goggles_pct}%\t{gimbal_str}\t{rec_str}\t{sto_ac}\t{sto_gog}\t{home_str}\t{}",
        inp.gnss_sats,
        zoom_text(t.zoom)
    );

    let arm_reason = if (flags & FLAG_ARMED == 0) && !t.arming_disable.is_empty() {
        format_arming_reason(&t.arming_disable, hotkeys, !inp.arm_bound && !inp.gamepad)
    } else {
        None
    };

    let upside_down = is_upside_down(t);
    let (sev, msg): (&str, String) = if !inp.rc_connected {
        ("crit", String::from(if inp.radio_only {
            "No controller detected. Connect radio or turn off Radio-only"
        } else {
            "No controller detected. Connect a radio or gamepad"
        }))
    } else if inp.rc_connected && inp.rc_needs_setup {
        ("crit", format!("Controller not calibrated. Open {} > RADIO > CALIBRATE", hotkeys[4]))
    } else if flags & FLAG_FAILSAFE != 0 {
        ("crit", String::from("RC signal lost (Failsafe)"))
    } else if (flags & FLAG_CRASHED != 0 || upside_down) && (flags & FLAG_TURTLE == 0) && inp.arm_toast != Some(true) {
        ("crit", format!("Upside down - Press {} to flip upright (or use Turtle mode)", hotkeys[1]))
    } else if batt_state == 2 {
        ("crit", String::from("Battery level critically low. Land immediately"))
    } else if let Some(is_armed) = inp.arm_toast {
        if is_armed {
            ("ok", String::from("ARMED"))
        } else {
            ("disarmed", String::from("DISARMED"))
        }
    } else if let Some(mode) = inp.mode_toast {
        ("neutral", String::from(mode))
    } else if let Some(g_deg) = inp.gimbal_toast {
        ("neutral", format!("{g_deg}°"))
    } else if inp.pad_holds {
        ("warn", String::from(PAD_HOLDS))
    } else if flags & FLAG_TURTLE != 0 {
        ("warn", String::from("Turtle mode active"))
    } else if let Some(reason) = arm_reason.as_ref() {
        ("warn", reason.clone())
    } else if batt_state == 1 {
        ("warn", String::from("Low aircraft battery. Return to home in time"))
    } else if hd_level == 1 || rc_level == 1 {
        ("warn", String::from("Weak signal. Fly with caution"))
    } else {
        ("", String::new())
    };
    let info = if (flags & FLAG_ARMED == 0)
        && inp.rc_connected
        && !inp.rc_needs_setup
        && arm_reason.is_none()
        && sev != "crit"
    {
        arm_hint(inp.arm_bound, inp.gamepad, hotkeys[4])
    } else {
        String::new()
    };
    let alerts = if info.is_empty() && sev.is_empty() {
        String::new()
    } else {
        format!("{info}\t{sev}\t{msg}")
    };

    (String::from("dji"), payload, alerts)
}

/// Turns raw Betaflight arming-disable flags (e.g. "THROTTLE CMS ARM_SWITCH") into a single
/// plain-English DJI-style pilot prompt. Ignores internal "CMS" noise when no real blocker exists.
/// `sticks`: a radio with nothing bound to Arm, which arms with its sticks.
pub(crate) fn format_arming_reason(raw: &str, hotkeys: [&str; 5], sticks: bool) -> Option<String> {
    let mut has_rxloss = false;
    let mut has_throttle = false;
    let mut has_angle = false;
    let mut has_arm_switch = false;
    let mut has_prearm = false;
    let mut has_calib = false;
    let mut has_crash = false;
    let mut has_batt = false;
    let mut other: Option<&str> = None;

    for tok in raw.split_whitespace() {
        match tok {
            "RXLOSS" | "NO_RX" | "RX_FAILSAFE" => has_rxloss = true,
            "THROTTLE" => has_throttle = true,
            "ANGLE" => has_angle = true,
            "ARM_SWITCH" => has_arm_switch = true,
            "NOPREARM" => has_prearm = true,
            "CALIB" | "BOOT_GRACE" | "LOAD" | "RPMFILTER" => has_calib = true,
            "CRASH" => has_crash = true,
            "BATT" => has_batt = true,
            "CMS" | "OSD_MENU" | "CLI" | "MSP" => {}
            _ if other.is_none() => other = Some(tok),
            _ => {}
        }
    }

    if has_rxloss {
        Some(String::from("No RC signal. Check controller connection"))
    } else if has_throttle && sticks {
        Some(sticks_low(hotkeys[4]))
    } else if has_throttle {
        Some(format!("Lower throttle & press Arm to take off\n({} > RADIO > CONTROL)", hotkeys[4]))
    } else if has_angle || has_crash {
        Some(format!("Upside down - Press {} to flip upright, or hold {} for fresh drone", hotkeys[1], hotkeys[0]))
    } else if has_arm_switch && sticks {
        Some(String::from("Let go of the sticks, then arm again"))
    } else if has_arm_switch {
        Some(String::from("Toggle arm switch off, then arm again"))
    } else if has_prearm {
        Some(String::from("Hold pre-arm switch to arm"))
    } else if has_batt {
        Some(String::from("Battery too low to arm"))
    } else if has_calib {
        Some(String::from("Calibrating sensors. Hold aircraft steady"))
    } else {
        other.map(|t| format!("Unable to arm ({t})"))
    }
}

/// The throttle is up on a radio that arms with its sticks.
pub fn sticks_low(menu_key: &str) -> String {
    format!("Throttle down + yaw right to arm, or bind Arm in {menu_key} > RADIO")
}

/// How to arm with what is flying. A gamepad arms with its lower face button and needs no binding,
/// a radio without an Arm switch with its sticks.
pub fn arm_hint(arm_bound: bool, gamepad: bool, menu_key: &str) -> String {
    if gamepad {
        String::from("Ready: Press Cross (A) to arm, then push the throttle stick up")
    } else if arm_bound {
        format!("Ready: Press Arm button to take off ({menu_key} > RADIO > CONTROL)")
    } else {
        format!("Ready: Throttle down + yaw right 1 s, or bind Arm in {menu_key} > RADIO")
    }
}
