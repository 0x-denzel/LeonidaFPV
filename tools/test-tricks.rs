//! Offline test of the combo rules, from the project root:
//!   rustc --edition 2021 --crate-type rlib --crate-name libm tools/test-tricks-libm.rs -o build/liblibm.rlib
//!   rustc --edition 2021 --test --extern libm=build/liblibm.rlib tools/test-tricks.rs -o build/test-tricks.exe
//!   build/test-tricks.exe
#![allow(dead_code)]
extern crate alloc;

#[path = "../mod/src/tricks.rs"]
mod tricks;

use tricks::Trick::*;
use tricks::{Car, Combo, Phase, Pose, Surroundings, Trick, TrickTracker};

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

const LEFT: [f32; 3] = [-1.0, 0.0, 0.0];
const RIGHT: [f32; 3] = [1.0, 0.0, 0.0];

#[test]
fn surroundings_tell_walls_from_ground() {
    let (at, v) = ([0.0; 3], [0.0, 10.0, 0.0]);
    let sides = |x: f32| Surroundings::from_hits([([x, 0.0, 0.0], LEFT), ([-1.2, 0.0, 0.0], RIGHT)].into_iter(), at, v).sides.len();
    assert_eq!((sides(1.0), sides(3.0)), (2, 1));
    let s = Surroundings::from_hits([([2.0, 0.0, 0.0], LEFT), ([0.0, 0.0, -1.0], [0.0, 0.0, 1.0])].into_iter(), at, v);
    assert_eq!((s.wall, s.nearest), (Some(2.0), Some(1.0)));
    // The beach: sand at the left, a dune at the right, and a trunk.
    let beach = [([-0.7, 0.0, -0.7], [0.1, 0.0, 0.99]), ([1.0, 0.0, 0.0], [-0.5, 0.0, 0.86]), ([1.2, 0.0, 0.0], [-1.0, 0.0, 0.05])];
    assert_eq!(Surroundings::from_hits(beach.into_iter(), at, v).sides.len(), 1);
    // Too slow for a gap.
    assert!(Surroundings::from_hits([([1.0, 0.0, 0.0], LEFT)].into_iter(), at, [0.0, 2.0, 0.0]).sides.is_empty());
}

/// A flight: turns about the drone's own axes at a rate, moving as told. The flights below are
/// Vice City FPV's (tests/tricks_check.cpp, GPL-3.0).
struct Flight {
    t: TrickTracker,
    p: Pose,
    about: Surroundings,
    /// m/s2 along its up axis, against its weight. None: the velocity stays as it is.
    thrust: Option<f32>,
}

impl Flight {
    fn new() -> Self {
        Flight {
            t: TrickTracker::new(),
            p: Pose {
                armed: true, on_ground: false, crashed: false, hit: false, tap: None, rotation: [0.0, 0.0, 0.0, 1.0],
                spin: [0.0; 3], velocity: [0.0, 8.0, 0.0], position: [0.0, 0.0, 50.0], altitude: 50.0, throttle: 0.0,
                uptilt: 0.0, surface: None, edge: false, perch: false,
            },
            about: Surroundings::none(),
            thrust: None,
        }
    }
    fn high(h: f32) -> Self {
        let mut f = Self::new();
        f.p.position[2] = h;
        f.p.altitude = h;
        f
    }
    fn axis(&self, i: usize) -> [f32; 3] {
        let [x, y, z, w] = self.p.rotation;
        [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
            [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
            [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
        ][i]
    }
    /// Pitch, roll, yaw in degrees a second.
    fn fly(&mut self, seconds: f32, pitch: f32, roll: f32, yaw: f32) -> &mut Self {
        const DT: f32 = 1.0 / 60.0;
        let mut s = 0.0;
        while s < seconds {
            if let Some(t) = self.thrust {
                let up = self.axis(2);
                for i in 0..3 {
                    self.p.velocity[i] += (up[i] * t - if i == 2 { 9.81 } else { 0.0 }) * DT;
                }
            }
            let w = [pitch.to_radians(), roll.to_radians(), yaw.to_radians()];
            let axes = [self.axis(0), self.axis(1), self.axis(2)];
            for i in 0..3 {
                self.p.spin[i] = (0..3).map(|k| axes[k][i] * w[k]).sum();
            }
            let q = self.p.rotation;
            let d = [
                q[3] * w[0] + q[1] * w[2] - q[2] * w[1], q[3] * w[1] - q[0] * w[2] + q[2] * w[0],
                q[3] * w[2] + q[0] * w[1] - q[1] * w[0], -q[0] * w[0] - q[1] * w[1] - q[2] * w[2],
            ];
            for i in 0..4 {
                self.p.rotation[i] += d[i] * DT / 2.0;
            }
            let n = self.p.rotation.iter().map(|c| c * c).sum::<f32>().sqrt();
            self.p.rotation = self.p.rotation.map(|c| c / n);
            for i in 0..3 {
                self.p.position[i] += self.p.velocity[i] * DT;
            }
            self.p.altitude += self.p.velocity[2] * DT;
            self.t.set_surroundings(self.about.clone());
            self.t.step(DT, &self.p);
            s += DT;
        }
        self
    }
    fn calm(&mut self, seconds: f32) -> &mut Self {
        self.fly(seconds, 0.0, 0.0, 0.0)
    }
    fn vy(&mut self, v: f32) -> &mut Self {
        self.p.velocity[1] = v;
        self
    }
    fn vz(&mut self, v: f32) -> &mut Self {
        self.p.velocity[2] = v;
        self
    }
    fn take(&mut self) -> Vec<Trick> {
        std::mem::take(&mut self.t.landed)
    }
    #[track_caller]
    fn made(&mut self, want: &[Trick]) -> &mut Self {
        assert_eq!(self.take(), want);
        self
    }
}

fn count(l: &[Trick], t: Trick) -> usize {
    l.iter().filter(|x| **x == t).count()
}

#[test]
fn flips_and_rolls() {
    let mut f = Flight::new();
    f.calm(1.0).fly(0.75, 0.0, 490.0, 0.0).calm(1.0).made(&[Roll]);
    f.fly(0.4, 0.0, 900.0, 0.0).calm(1.0).made(&[SnapRoll]);
    f.fly(0.75, 490.0, 0.0, 0.0).calm(1.0).made(&[BackFlip]);
    f.fly(0.75, -490.0, 0.0, 0.0).calm(1.0).made(&[FrontFlip]);
    for wait in [0.0, 0.1] {
        let mut f = Flight::new();
        f.vy(12.0).calm(1.0).fly(0.6, -600.0, 0.0, 0.0).calm(wait).fly(0.6, -600.0, 0.0, 0.0).calm(1.0).made(&[FrontFlip, FrontFlip]);
    }
    // Five rolls in a row: one turn, longer than a Rubik's Cube may take. This once froze their game.
    let mut f = Flight::new();
    let l = f.calm(1.0).fly(3.7, 0.0, 600.0, 0.0).calm(1.0).take();
    assert!(!l.is_empty() && l.iter().all(|t| matches!(t, Roll | SnapRoll)), "{l:?}");
}

#[test]
fn immelmann_is_not_a_split_s() {
    let immel = |pull: f32, hold: f32, roll: f32, climb: f32, way: f32| {
        let mut f = Flight::new();
        f.calm(1.0).vz(climb / pull).fly(pull, 180.0 / pull, 0.0, 0.0);
        f.vy(-8.0).vz(0.0).calm(hold).fly(roll, 0.0, way * 180.0 / roll, 0.0).calm(1.0).take()
    };
    for way in [1.0, -1.0] {
        assert_eq!(immel(0.6, 0.05, 0.35, 6.0, way), [Immelmann]);
        assert_eq!(immel(1.6, 0.4, 1.0, 12.0, way), [Immelmann]);
        assert_eq!(immel(0.9, 0.1, 0.5, 8.0, way), [Immelmann]);
        assert!(immel(0.6, 0.05, 0.35, 1.0, way).is_empty()); // hardly higher
    }
    let mut s = Flight::new();
    s.calm(1.0).fly(0.4, 0.0, 450.0, 0.0).vz(-8.0).fly(0.8, 225.0, 0.0, 0.0).vz(0.0).calm(1.0).made(&[SplitS]);
    // A loop with a whole roll at its top is neither.
    let mut r = Flight::new();
    let l = r.calm(1.0).vz(8.0).fly(0.8, 225.0, 0.0, 0.0).fly(0.6, 0.0, 600.0, 0.0).vz(-8.0).fly(0.8, 225.0, 0.0, 0.0).vz(0.0).calm(1.0).take();
    assert_eq!(count(&l, Immelmann) + count(&l, SplitS), 0, "{l:?}");
    // What follows one is no Rewind.
    let mut i = Flight::new();
    i.calm(1.0).vz(10.0).fly(0.6, 300.0, 0.0, 0.0).vz(0.0).fly(0.4, 0.0, 450.0, 0.0).calm(0.1).fly(0.8, 0.0, -450.0, 0.0).calm(1.0);
    let l = i.take();
    assert!(l.first() == Some(&Immelmann) && count(&l, Rewind) == 0, "{l:?}");
}

#[test]
fn split_s_slow_and_off_a_roof() {
    let mut g = Flight::new();
    g.calm(1.0);
    g.p.altitude = 4.0;
    g.fly(0.4, 0.0, 450.0, 0.0).vz(-8.0).fly(0.2, 257.0, 0.0, 0.0);
    g.p.altitude = 40.0;
    g.fly(0.5, 257.0, 0.0, 0.0).vz(0.0).calm(1.0).made(&[SplitS]);
    let mut f = Flight::new();
    f.calm(1.0).fly(0.9, 0.0, 200.0, 0.0).vz(-0.5).calm(1.2).vz(-1.0).fly(0.9, 200.0, 0.0, 0.0);
    f.vz(-2.0).calm(0.4).vz(-6.0).calm(0.5).vz(0.0).calm(1.0).made(&[SplitS]);
    // Flown upside down for long, then turned back the same way.
    let mut g = Flight::new();
    g.calm(1.0).fly(0.9, 0.0, 200.0, 0.0).calm(2.0).fly(0.9, 0.0, -200.0, 0.0).calm(1.0).made(&[]);
    // A hard banked turn.
    let mut t = Flight::new();
    t.calm(1.0).fly(0.2, 0.0, 350.0, 0.0).fly(4.0, 85.0, 0.0, -31.0).fly(0.2, 0.0, -350.0, 0.0).calm(1.0).made(&[]);
}

#[test]
fn slides_and_grinds() {
    let slide = |parts: &[(f32, bool)], lean: f32| {
        let mut f = Flight::new();
        f.calm(1.0);
        if lean != 0.0 {
            f.fly(0.2, 0.0, lean / 0.2, 0.0);
        }
        f.p.throttle = -1.0;
        f.p.on_ground = true;
        f.p.altitude = 0.0;
        f.p.surface = Some(0.05);
        for &(s, edge) in parts {
            f.p.edge = edge;
            f.calm(s);
        }
        f.p.on_ground = false;
        f.p.surface = None;
        f.p.edge = false;
        f.p.throttle = 0.0;
        f.p.altitude = 3.0;
        f.calm(1.0).take()
    };
    assert_eq!(slide(&[(1.0, false)], 0.0), [Slide]);
    assert_eq!(slide(&[(1.0, true)], 0.0), [Grind]);
    assert!(slide(&[(0.3, true)], 0.0).is_empty());
    assert_eq!(slide(&[(0.6, false), (0.6, true)], 0.0), [Slide, Grind]);
    assert_eq!(slide(&[(0.5, false), (0.1, true), (0.4, false)], 0.0), [Slide]); // over a gap
    assert_eq!(slide(&[(0.5, true), (0.3, false), (0.5, true)], 0.0), [Grind]); // one for each slide
    assert_eq!(slide(&[(1.0, true)], 45.0), [Grind]); // it hangs over the edge
    assert!(slide(&[(1.0, false)], 45.0).is_empty());

    // The combo is banked where the slide ends, not where it touches down.
    let mut f = Flight::new();
    f.vy(6.0).calm(0.5);
    f.t.combo().land(Roll, None, 5.0);
    f.p.throttle = -1.0;
    f.calm(1.0).made(&[]); // a throttle chop in free air
    f.p.altitude = 0.05;
    f.p.surface = Some(0.05);
    f.p.on_ground = true;
    f.calm(0.3).made(&[]);
    assert_eq!(f.t.combo().phase(), Phase::Live);
    f.calm(0.2).made(&[Slide]);
    f.vy(3.0).calm(0.5).made(&[]);
    assert_eq!(f.t.combo().phase(), Phase::Live);
    f.vy(0.0).calm(0.2);
    assert_eq!(f.t.combo().phase(), Phase::Bank);
    assert_eq!(f.t.combo().session(), 700); // (100 + 250) x 2
    f.vy(8.0).calm(1.0).made(&[]); // carried off from a rest

    // Disarmed, under a truck: its floor is above.
    let mut g = Flight::new();
    g.calm(0.5);
    g.p.armed = false;
    g.p.surface = Some(0.4);
    g.calm(0.5).made(&[Slide]);
    // An ordinary landing.
    let mut h = Flight::new();
    h.vy(6.0).calm(0.5);
    h.p.throttle = -1.0;
    h.p.surface = Some(0.05);
    h.p.on_ground = true;
    for v in [6.0, 5.0, 4.0, 3.0, 2.0, 1.0] {
        h.vy(v).calm(0.06);
    }
    h.vy(0.0).calm(0.5).made(&[]);
}

#[test]
fn dives() {
    let mut f = Flight::high(90.0);
    f.calm(1.0).fly(0.3, 230.0, 0.0, 0.0).vy(-2.0).vz(-11.0).calm(1.2).vz(-18.0).calm(1.0).fly(0.3, -200.0, 0.0, 0.0).vz(-2.0).calm(1.0).made(&[BackwardsDive]);
    let mut g = Flight::high(90.0); // flat: it only falls
    g.calm(1.0).vy(0.0).vz(-11.0).calm(1.5).vz(0.0).calm(1.0).made(&[]);

    let mut f = Flight::new();
    let mut dive = |beside: f32| {
        f.p.altitude = 90.0;
        f.vz(-20.0);
        f.about = Surroundings { nearest: Some(5.0), wall: Some(5.0), ..Surroundings::none() };
        f.calm(beside);
        f.about = Surroundings::none();
        f.calm(1.2 - beside).vz(0.0).calm(1.5).take()
    };
    assert_eq!(dive(0.8), [BuildingDive]);
    assert_eq!(dive(0.1), [PowerDive]);
}

#[test]
fn orbits() {
    // Sideways round a point that stays ahead. `off`: degrees the nose points beside it.
    let circle = |radius: f32, rate: f32, degrees: f32, off: f32, nose: f32| {
        let mut f = Flight::new();
        f.vy(0.0).calm(0.5);
        let mut at = 0.0f32;
        while at < degrees {
            let a = ((at + 0.5) * rate.signum() - off).to_radians();
            let v = radius * rate.to_radians();
            f.p.velocity = [v * a.cos(), v * a.sin(), 0.0];
            f.fly(0.001, 0.0, 0.0, nose);
            at += rate.abs() / 60.0;
        }
        f.p.velocity = [0.0; 3];
        f.calm(1.0).take()
    };
    assert_eq!(circle(8.0, 60.0, 375.0, 0.0, 60.0), [Orbit]);
    assert_eq!(circle(5.0, -90.0, 375.0, 0.0, -90.0), [Orbit]);
    assert_eq!(circle(8.0, 60.0, 375.0, 12.0, 60.0), [Orbit]);
    assert!(circle(8.0, 60.0, 250.0, 0.0, 60.0).is_empty()); // not all the way round
    assert!(circle(8.0, 60.0, 375.0, 0.0, -60.0).is_empty()); // looking away
    assert!(circle(8.0, 60.0, 375.0, 45.0, 60.0).is_empty());
    // A racing turn in a circle.
    let mut g = Flight::new();
    for a in 0..400 {
        let a = (a as f32).to_radians();
        g.p.velocity = [-10.0 * a.sin(), 10.0 * a.cos(), 0.0];
        g.fly(0.001, 0.0, 0.0, 60.0);
    }
    g.made(&[]);
}

#[test]
fn trippy_spin_and_inverted_yaw() {
    let circle = |over: f32| {
        let (radius, rate) = (6.0f32, 150.0f32);
        let mut f = Flight::new();
        f.calm(1.0).fly(0.3, 0.0, over / 0.3, 0.0);
        let (mut at, mut s, w, tilt) = (-90.0f32, 0.0f32, rate.to_radians(), over.to_radians());
        while s < 360.0 / rate {
            let a = at.to_radians();
            f.p.velocity[0] = -a.sin() * radius * w;
            f.p.velocity[1] = a.cos() * radius * w;
            f.fly(1.0 / 60.0, -rate * tilt.sin(), 0.0, rate * tilt.cos());
            s += 1.0 / 60.0;
            at += rate / 60.0;
        }
        f.p.velocity[0] = 0.0;
        f.fly(0.3, 0.0, -over / 0.3, 0.0).calm(1.0).take()
    };
    for over in [150.0, 180.0, 120.0] {
        let l = circle(over);
        assert_eq!((count(&l, TrippySpin), count(&l, InvertedYaw), count(&l, Orbit)), (1, 0, 0), "{over}: {l:?}");
    }
    let l = circle(30.0);
    assert_eq!((count(&l, Orbit), count(&l, TrippySpin)), (1, 0), "{l:?}");
    let mut y = Flight::new();
    let l = y.calm(1.0).fly(0.4, 0.0, 450.0, 0.0).fly(0.9, 0.0, 0.0, 400.0).fly(0.4, 0.0, 450.0, 0.0).calm(1.0).take();
    assert!(count(&l, TrippySpin) == 0 && count(&l, InvertedYaw) > 0, "{l:?}");
}

#[test]
fn vanny_roll() {
    let vanny = |first: f32, roll: f32, second: f32, wait: f32| {
        let mut f = Flight::new();
        f.vy(12.0).calm(1.0).fly(0.4, 0.0, 0.0, first / 0.4).calm(wait).fly(0.6, 0.0, roll / 0.6, 0.0).calm(wait);
        count(&f.fly(0.4, 0.0, 0.0, second / 0.4).calm(1.0).take(), VannyRoll)
    };
    assert_eq!((vanny(180.0, 360.0, 180.0, 0.15), vanny(-180.0, 360.0, -180.0, 0.3), vanny(170.0, -360.0, 200.0, 0.2)), (1, 1, 1));
    assert_eq!((vanny(180.0, 360.0, -180.0, 0.15), vanny(180.0, 0.0, 180.0, 0.15)), (0, 0));
    assert_eq!((vanny(60.0, 360.0, 180.0, 0.15), vanny(180.0, 360.0, 180.0, 2.0)), (0, 0));
}

/// An uptilted camera: the drone leans as far forward, and rolls and spins about the camera's axes.
#[test]
fn uptilted_cameras_roll_and_spin() {
    for tilt in [20.0f32, 35.0, 50.0, 65.0] {
        let (c, s) = (tilt.to_radians().cos(), tilt.to_radians().sin());
        let leaned = || {
            let mut f = Flight::new();
            f.p.uptilt = tilt;
            f.p.rotation = [-(tilt / 2.0).to_radians().sin(), 0.0, 0.0, (tilt / 2.0).to_radians().cos()];
            f.vy(14.0).calm(1.0);
            f
        };
        let roll = |f: &mut Flight, deg: f32, rate: f32| { f.fly(deg.abs() / rate, 0.0, (rate * c).copysign(deg), (rate * s).copysign(deg)); };
        let spin = |f: &mut Flight, deg: f32, rate: f32| { f.fly(deg.abs() / rate, 0.0, -(rate * s).copysign(deg), (rate * c).copysign(deg)); };
        for way in [1.0, -1.0] {
            let mut f = leaned();
            roll(&mut f, 360.0 * way, 500.0);
            f.calm(1.0).made(&[Roll]);
            spin(&mut f, 360.0 * way, 400.0);
            f.calm(1.0).made(&[YawSpin]);
            f.fly(0.72, 0.0, 500.0 * way, 0.0).calm(1.0).made(&[Roll]); // without the mix, as before
            let mut v = leaned();
            spin(&mut v, 180.0 * way, 450.0);
            v.calm(0.15);
            roll(&mut v, 360.0, 600.0);
            v.calm(0.15);
            spin(&mut v, 180.0 * way, 450.0);
            assert_eq!(count(&v.calm(1.0).take(), VannyRoll), 1);
        }
        let mut r = leaned();
        roll(&mut r, 180.0, 700.0);
        r.calm(0.05);
        roll(&mut r, -180.0, 700.0);
        r.calm(1.0).made(&[Rewind]);
    }
    // Fast, the nose 65 degrees down: each roll counts, and nothing of it stays for later.
    let mut f = Flight::new();
    f.p.rotation = [-32.5f32.to_radians().sin(), 0.0, 0.0, 32.5f32.to_radians().cos()];
    f.vy(27.0).calm(1.0);
    for _ in 0..3 {
        f.fly(0.64, 0.0, -565.0, 0.0).calm(1.0).made(&[Roll]);
    }
}

#[test]
fn taps() {
    let touch = |kind: Trick, after: f32, crash: bool, land: bool| {
        let mut f = Flight::new();
        f.calm(1.0);
        f.p.tap = Some(kind);
        f.calm(0.04);
        f.p.tap = None;
        f.calm(after);
        if crash {
            f.p.hit = true;
            f.calm(0.02);
            f.p.hit = false;
        }
        if land {
            f.p.on_ground = true;
            f.calm(0.3);
            f.p.on_ground = false;
        }
        f.calm(1.0).take()
    };
    assert_eq!(touch(WallTap, 1.0, false, false), [WallTap]);
    assert_eq!(touch(CeilingTap, 0.1, false, false), [CeilingTap]);
    assert!(touch(WallTap, 0.2, true, false).is_empty()); // it fell off it
    assert!(touch(CeilingTap, 0.2, false, true).is_empty());
}

#[test]
fn perches() {
    // Seconds, speed, on the ground, on something narrow, armed.
    let land = |parts: &[(f32, f32, bool, bool, bool)], air: f32| {
        let mut f = Flight::new();
        f.calm(air);
        for &(s, speed, ground, perch, armed) in parts {
            f.p.on_ground = ground;
            f.p.perch = perch;
            f.p.armed = armed;
            f.p.altitude = if ground { 0.0 } else { 1.0 };
            f.vy(speed).calm(s);
        }
        f.take()
    };
    assert_eq!(land(&[(0.1, 1.5, true, true, true), (0.5, 0.0, true, true, true)], 2.0), [Perch]);
    assert_eq!(land(&[(0.1, 1.5, true, true, true), (3.0, 0.0, true, true, false)], 2.0), [Perch]); // disarmed on it, once
    assert_eq!(land(&[(0.3, 1.0, false, false, false), (0.6, 0.0, true, true, false)], 2.0), [Perch]);
    assert!(land(&[(0.3, 0.0, true, true, true), (1.0, 5.0, false, false, true)], 2.0).is_empty()); // too short
    assert!(land(&[(2.0, 0.0, true, false, true)], 2.0).is_empty()); // an ordinary landing
    assert!(land(&[(0.1, 1.0, true, true, true), (0.3, 1.0, false, true, true), (1.0, 0.0, true, true, true)], 2.0).is_empty()); // it bounced
    assert_eq!(land(&[(0.1, 1.0, true, true, true), (0.05, 1.0, false, true, true), (1.0, 0.0, true, true, true)], 2.0), [Perch]);
    assert!(land(&[(1.0, 0.0, true, true, true)], 0.5).is_empty()); // it only hopped
    // The combo goes on from a perch, and is banked on the ground.
    let mut f = Flight::new();
    f.calm(2.0).fly(0.75, 0.0, 490.0, 0.0).calm(0.3);
    f.p.on_ground = true;
    f.p.perch = true;
    f.vy(0.0).calm(0.6).made(&[Roll, Perch]);
    assert_eq!(f.t.combo().phase(), Phase::Live);
    f.p.perch = false;
    f.calm(0.1);
    assert_eq!(f.t.combo().phase(), Phase::Bank);
}

#[test]
fn loops() {
    let push = |from: f32, to: f32, rate: f32, climb: f32| {
        let mut f = Flight::high(80.0);
        let half = 180.0 / rate;
        f.vy(from).calm(1.0).vz(climb / half).fly(half, -rate, 0.0, 0.0).vy(to).vz(-climb / half).fly(half, -rate, 0.0, 0.0).vz(0.0).calm(1.0).take()
    };
    for rate in [130.0, 300.0] {
        assert_eq!(push(8.0, -8.0, rate, 6.0), [MattyFlip]);
        assert_eq!(push(-8.0, -8.0, rate, 6.0), [BlindLoop]);
        assert_eq!(push(8.0, 8.0, rate, 6.0), [PowerLoop]);
    }
    assert_eq!(push(8.0, 8.0, 480.0, 1.0), [FrontFlip]);
    // Comes straight down at its end, and is caught late.
    let mut f = Flight::high(80.0);
    f.vy(-14.0).calm(1.0).vz(9.0).fly(0.8, -225.0, 0.0, 0.0).vy(-3.0).vz(-9.0).fly(0.75, -225.0, 0.0, 0.0).vy(-12.0).vz(0.0).calm(1.0).made(&[BlindLoop]);
    // A wide loop over four seconds.
    let mut f = Flight::new();
    f.calm(1.0).vz(3.0).fly(1.5, 40.0, 0.0, 0.0).vz(6.0).fly(0.8, 150.0, 0.0, 0.0).vz(-6.0).fly(0.8, 150.0, 0.0, 0.0).vz(-3.0).fly(1.0, 40.0, 0.0, 0.0).vz(0.0).calm(1.0).made(&[PowerLoop]);
    // A long climb and a dive, no turn over the top.
    let mut g = Flight::new();
    g.calm(1.0).vy(2.0).vz(10.0).fly(1.0, 90.0, 0.0, 0.0).calm(1.5).vz(-12.0).fly(2.0, -90.0, 0.0, 0.0).calm(1.0).vy(8.0).vz(-3.0).fly(1.0, 90.0, 0.0, 0.0).vz(0.0).calm(1.0).made(&[]);
}

#[test]
fn rubiks_cubes() {
    let last = |turns: &[(f32, f32)]| {
        let mut f = Flight::new();
        f.vy(2.0).calm(1.0);
        for &(p, r) in turns {
            let rate = |d: f32| if d == 0.0 { 0.0 } else { 700.0f32.copysign(d) };
            f.fly(p.abs().max(r.abs()) / 700.0, rate(p), rate(r), 0.0);
        }
        f.calm(1.0).take()
    };
    for t in [[(-180.0, 0.0), (0.0, 360.0), (-180.0, 0.0)], [(180.0, 0.0), (0.0, -360.0), (180.0, 0.0)], [(0.0, 180.0), (360.0, 0.0), (0.0, 180.0)], [(-195.0, 0.0), (0.0, 350.0), (-170.0, 0.0)]] {
        let l = last(&t);
        assert!(l.len() == 2 && l[1] == RubiksCube, "{t:?}: {l:?}"); // the whole turn in the middle counts by itself
    }
    assert_eq!(count(&last(&[(-180.0, 0.0), (0.0, 360.0)]), RubiksCube), 0);
    for v in [1.0, 12.0] {
        let mut f = Flight::new();
        f.vy(v).calm(1.0).fly(0.3, 0.0, 600.0, 0.0).fly(0.3, 600.0, 0.0, 0.0).fly(0.3, 0.0, -600.0, 0.0).fly(0.3, -600.0, 0.0, 0.0).calm(0.5).made(&[RubiksCube]);
    }
    // Racing S-turns.
    let mut g = Flight::new();
    g.vy(15.0).calm(1.0).fly(0.175, 0.0, 400.0, 0.0);
    for _ in 0..3 {
        g.fly(0.6, 85.0, 0.0, 0.0).fly(0.35, 0.0, -400.0, 0.0).fly(0.6, 85.0, 0.0, 0.0).fly(0.35, 0.0, 400.0, 0.0);
    }
    g.fly(0.175, 0.0, -400.0, 0.0).calm(1.0).made(&[]);
}

#[test]
fn barrel_rolls_keep_the_throttle_on() {
    let rolls = |seconds: f32, way: f32, power: &[(f32, f32)]| {
        let mut f = Flight::high(80.0);
        f.calm(1.0).vz(6.0);
        for &(thrust, stick) in power {
            f.thrust = Some(thrust);
            f.p.throttle = stick;
            f.fly(seconds / power.len() as f32, 0.0, way * 360.0 / seconds, 0.0);
        }
        f.thrust = Some(9.81);
        f.p.throttle = -0.4;
        f.calm(1.0).take()
    };
    for way in [1.0, -1.0] {
        assert_eq!(rolls(0.9, way, &[(15.0, 0.0)]), [BarrelRoll]);
        assert_eq!(rolls(2.0, way, &[(10.0, -0.4)]), [BarrelRoll]);
        assert_eq!(rolls(0.4, way, &[(35.0, 0.5)]), [BarrelRoll]);
        assert_eq!(rolls(0.9, way, &[(0.0, -1.0)]), [Roll]);
        assert_eq!(rolls(0.4, way, &[(0.0, -1.0)]), [SnapRoll]);
        assert_eq!(rolls(0.8, way, &[(25.0, 0.2), (0.0, -1.0), (0.0, -1.0), (25.0, 0.2)]), [Roll]); // cut upside down
        assert_eq!(rolls(0.36, way, &[(10.0, -0.4)]), [SnapRoll]); // too quick for a spiral
    }
}

#[test]
fn knife_edge() {
    let mut f = Flight::new();
    f.calm(1.0).fly(0.25, 0.0, 360.0, 0.0).calm(1.0).fly(0.25, 0.0, -360.0, 0.0).calm(1.0).made(&[KnifeEdge]);
    f.fly(0.25, 0.0, 360.0, 0.0).calm(0.15).fly(0.25, 0.0, -360.0, 0.0).calm(1.0).made(&[]); // too short
    f.fly(0.25, 0.0, 360.0, 0.0);
    for _ in 0..3 {
        f.fly(0.2, 10.0, 30.0, 35.0).fly(0.2, -8.0, -30.0, -35.0); // held up with the rudder
    }
    f.fly(0.25, 0.0, -360.0, 0.0).calm(1.0).made(&[KnifeEdge]);
    f.fly(0.2, 0.0, 300.0, 0.0).calm(1.0).fly(0.2, 0.0, -300.0, 0.0).calm(1.0).made(&[]); // 60 degrees is a banked turn
}

#[test]
fn gaps_count_on_the_way_out() {
    let mut f = Flight::new();
    fn see(f: &mut Flight, s: f32, sides: &[[f32; 3]]) {
        f.about.sides = sides.to_vec();
        f.calm(s);
        f.about.sides.clear();
    }
    f.calm(1.0);
    see(&mut f, 0.2, &[LEFT, RIGHT]);
    f.made(&[]).calm(0.2).made(&[Gap]);
    see(&mut f, 0.2, &[LEFT, RIGHT]);
    f.calm(0.2).made(&[]).calm(2.0); // the next beam of the same bridge
    see(&mut f, 0.01, &[LEFT]);
    f.calm(0.25);
    see(&mut f, 0.01, &[RIGHT]);
    f.calm(0.1).made(&[Gap]).calm(2.5); // two trunks, each for one frame
    see(&mut f, 0.5, &[LEFT, [0.0, 0.0, 1.0]]);
    f.calm(0.5).made(&[]); // along a wall, under its roof
    see(&mut f, 0.1, &[LEFT, RIGHT]);
    f.p.hit = true;
    f.calm(0.05);
    f.p.hit = false;
    f.calm(0.5).made(&[]); // into it
}

#[test]
fn near_misses() {
    let mut f = Flight::new();
    f.vy(15.0).calm(0.5);
    fn beside(f: &mut Flight, id: u32, faster: f32, own: f32, near: f32) {
        f.about = Surroundings { nearest: Some(near), car: Some(Car { id, faster, own, near }), ..Surroundings::none() };
        f.calm(0.3);
    }
    fn past(f: &mut Flight) -> Vec<Trick> {
        f.about = Surroundings::none();
        f.calm(0.2).take()
    }
    beside(&mut f, 7, 12.0, 10.0, 1.6);
    f.made(&[]); // still beside it
    assert_eq!(past(&mut f), [NearMiss]);
    beside(&mut f, 7, 12.0, 10.0, 1.6);
    assert!(past(&mut f).is_empty()); // the same car again at once
    beside(&mut f, 9, 12.0, 10.0, 1.6);
    assert_eq!(past(&mut f), [NearMiss]);
    f.calm(2.5);
    beside(&mut f, 11, 5.0, 10.0, 1.6);
    assert!(past(&mut f).is_empty()); // a car going nearly as fast
    beside(&mut f, 15, 15.0, 0.0, 1.6);
    assert!(past(&mut f).is_empty()); // a parked car, not close enough
    beside(&mut f, 15, 15.0, 0.0, 1.1);
    assert_eq!(past(&mut f), [NearMiss]);
    beside(&mut f, 13, 12.0, 10.0, 1.0);
    f.p.hit = true;
    f.calm(0.05);
    f.p.hit = false;
    assert!(past(&mut f).is_empty()); // into it
}

#[test]
fn spins_rewinds_flicks_and_baranis() {
    let mut f = Flight::new();
    f.calm(1.0).fly(0.9, 0.0, 0.0, 400.0).calm(1.5).made(&[YawSpin]);
    f.fly(1.75, 0.0, 0.0, -400.0).calm(1.5).made(&[YawSpin, YawSpin]);
    f.fly(0.5, 0.0, 0.0, 400.0).fly(0.5, 0.0, 0.0, -400.0).calm(1.0).made(&[]); // there and back
    f.fly(4.0, 0.0, 0.0, 120.0).calm(1.0).made(&[]); // a wide circle

    let mut f = Flight::new();
    f.calm(1.0).fly(0.3, 0.0, 600.0, 0.0).calm(0.2).fly(0.3, 0.0, -600.0, 0.0).calm(1.0).made(&[Rewind]);
    f.fly(0.3, 600.0, 0.0, 0.0).fly(0.3, -600.0, 0.0, 0.0).calm(1.0).made(&[Rewind]);
    f.fly(0.3, 0.0, 600.0, 0.0).calm(1.5).fly(0.3, 0.0, -600.0, 0.0).calm(1.0).made(&[]); // flown upside down between
    f.fly(0.75, 0.0, 490.0, 0.0).fly(0.75, 0.0, -490.0, 0.0).calm(1.0).made(&[Roll, Roll]);

    let mut f = Flight::new();
    f.calm(1.0).fly(0.2, 0.0, 550.0, 0.0).fly(0.2, 0.0, -550.0, 0.0).calm(1.0).made(&[JuicyFlick]);
    f.fly(0.18, -600.0, 0.0, 0.0).fly(0.18, 600.0, 0.0, 0.0).calm(1.0).made(&[JuicyFlick]);
    f.fly(0.2, 0.0, 500.0, 0.0).fly(0.4, 80.0, 0.0, 0.0).fly(0.2, 0.0, -500.0, 0.0).calm(1.0).made(&[]); // a snappy turn

    let mut f = Flight::new();
    f.calm(1.0).fly(0.36, -500.0, 0.0, 0.0).fly(0.36, 0.0, 0.0, 500.0).fly(0.36, -500.0, 0.0, 0.0).calm(1.0).made(&[Barani]);
    f.fly(0.5, 0.0, 0.0, 300.0).calm(1.0).fly(0.75, -490.0, 0.0, 0.0).calm(1.0).made(&[FrontFlip]); // turned before it
}

#[test]
fn stalls_and_wall_rides() {
    let mut f = Flight::new();
    let mut up_and_over = |throttle: f32| {
        f.p.throttle = 0.0;
        f.vy(1.0).vz(14.0).calm(0.5);
        f.p.throttle = throttle;
        let mut v = 14.0;
        while v > -8.0 {
            f.vz(v).calm(0.049);
            v -= 0.49;
        }
        f.p.throttle = 0.0;
        f.vy(8.0).vz(0.0).calm(1.5).take()
    };
    assert_eq!(up_and_over(-0.9), [Stall]);
    assert!(up_and_over(-0.2).is_empty()); // under power

    let mut f = Flight::new();
    f.vy(12.0).calm(1.0);
    let mut ride = |bank: f32, wall: Option<f32>, seconds: f32| {
        f.fly(0.2, 0.0, bank * 5.0, 0.0);
        f.about = Surroundings { nearest: Some(1.5), wall, ..Surroundings::none() };
        f.calm(seconds);
        f.about = Surroundings::none();
        f.fly(0.2, 0.0, -bank * 5.0, 0.0).calm(2.0).take()
    };
    assert_eq!(ride(60.0, Some(1.5), 0.8), [WallRide]);
    assert!(ride(60.0, None, 0.8).is_empty());
    assert!(ride(20.0, Some(1.5), 0.8).is_empty());
    assert!(ride(60.0, Some(1.5), 0.3).is_empty());
}

#[test]
fn a_skim_then_a_crash_bails_and_a_landing_banks() {
    for crash in [true, false] {
        let mut f = Flight::new();
        f.about.nearest = Some(0.8);
        f.vy(14.0).calm(2.0);
        assert!(f.t.format_payload(true).unwrap().starts_with("trick:1|1|"));
        f.p.hit = crash;
        f.p.on_ground = !crash;
        f.calm(0.02);
        assert!(f.t.format_payload(true).unwrap().starts_with(if crash { "trick:3|" } else { "trick:2|1|" }));
        assert!(f.t.format_payload(false).is_none());
    }
}

/// An hour of wild flying: whatever the sticks do, the detector comes back and its lists stay short.
#[test]
fn wild_flying_never_hangs() {
    let mut seed = 1u32;
    let mut pick = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n
    };
    const RATES: [f32; 9] = [0.0, 0.0, 0.0, 90.0, 200.0, 400.0, 600.0, 900.0, 1200.0];
    let mut w = Flight::new();
    let mut flown = 0.0;
    while flown < 3600.0 {
        let mut rate = |on: bool| if on { RATES[pick(9) as usize] * if pick(2) == 1 { 1.0 } else { -1.0 } } else { 0.0 };
        let (p, r, y) = (rate(true), rate(true), rate(true));
        let s = 0.05 + pick(300) as f32 / 100.0;
        for i in 0..3 {
            w.p.velocity[i] = pick(61) as f32 - 30.0;
        }
        w.p.altitude = pick(40) as f32;
        w.p.position[2] = w.p.altitude;
        w.p.armed = pick(50) != 0;
        w.p.hit = pick(40) == 0;
        w.p.crashed = pick(80) == 0;
        w.fly(s, p, r, y);
        flown += s;
        w.take();
    }
}
