//! Offline test of the combo rules, from the project root:
//!   rustc --edition 2021 --crate-type rlib --crate-name libm tools/test-tricks-libm.rs -o build/liblibm.rlib
//!   rustc --edition 2021 --test --extern libm=build/liblibm.rlib tools/test-tricks.rs -o build/test-tricks.exe
//!   build/test-tricks.exe
#![allow(dead_code)]
extern crate alloc;

#[path = "../mod/src/tricks.rs"]
mod tricks;

use tricks::{Combo, Phase, Surroundings, Trick, TrickTracker};

const IDENTITY: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

fn tick_for(c: &mut Combo, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        c.tick(0.05);
        t += 0.05;
    }
}

/// The worked example in design/combo-system.md: Split-S 250, Roll 100, 2 s skim 100,
/// Power Loop near a wall 625 = 1,075 x4 = 4,300.
#[test]
fn worked_example_scores_4300() {
    let mut c = Combo::new();
    c.land(Trick::SplitS, None, 12.0);
    tick_for(&mut c, 1.2);
    c.land(Trick::Roll, None, 12.0);
    tick_for(&mut c, 0.5);
    // Skim: 0.3 s to qualify, then on to 2 s.
    let mut s = 0.0;
    while s < 2.0 - 1e-4 {
        s += 0.05;
        c.tick(0.05);
        c.skim(0.05, s);
    }
    c.end_skim();
    tick_for(&mut c, 0.5);
    c.land(Trick::PowerLoop, Some(2.0), 12.0);
    assert_eq!(c.multiplier(), 4);
    assert!((c.points() - 1075.0).abs() < 3.0, "points {}", c.points());
    let score = c.score();
    assert!((4290..=4310).contains(&score), "score {score}");
}

#[test]
fn repeats_score_less_and_add_no_multiplier() {
    let mut c = Combo::new();
    for _ in 0..3 {
        c.land(Trick::Roll, None, 10.0);
        tick_for(&mut c, 1.5);
    }
    assert_eq!(c.multiplier(), 1);
    assert_eq!(c.score(), 175); // 100 + 50 + 25
}

#[test]
fn quick_repeat_is_a_double_then_triple() {
    let mut c = Combo::new();
    c.land(Trick::Roll, None, 10.0);
    tick_for(&mut c, 0.5);
    c.land(Trick::Roll, None, 10.0);
    assert_eq!(c.score(), 250);
    tick_for(&mut c, 0.5);
    c.land(Trick::Roll, None, 10.0);
    assert_eq!(c.score(), 400);
    assert!(c.payload().unwrap().contains("|Triple Roll|"));
}

#[test]
fn bonuses_stack() {
    let mut c = Combo::new();
    c.land(Trick::MattyFlip, Some(1.0), 25.0);
    assert_eq!(c.score(), 750); // 500 x 1.5
}

#[test]
fn timer_runs_out_and_banks() {
    let mut c = Combo::new();
    c.land(Trick::SplitS, None, 10.0);
    tick_for(&mut c, 2.8);
    assert_eq!(c.phase(), Phase::Live);
    tick_for(&mut c, 0.3);
    assert_eq!(c.phase(), Phase::Bank);
    assert_eq!(c.session(), 250);
    assert_eq!(c.best(), 250);
    assert!(!c.live());
    tick_for(&mut c, 2.1);
    assert_eq!(c.phase(), Phase::Idle);
}

#[test]
fn skimming_holds_the_timer() {
    let mut c = Combo::new();
    c.land(Trick::Roll, None, 10.0);
    let mut s = 0.0;
    while s < 6.0 {
        s += 0.05;
        c.tick(0.05);
        c.skim(0.05, s);
    }
    assert_eq!(c.phase(), Phase::Live);
    assert_eq!(c.multiplier(), 2);
}

#[test]
fn bail_loses_the_combo() {
    let mut c = Combo::new();
    c.land(Trick::PowerLoop, None, 10.0);
    c.bail();
    assert_eq!(c.phase(), Phase::Bail);
    assert_eq!(c.session(), 0);
    assert!(c.payload().unwrap().starts_with("trick:3|1|500|"));
}

#[test]
fn cancel_is_quiet() {
    let mut c = Combo::new();
    c.land(Trick::Roll, None, 10.0);
    c.cancel();
    assert_eq!(c.phase(), Phase::Idle);
    assert_eq!(c.session(), 0);
    assert!(c.payload().is_none());
}

#[test]
fn multiplier_caps_at_ten() {
    let mut c = Combo::new();
    for t in [
        Trick::Roll, Trick::FrontFlip, Trick::BackFlip, Trick::SplitS, Trick::InvertedYaw,
        Trick::PowerDive, Trick::PowerLoop, Trick::MattyFlip, Trick::Gap,
    ] {
        c.land(t, None, 10.0);
        tick_for(&mut c, 1.1);
    }
    c.skim(0.05, 0.5);
    assert_eq!(c.multiplier(), 10);
}

#[test]
fn list_shows_the_last_four_as_sheet_keys() {
    let mut c = Combo::new();
    for t in [Trick::SplitS, Trick::Roll, Trick::Gap, Trick::PowerLoop] {
        c.land(t, None, 10.0);
        tick_for(&mut c, 1.1);
    }
    c.land(Trick::BackFlip, None, 10.0);
    tick_for(&mut c, 0.5);
    c.land(Trick::BackFlip, None, 10.0); // within a second: Double
    let p = c.payload().unwrap();
    assert!(p.contains("|roll:1,gap:1,power-loop:1,flip:2|Double Back Flip|"), "{p}");
    assert!(p.ends_with("|1"), "one older entry: {p}");
    assert!(p.starts_with("trick:1|5|"), "{p}");
    assert!(!p.contains('…'));
}

#[test]
fn score_outlasts_the_combo_then_hides() {
    let mut c = Combo::new();
    c.land(Trick::PowerLoop, None, 10.0);
    tick_for(&mut c, 3.1); // banks
    assert_eq!(c.phase(), Phase::Bank);
    tick_for(&mut c, 2.1); // bank callout over
    assert_eq!(c.phase(), Phase::Idle);
    let p = c.payload().unwrap();
    let f: Vec<&str> = p.split('|').collect();
    assert_eq!(f[0], "trick:0");
    assert_eq!(f[7], "500"); // session
    assert_eq!(f[10], "100"); // score fully shown
    tick_for(&mut c, 4.0);
    assert!(c.payload().is_none(), "score should have hidden");
}

#[test]
fn gap_needs_both_sides() {
    let at = [0.0, 0.0, 10.0];
    let vel = [0.0, 12.0, 0.0];
    let both = Surroundings::from_points(&[[1.0, 0.0, 10.0], [-1.2, 0.0, 10.0]], at, vel);
    assert!(both.in_gap);
    assert!((both.nearest.unwrap() - 1.0).abs() < 1e-4);
    let one = Surroundings::from_points(&[[1.0, 0.0, 10.0]], at, vel);
    assert!(!one.in_gap);
    let slow = Surroundings::from_points(&[[1.0, 0.0, 10.0], [-1.2, 0.0, 10.0]], at, [0.0, 2.0, 0.0]);
    assert!(!slow.in_gap);
    // Under a bridge and over a road is a gap too.
    let above = Surroundings::from_points(&[[0.0, 0.0, 11.0], [0.0, 0.0, 9.0]], at, vel);
    assert!(above.in_gap);
}

/// Flight-level: skim low and fast, then crash. The combo bails.
#[test]
fn tracker_skim_then_crash_bails() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(0.8), in_gap: false });
    for _ in 0..40 {
        t.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 14.0, 0.0], 0.8);
    }
    let live = t.format_payload(true).unwrap();
    assert!(live.starts_with("trick:1|1|"), "{live}");
    t.step(0.05, true, false, true, 1, IDENTITY, [0.0; 3], [0.0; 3], 0.5);
    let bailed = t.format_payload(true).unwrap();
    assert!(bailed.starts_with("trick:3|"), "{bailed}");
}

/// Flight-level: skim, then land on purpose. The combo banks.
#[test]
fn tracker_landing_banks() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(0.8), in_gap: false });
    for _ in 0..40 {
        t.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 14.0, 0.0], 3.0);
    }
    t.set_surroundings(Surroundings { nearest: Some(10.0), in_gap: false });
    t.step(0.05, true, true, false, 0, IDENTITY, [0.0; 3], [0.0; 3], 0.0);
    let p = t.format_payload(true).unwrap();
    assert!(p.starts_with("trick:2|1|"), "{p}");
    assert!(t.format_payload(false).is_none());
}

/// Flight-level: a full roll in the air is detected and scored.
#[test]
fn tracker_detects_a_roll() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    // 720 deg/s about the forward axis for 0.5 s = 360 deg, at 20 m height.
    let rate = 720.0_f32.to_radians();
    let mut angle = 0.0_f32;
    for _ in 0..12 {
        let q = [0.0, (angle / 2.0).sin(), 0.0, (angle / 2.0).cos()];
        t.step(0.05, true, false, false, 0, q, [0.0, rate, 0.0], [0.0, 10.0, 0.0], 20.0);
        angle += rate * 0.05;
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Roll|"), "{p}");
}

#[test]
fn tracker_detects_yaw_spin() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    let rate = 720.0_f32.to_radians();
    let mut angle = 0.0_f32;
    for _ in 0..10 {
        let q = [0.0, 0.0, (angle / 2.0).sin(), (angle / 2.0).cos()];
        t.step(0.05, true, false, false, 0, q, [0.0, 0.0, rate], [0.0, 10.0, 0.0], 20.0);
        angle += rate * 0.05;
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Yaw Spin|"), "{p}");
}

#[test]
fn tracker_detects_rewind_without_full_roll() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    let rate = 600.0_f32.to_radians();
    let mut angle = 0.0_f32;
    for _ in 0..6 {
        let q = [0.0, (angle / 2.0).sin(), 0.0, (angle / 2.0).cos()];
        t.step(0.05, true, false, false, 0, q, [0.0, rate, 0.0], [0.0, 10.0, 0.0], 20.0);
        angle += rate * 0.05;
    }
    for _ in 0..6 {
        let q = [0.0, (angle / 2.0).sin(), 0.0, (angle / 2.0).cos()];
        t.step(0.05, true, false, false, 0, q, [0.0, -rate, 0.0], [0.0, 10.0, 0.0], 20.0);
        angle -= rate * 0.05;
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Rewind|"), "{p}");
    assert!(!p.contains("roll:"), "should not double-count Roll: {p}");
}

#[test]
fn tracker_detects_juicy_flick() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    let rate = 500.0_f32.to_radians();
    for _ in 0..3 {
        t.step(0.05, true, false, false, 0, IDENTITY, [0.0, rate, 0.0], [0.0, 12.0, 0.0], 20.0);
    }
    for _ in 0..3 {
        t.step(0.05, true, false, false, 0, IDENTITY, [0.0, -rate, 0.0], [0.0, 12.0, 0.0], 20.0);
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Juicy Flick|"), "{p}");
}

#[test]
fn tracker_detects_barani() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    let pitch_rate = (-720.0_f32).to_radians();
    let yaw_rate = 380.0_f32.to_radians();
    for _ in 0..10 {
        t.step(0.05, true, false, false, 0, IDENTITY, [pitch_rate, 0.0, yaw_rate], [0.0, 10.0, 0.0], 20.0);
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Barani|"), "{p}");
}

#[test]
fn tracker_detects_stall() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    for _ in 0..4 {
        t.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 14.0, 4.0], 20.0);
    }
    for _ in 0..8 {
        t.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 0.8, 0.0], 22.0);
    }
    t.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 1.0, -3.0], 21.5);
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Stall|"), "{p}");
}

#[test]
fn tracker_detects_wall_ride() {
    let mut t = TrickTracker::new();
    // 90 deg roll so body_up[2] ~ 0 (< 0.65), close to wall (< 2.2 m), speed >= 10 m/s.
    let s = (45.0_f32.to_radians()).sin();
    let q_banked = [0.0, s, 0.0, s];
    t.set_surroundings(Surroundings { nearest: Some(1.6), in_gap: false });
    for _ in 0..14 {
        t.step(0.05, true, false, false, 0, q_banked, [0.0; 3], [0.0, 14.0, 0.0], 10.0);
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Wall Ride|"), "{p}");
}

#[test]
fn tracker_detects_building_dive_vs_power_dive() {
    let mut near = TrickTracker::new();
    near.set_surroundings(Surroundings { nearest: Some(4.0), in_gap: false });
    for _ in 0..20 {
        near.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 2.0, -20.0], 50.0);
    }
    near.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 15.0, -1.0], 10.0);
    assert!(near.format_payload(true).unwrap().contains("|Building Dive|"));

    let mut open = TrickTracker::new();
    open.set_surroundings(Surroundings { nearest: Some(25.0), in_gap: false });
    for _ in 0..20 {
        open.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 2.0, -20.0], 50.0);
    }
    open.step(0.05, true, false, false, 0, IDENTITY, [0.0; 3], [0.0, 15.0, -1.0], 10.0);
    assert!(open.format_payload(true).unwrap().contains("|Power Dive|"));
}

#[test]
fn tracker_detects_forward_matty_flip() {
    let mut t = TrickTracker::new();
    t.set_surroundings(Surroundings { nearest: Some(30.0), in_gap: false });
    let rate = (-720.0_f32).to_radians();
    for _ in 0..10 {
        t.step(0.05, true, false, false, 0, IDENTITY, [rate, 0.0, 0.0], [0.0, -4.0, 0.0], 20.0);
    }
    let p = t.format_payload(true).unwrap();
    assert!(p.contains("|Matty Flip|"), "{p}");
}
