//! Offline test from the project root: rustc --edition 2021 --test tools/test-dji-osd.rs -o build/test-dji-osd.exe
#![allow(dead_code)]
extern crate alloc;

mod math {
    pub fn hypotf(x: f32, y: f32) -> f32 { (x * x + y * y).sqrt() }
    pub fn atan2f(y: f32, x: f32) -> f32 { y.atan2(x) }
    pub fn tanf(x: f32) -> f32 { x.tan() }
}

mod bridge {
    pub const OPT_OSD: usize = 3;
    #[derive(Clone, Default)]
    pub struct DjiTelemetry {
        pub flags: u32, pub cell_count: u32, pub cell_voltage: f32, pub pack_voltage: f32,
        pub mah_drawn: f32, pub capacity_mah: f32, pub camera_tilt_deg: f32, pub camera_fov_y: f32,
        pub cam_forward: [f32; 3], pub cam_right: [f32; 3], pub armed_seconds: f32,
        pub rc_quality: i32, pub arming_disable: String, pub signal_strength: f32,
        pub video_noise: f32, pub speed_kmh: f32, pub position: [f32; 3], pub velocity: [f32; 3],
        pub rotation: [f32; 4], pub camera_mode: Option<u32>, pub rec_seconds: Option<u32>, pub zoom: Option<f32>,
    }
    pub const FLAG_ARMED: u32 = 1 << 0;
    pub const FLAG_FAILSAFE: u32 = 1 << 1;
    pub const FLAG_CRASHED: u32 = 1 << 2;
    pub const FLAG_ON_GROUND: u32 = 1 << 5;
    pub const FLAG_MODE_ANGLE: u32 = 1 << 6;
    pub const FLAG_MODE_HORIZON: u32 = 1 << 7;
    pub const FLAG_TURTLE: u32 = 1 << 8;
}

#[path = "../mod/src/dji.rs"]
mod dji;
#[path = "../mod/src/antigravity.rs"]
mod antigravity;

use bridge::{DjiTelemetry, FLAG_ARMED, FLAG_CRASHED, FLAG_FAILSAFE, FLAG_MODE_ANGLE, FLAG_MODE_HORIZON, FLAG_ON_GROUND};
use dji::{dji_text, DjiOsdInput, DjiVariant};
use antigravity::{a1_text, A1OsdInput};

fn base_telem() -> DjiTelemetry {
    DjiTelemetry {
        flags: FLAG_ARMED | FLAG_MODE_HORIZON,
        cell_count: 6,
        cell_voltage: 3.97,
        pack_voltage: 23.82,
        mah_drawn: 260.0,
        capacity_mah: 1300.0,
        camera_tilt_deg: 25.0,
        camera_fov_y: 80.0,
        cam_forward: [0.0, 1.0, 0.0],
        cam_right: [1.0, 0.0, 0.0],
        armed_seconds: 84.0,
        rc_quality: 92,
        arming_disable: String::new(),
        signal_strength: 0.95,
        video_noise: 0.02,
        speed_kmh: 54.0,
        position: [100.0, 50.0, 55.0],
        velocity: [3.0, 4.0, 2.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        camera_mode: None,
        rec_seconds: Some(84),
        zoom: None,
    }
}

#[test]
fn avata2_fields_home_and_ground_distance() {
    let t = base_telem();
    let (tag, payload, alerts) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 3.2,
        ground_clearance: Some(3.04),
        gnss_sats: 20,
        home: Some([0.0, 50.0]), // directly left of +Y forward
        wide: true,
        digital: true,
        session_secs: 180,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    assert_eq!(tag, "dji");
    assert_eq!(alerts, "");
    let f: Vec<&str> = payload.split('\t').collect();
    assert_eq!(f.len(), 23);
    assert_eq!(f[22], "", "no zoom outside camera mode");
    assert_eq!(f[0], "avata2");
    assert_eq!(f[1], "N");
    assert_eq!(f[2], "3.2m");
    assert_eq!(f[3], "2.0m/s");
    assert_eq!(f[4], "100m");
    assert_eq!(f[5], "5.0m/s");
    assert_eq!(f[6], "3.0m");
    assert_eq!(f[7], "80");
    assert_eq!(f[8], "0");
    assert_eq!(f[9], "80");
    assert_eq!(f[11], "4");
    assert_eq!(f[12], "4");
    assert_eq!(f[14], "ok");
    assert_eq!(f[15], "20");
    assert_eq!(f[16], "98%");
    assert_eq!(f[17], "25");
    assert_eq!(f[18], "01:24");
    assert_eq!(f[19], "14min");
    assert_eq!(f[20], "9min");
    assert_eq!(f[21], "L");
}

#[test]
fn home_ahead_and_right_clamping() {
    let t = base_telem();
    let (_, p_center, _) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 20.0,
        ground_clearance: None,
        gnss_sats: 18,
        home: Some([100.0, 100.0]), // straight ahead (+Y)
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    let fc: Vec<&str> = p_center.split('\t').collect();
    assert_eq!(fc[21], "0.500,0.500");

    let (_, p_right, _) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 20.0,
        ground_clearance: None,
        gnss_sats: 18,
        home: Some([200.0, 50.0]), // right (+X)
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    let fr: Vec<&str> = p_right.split('\t').collect();
    assert_eq!(fr[21], "R");
}

#[test]
fn gnss_loss_hides_distance_and_home_point() {
    let t = base_telem();
    let (_, payload, _) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 12.0,
        ground_clearance: Some(12.0),
        gnss_sats: 4,
        home: Some([150.0, 50.0]),
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    let f: Vec<&str> = payload.split('\t').collect();
    assert_eq!(f[4], "- - m");
    assert_eq!(f[6], ""); // >= 10m hides ground dist
    assert_eq!(f[21], ""); // no GNSS lock hides Home
}

#[test]
fn o4_mode_and_critical_prompts() {
    let mut t = base_telem();
    t.flags = FLAG_CRASHED | FLAG_FAILSAFE | FLAG_ON_GROUND; // M mode (neither Horizon nor Angle)
    t.rc_quality = 0;
    let (_, payload, alerts) = dji_text(DjiOsdInput {
        variant: DjiVariant::O4,
        telemetry: &t,
        altitude: 0.0,
        ground_clearance: Some(0.05),
        gnss_sats: 0,
        home: None,
        wide: false,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    let f: Vec<&str> = payload.split('\t').collect();
    assert_eq!(f[0], "o4");
    assert_eq!(f[1], "M");
    assert_eq!(f[5], "54.0km/h");
    assert_eq!(f[7], "23.8V");
    assert_eq!(f[11], "0");
    assert_eq!(f[14], "off");
    assert_eq!(alerts, "\tcrit\tRC signal lost (Failsafe)");
}

#[test]
fn disarmed_shows_arming_disable_reason() {
    let mut t = base_telem();
    t.flags = 0;
    t.arming_disable = String::from("THROTTLE CMS ARM_SWITCH");
    let (_, _, alerts) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 0.0,
        ground_clearance: Some(0.04),
        gnss_sats: 20,
        home: None,
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    assert_eq!(alerts, "\twarn\tLower throttle & press Arm to take off\n(F12 > RADIO > CONTROL)");

    t.arming_disable = String::from("CMS");
    let (_, _, cms_only) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 0.0,
        ground_clearance: Some(0.04),
        gnss_sats: 20,
        home: None,
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    assert_eq!(cms_only, "Ready: Press Arm button to take off (F12 > RADIO > CONTROL)\t\t");
}

#[test]
fn upside_down_and_arm_toast_prompts() {
    let mut t = base_telem();
    t.flags = FLAG_ON_GROUND;
    t.speed_kmh = 0.0;
    t.velocity = [0.0, 0.0, 0.0];
    t.rotation = [1.0, 0.0, 0.0, 0.0]; // upside down
    let (_, _, inv_alerts) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 0.0,
        ground_clearance: Some(0.04),
        gnss_sats: 20,
        home: None,
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
    });
    assert_eq!(inv_alerts, "\tcrit\tUpside down - Press F3 to flip upright (or use Turtle mode)");

    t.rotation = [0.0, 0.0, 0.0, 1.0];
    let (_, _, disarmed_alerts) = dji_text(DjiOsdInput {
        variant: DjiVariant::Avata2,
        telemetry: &t,
        altitude: 0.0,
        ground_clearance: Some(0.04),
        gnss_sats: 20,
        home: None,
        wide: true,
        digital: true,
        session_secs: 0,
        gimbal_ladder: true,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: Some(false),
        mode_toast: None,
        gimbal_toast: None,
    });
    assert_eq!(disarmed_alerts, "Ready: Press Arm button to take off (F12 > RADIO > CONTROL)\tdisarmed\tDISARMED");
}

fn base_a1_input<'a>(t: &'a DjiTelemetry) -> A1OsdInput<'a> {
    A1OsdInput {
        telemetry: t,
        altitude: 42.0,
        ground_clearance: Some(3.2),
        gnss_sats: 22,
        home: Some([0.0, 50.0]),
        wide: true,
        digital: true,
        session_secs: 120,
        player_marker: false,
        pilot_pos: None,
        rc_connected: true,
        rc_needs_setup: false,
        radio_only: false,
        arm_bound: true,
        gamepad: false,
        pad_holds: false,
        arm_toast: None,
        mode_toast: None,
        gimbal_toast: None,
        rth_state: 0,
    }
}

#[test]
fn camera_mode_letters_and_recording_time() {
    let mut t = base_telem();
    t.flags = FLAG_ARMED | FLAG_MODE_ANGLE;
    t.rec_seconds = None;
    for (speed, letter) in [(0, "C"), (1, "N"), (2, "S")] {
        t.camera_mode = Some(speed);
        let (_, a1, _) = a1_text(base_a1_input(&t));
        let f: Vec<&str> = a1.split('\t').collect();
        assert_eq!((f[0], f[1]), ("freemotion", letter));
        assert_eq!(f[17], "", "armed is not recording");
    }
    t.rec_seconds = Some(125);
    let (_, a1, _) = a1_text(base_a1_input(&t));
    assert_eq!(a1.split('\t').nth(17), Some("02:05"));
}

#[test]
fn zoom_reads_like_a_dji() {
    for (zoom, text) in [(1.0, "1x"), (1.04, "1x"), (2.44, "2.4x"), (6.96, "7x"), (10.0, "10x")] {
        assert_eq!(dji::zoom_text(Some(zoom)), text);
        let mut t = base_telem();
        t.zoom = Some(zoom);
        assert_eq!(a1_text(base_a1_input(&t)).1.split('\t').nth(27), Some(text));
    }
}

#[test]
fn a1_freemotion_vs_fpv_and_player_marker_dedup() {
    // Angle mode -> FreeMotion theme, [N], OA ok, home_str populated when player_marker == false
    let mut t = base_telem();
    t.flags = FLAG_ARMED | FLAG_MODE_ANGLE;
    let (tag, payload, alerts) = a1_text(base_a1_input(&t));
    assert_eq!(tag, "a1");
    let f: Vec<&str> = payload.split('\t').collect();
    assert_eq!(f.len(), 28);
    assert_eq!(f[27], "", "no zoom outside camera mode");
    assert_eq!(f[0], "freemotion");
    assert_eq!(f[1], "N");
    assert_eq!(f[4], "100m");
    assert_eq!(f[6], "3.2m"); // < 10m downward sensing active
    assert_eq!(f[7], "0"); // amber warning (< 10m, >= 1.5m)
    assert_eq!(f[16], "ok");
    assert_eq!(f[26], "L"); // home directly left when player_marker == false
    let a: Vec<&str> = alerts.split('\t').collect();
    assert_eq!(a.len(), 7);
    assert_eq!(a[0], "ok");
    assert_eq!(a[1], "IN FLIGHT");

    // Acro mode -> FPV theme, [S], OA off, player_marker == true suppresses duplicate home_str
    t.flags = FLAG_ARMED;
    let mut inp = base_a1_input(&t);
    inp.player_marker = true;
    inp.ground_clearance = Some(1.1);
    inp.gnss_sats = 4;
    let (_, payload_fpv, _) = a1_text(inp);
    let ff: Vec<&str> = payload_fpv.split('\t').collect();
    assert_eq!(ff[0], "fpv");
    assert_eq!(ff[1], "S");
    assert_eq!(ff[4], "--m"); // GNSS < 6 -> D --m
    assert_eq!(ff[6], "1.1m");
    assert_eq!(ff[7], "1"); // red critical (< 1.5m)
    assert_eq!(ff[16], "off");
    assert_eq!(ff[26], ""); // no duplicate home point when player_marker is ON
}

#[test]
fn a1_alerts_critical_caution_info_and_toasts() {
    // 1. Critical: Controller disconnected
    let mut t = base_telem();
    let mut inp = base_a1_input(&t);
    inp.rc_connected = false;
    inp.radio_only = true;
    let (_, _, alerts) = a1_text(inp);
    let a: Vec<&str> = alerts.split('\t').collect();
    assert_eq!(a[0], "crit");
    assert_eq!(a[1], "NO CONTROLLER");
    assert!(a[4].contains("No controller detected"));

    // 2. Caution: Low battery (cell_voltage 3.55, 25% remaining -> batt_state == 1)
    t.cell_voltage = 3.55;
    t.mah_drawn = 980.0;
    let (_, _, alerts_low) = a1_text(base_a1_input(&t));
    let al: Vec<&str> = alerts_low.split('\t').collect();
    assert_eq!(al[0], "warn");
    assert_eq!(al[1], "LOW BATTERY");
    assert!(al[3].contains("Low battery"));
    assert_eq!(al[4], "");

    // 3. Info: RTH climbing + gimbal toast
    t.cell_voltage = 3.97;
    t.mah_drawn = 260.0;
    let mut inp_rth = base_a1_input(&t);
    inp_rth.rth_state = 1;
    inp_rth.gimbal_toast = Some(25);
    let (_, _, alerts_rth) = a1_text(inp_rth);
    let ar: Vec<&str> = alerts_rth.split('\t').collect();
    assert_eq!(ar[0], "ok");
    assert_eq!(ar[1], "RETURNING TO HOME");
    assert!(ar[2].contains("Climbing to safe RTH altitude"));
    assert_eq!(ar[5], "neutral");
    assert_eq!(ar[6], "25°");

    // 4. Disarmed ready info + disarmed toast
    t.flags = FLAG_ON_GROUND;
    let mut inp_dis = base_a1_input(&t);
    inp_dis.arm_toast = Some(false);
    let (_, _, alerts_dis) = a1_text(inp_dis);
    let ad: Vec<&str> = alerts_dis.split('\t').collect();
    assert_eq!(ad[0], "ok");
    assert_eq!(ad[1], "READY TO TAKE OFF");
    assert!(ad[2].contains("Press Arm button"));
    assert_eq!(ad[5], "disarmed");
    assert_eq!(ad[6], "DISARMED");
}

#[test]
fn a_radio_that_waits_for_the_gamepad_says_how_to_take_over() {
    let mut t = base_telem();
    let alerts = |t: &bridge::DjiTelemetry, pad_holds| {
        dji_text(DjiOsdInput {
            variant: DjiVariant::Avata2,
            telemetry: t,
            altitude: 3.0,
            ground_clearance: None,
            gnss_sats: 20,
            home: None,
            wide: true,
            digital: true,
            session_secs: 0,
            gimbal_ladder: true,
            player_marker: false,
            pilot_pos: None,
            rc_connected: true,
            rc_needs_setup: false,
            radio_only: false,
            arm_bound: true,
            gamepad: true,
            pad_holds,
            arm_toast: None,
            mode_toast: None,
            gimbal_toast: None,
        })
        .2
    };
    assert!(alerts(&t, true).contains(dji::PAD_HOLDS));
    assert!(!alerts(&t, false).contains(dji::PAD_HOLDS));
    t.flags |= FLAG_CRASHED;
    assert!(!alerts(&t, true).contains(dji::PAD_HOLDS), "a crash matters more");
}

#[test]
fn a_radio_without_an_arm_switch_says_how_to_arm() {
    let keys = ["F2", "F3", "F1", "R", "F12"];
    for hint in [dji::arm_hint(false, false, "F12"), dji::sticks_low("F12")] {
        assert!(hint.contains("yaw right") && hint.contains("bind Arm in F12"));
        assert!(hint.len() <= 66, "as long as the other hints: {hint}");
    }
    assert!(dji::arm_hint(true, false, "F12").contains("Arm button"));
    assert!(dji::arm_hint(false, true, "F12").contains("Cross"));
    assert!(dji::format_arming_reason("THROTTLE", keys, true).unwrap().contains("yaw right"));
    assert!(dji::format_arming_reason("THROTTLE", keys, false).unwrap().contains("press Arm"));
}
