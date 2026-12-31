//! Formats live telemetry into the payload consumed by `AntigravityOsd.hx` (`root.fpv_osd("a1", ...)`).

use alloc::format;
use alloc::string::String;

use crate::bridge::{
    DjiTelemetry, FLAG_ARMED, FLAG_CRASHED, FLAG_FAILSAFE, FLAG_MODE_ANGLE, FLAG_MODE_HORIZON,
    FLAG_ON_GROUND, FLAG_TURTLE,
};
use crate::dji::{format_arming_reason, is_upside_down};
use crate::math::{atan2f, hypotf, tanf};

pub struct A1OsdInput<'a> {
    pub telemetry: &'a DjiTelemetry,
    pub altitude: f32,
    pub ground_clearance: Option<f32>,
    pub gnss_sats: u32,
    pub home: Option<[f32; 2]>,
    pub wide: bool,
    pub digital: bool,
    pub session_secs: u32,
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
    pub rth_state: u32,
}

fn norm3(v: [f32; 3]) -> Option<[f32; 3]> {
    let len = hypotf(hypotf(v[0], v[1]), v[2]);
    if !len.is_finite() || len < 1e-4 {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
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

fn wrap180(mut deg: f32) -> f32 {
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg < -180.0 {
        deg += 360.0;
    }
    deg
}

fn fmt_storage_time(total_mins: u32) -> String {
    let h = total_mins / 60;
    let m = total_mins % 60;
    if h > 0 {
        format!("{h}h{m:02}min")
    } else {
        format!("{m}min")
    }
}

/// Formats the Antigravity A1 Vision Goggles OSD command payload for `root.fpv_osd("a1", payload, alerts)`.
pub fn a1_text(inp: A1OsdInput<'_>) -> (String, String, String) {
    a1_text_with_hotkeys(inp, ["F2", "F3", "F1", "R", "F12"])
}

/// Formats the Antigravity A1 Vision Goggles OSD payload using the pilot's active quick-action
/// hotkeys (`[fly, flip, view, rth, menu]`).
pub fn a1_text_with_hotkeys(inp: A1OsdInput<'_>, hotkeys: [&str; 5]) -> (String, String, String) {
    let t = inp.telemetry;
    let flags = t.flags;
    let is_angle = (flags & FLAG_MODE_ANGLE) != 0;
    let is_horizon = (flags & FLAG_MODE_HORIZON) != 0;
    let is_fpv = !is_angle && !is_horizon && t.camera_mode.is_none();

    let control_mode = if is_fpv { "fpv" } else { "freemotion" };
    let flight_mode = if let Some(speed) = t.camera_mode {
        ["C", "N", "S"][speed.min(2) as usize]
    } else if is_fpv {
        "S"
    } else if is_horizon {
        "C"
    } else {
        "N"
    };

    let alt_str = if inp.altitude.abs() < 9.95 {
        format!("{:.1}m", inp.altitude)
    } else {
        format!("{:.0}m", inp.altitude)
    };

    let vs = t.velocity[2];
    let vs_abs = vs.abs();
    let vs_str = if vs_abs < 9.95 {
        format!("{vs:.1}m/s")
    } else {
        format!("{vs:.0}m/s")
    };

    let hs = hypotf(t.velocity[0], t.velocity[1]);
    let hs_str = if hs < 9.95 {
        format!("{hs:.1}m/s")
    } else {
        format!("{hs:.0}m/s")
    };

    let (home_dist, hdg_deg, home_deg, roll_deg, pitch_deg) = {
        let mut h_dist = 0.0f32;
        let mut hdg = 0.0f32;
        let mut h_deg = 0.0f32;
        let mut r_deg = 0.0f32;
        let mut p_deg = 0.0f32;

        if let Some(fwd) = norm3(t.cam_forward) {
            let hdg_rad = atan2f(fwd[0], fwd[1]);
            hdg = hdg_rad * 57.29578;
            if hdg < 0.0 {
                hdg += 360.0;
            }
            p_deg = (atan2f(fwd[2], hypotf(fwd[0], fwd[1])) * 57.29578).clamp(-25.0, 25.0);

            if let Some(right) = norm3(t.cam_right) {
                if let Some(up) = norm3(cross3(right, fwd)) {
                    r_deg = (atan2f(-right[2], up[2]) * 57.29578).clamp(-45.0, 45.0);
                }
            }

            if let Some([hx, hy]) = inp.home {
                let dx = hx - t.position[0];
                let dy = hy - t.position[1];
                h_dist = hypotf(dx, dy);
                if h_dist > 0.2 {
                    h_deg = wrap180((atan2f(dx, dy) - hdg_rad) * 57.29578);
                }
            }
        } else if let Some([hx, hy]) = inp.home {
            h_dist = hypotf(t.position[0] - hx, t.position[1] - hy);
        }

        (h_dist, hdg, h_deg, r_deg, p_deg)
    };

    let dist_str = if inp.gnss_sats < 6 {
        String::from("--m")
    } else {
        format!("{home_dist:.0}m")
    };

    let (downward_str, downward_crit) = match inp.ground_clearance.filter(|&g| g < 10.0) {
        Some(g) => {
            let cl = (g - 0.04).max(0.0);
            (format!("{cl:.1}m"), if cl < 1.5 { 1 } else { 0 })
        }
        None => (String::new(), 0),
    };

    let batt_pct: i32 = if t.capacity_mah > 1.0 && t.mah_drawn > 1.0 {
        ((1.0 - (t.mah_drawn / t.capacity_mah)).clamp(0.0, 1.0) * 100.0 + 0.5) as i32
    } else {
        100
    };
    let batt_state: i32 = if batt_pct <= 15 {
        2
    } else if batt_pct <= 25 {
        1
    } else {
        0
    };

    let rem_s = if t.mah_drawn > 5.0 && t.armed_seconds > 5.0 && t.capacity_mah > t.mah_drawn {
        let rate = t.mah_drawn / t.armed_seconds;
        ((t.capacity_mah - t.mah_drawn) / rate.max(0.1)).clamp(0.0, 3599.0) as u32
    } else {
        (930 * batt_pct.clamp(0, 100) as u32) / 100
    };
    let flight_time_str = format!("{:02}'{:02}\"", rem_s / 60, rem_s % 60);

    let grip_pct = 100u32.saturating_sub((inp.session_secs / 120).min(20));
    let goggles_pct = 100u32.saturating_sub((inp.session_secs / 90).min(25));

    let rc_level = if !inp.rc_connected || t.rc_quality <= 0 {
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

    let oa_state = if is_fpv {
        "off"
    } else if (flags & FLAG_ON_GROUND == 0) && inp.ground_clearance.is_some_and(|g| g < 1.3) {
        "warn"
    } else {
        "ok"
    };

    let rec_str = t.rec_seconds.map_or_else(String::new, |s| format!("{:02}:{:02}", s / 60, s % 60));

    let used_min = (t.armed_seconds.max(0.0) as u32) / 60;
    let sto_ac = fmt_storage_time(119u32.saturating_sub(used_min).max(1));
    let sto_gog = fmt_storage_time(92u32.saturating_sub(used_min).max(1));

    let cam_res = if inp.digital { "8K/30" } else { "4K/60" };
    let cam_exp = "A";
    let cam_ev = "+0.0";
    let cam_wb = "6500K";

    //Suppress built-in home_str when LeonidaFPV's global Player marker is enabled to prevent duplicate 3D markers.
    let home_str = if !inp.player_marker && inp.gnss_sats >= 6 && home_dist >= 2.0 {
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

    // 28 tab-separated telemetry fields consumed by AntigravityOsd.hx::parsePayload.
    let payload = format!(
        "{control_mode}\t{flight_mode}\t{alt_str}\t{vs_str}\t{dist_str}\t{hs_str}\t{downward_str}\t{downward_crit}\t{batt_pct}\t{batt_state}\t{flight_time_str}\t{grip_pct}%\t{goggles_pct}%\t{rc_level}\t{hd_level}\t{}\t{oa_state}\t{rec_str}\t{sto_ac}\t{sto_gog}\t{cam_res}\t{cam_exp}\t{cam_ev}\t{cam_wb}\t{hdg_deg:.0},{home_deg:.0},{home_dist:.0}\t{roll_deg:.1},{pitch_deg:.1}\t{home_str}\t{}",
        inp.gnss_sats,
        crate::dji::zoom_text(t.zoom)
    );

    let armed = (flags & FLAG_ARMED) != 0;
    let arm_reason = if !armed && !t.arming_disable.is_empty() {
        format_arming_reason(&t.arming_disable, hotkeys, !inp.arm_bound && !inp.gamepad)
    } else {
        None
    };

    let upside_down = is_upside_down(t);
    let mut status_state = "ok";
    let mut status_text = String::from(if armed { "IN FLIGHT" } else { "READY TO TAKE OFF" });
    let mut info_text = String::new();
    let mut caution_text = String::new();
    let mut crit_text = String::new();

    if !inp.rc_connected {
        status_state = "crit";
        status_text = String::from("NO CONTROLLER");
        crit_text = String::from(if inp.radio_only {
            "No controller detected. Connect radio or turn off Radio-only"
        } else {
            "No controller detected. Connect a radio or gamepad"
        });
    } else if inp.rc_needs_setup {
        status_state = "crit";
        status_text = String::from("CALIBRATE RADIO");
        crit_text = format!("Controller not calibrated. Open {} > RADIO > CALIBRATE", hotkeys[4]);
    } else if flags & FLAG_FAILSAFE != 0 {
        status_state = "crit";
        status_text = String::from("RC SIGNAL LOST");
        crit_text = String::from("RC signal lost (Failsafe)");
    } else if (flags & FLAG_CRASHED != 0 || upside_down) && (flags & FLAG_TURTLE == 0) && inp.arm_toast != Some(true) {
        status_state = "crit";
        status_text = String::from(if flags & FLAG_CRASHED != 0 && !upside_down { "CRASHED" } else { "UPSIDE DOWN" });
        crit_text = format!(
            "Upside down - Press {} to flip upright, or hold {} for fresh drone",
            hotkeys[1], hotkeys[0]
        );
    } else if batt_state == 2 {
        status_state = "crit";
        status_text = String::from("CRITICALLY LOW BATTERY");
        crit_text = format!("Critically low battery ({batt_pct}%). Land immediately");
    } else if inp.rth_state > 0 {
        match inp.rth_state {
            1 => {
                status_state = "ok";
                status_text = String::from("RETURNING TO HOME");
                info_text = format!("Climbing to safe RTH altitude - Press {} or move sticks to cancel", hotkeys[3]);
            }
            2 => {
                status_state = "ok";
                status_text = String::from("RETURNING TO HOME");
                info_text = format!("Returning to home point - Press {} or move sticks to cancel", hotkeys[3]);
            }
            _ => {
                status_state = "warn";
                status_text = String::from("AUTO LANDING");
                info_text = String::from("Landing - Move sticks to take over");
            }
        }
    } else if inp.pad_holds {
        status_state = "warn";
        status_text = String::from("RADIO CONNECTED");
        caution_text = String::from(crate::dji::PAD_HOLDS);
    } else if flags & FLAG_TURTLE != 0 {
        status_state = "warn";
        status_text = String::from("TURTLE MODE");
        caution_text = String::from("Turtle mode active. Push pitch/roll to flip upright");
    } else if let Some(reason) = arm_reason.as_ref() {
        status_state = "warn";
        status_text = String::from(if t.arming_disable.split_whitespace().any(|tok| tok == "THROTTLE") {
            "CHECK THROTTLE"
        } else {
            "DISARMED"
        });
        caution_text = reason.clone();
    } else if batt_state == 1 {
        status_state = "warn";
        status_text = String::from("LOW BATTERY");
        caution_text = format!("Low battery ({batt_pct}%). Return to home soon");
    } else if hd_level == 1 || rc_level == 1 {
        status_state = "warn";
        status_text = String::from("WEAK SIGNAL");
        caution_text = String::from("Weak signal. Adjust antenna or fly closer");
    } else if !armed {
        status_state = "ok";
        status_text = String::from("READY TO TAKE OFF");
        info_text = crate::dji::arm_hint(inp.arm_bound, inp.gamepad, hotkeys[4]);
    }

    let (toast_kind, toast_text) = if let Some(is_armed) = inp.arm_toast {
        if is_armed {
            ("ok", String::from("ARMED"))
        } else {
            ("disarmed", String::from("DISARMED"))
        }
    } else if let Some(mode) = inp.mode_toast {
        ("neutral", String::from(mode))
    } else if let Some(g_deg) = inp.gimbal_toast {
        ("neutral", format!("{g_deg}°"))
    } else {
        ("", String::new())
    };

    // Keep field count aligned with `AntigravityOsd.hx::parsePayload` (7 alert fields).
    let alerts = format!(
        "{status_state}\t{status_text}\t{info_text}\t{caution_text}\t{crit_text}\t{toast_kind}\t{toast_text}"
    );

    (String::from("a1"), payload, alerts)
}
