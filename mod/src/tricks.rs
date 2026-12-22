//! Freestyle FPV trick detector and combo scorer.
//!
//! Detection: every trick comes from the drone's own turns, velocity and height; skims, gaps, near
//! misses, slides and taps also from the world probes (see `Surroundings::from_hits`). With an
//! uptilted camera, rolls and spins about the camera's axes count as whole ones. The detector began
//! here, was reworked in Vice City FPV by bwcon (GPL-3.0, src/trick_rules.h) and is ported back from it.
//!
//! Scoring (design/combo-system.md): each landed trick refills a 3 s combo timer and adds +1 to the
//! multiplier (first time that trick type is in the chain, up to x10). Repeating a type scores
//! 100%, 50%, then 25%. The same rotation repeated without a pause upgrades the last entry to a
//! Double or Triple instead of adding a new one. Combo score = sum of entry points x multiplier.
//! The timer running out, a landing or a disarm banks it into the session score; a crash bails
//! it (lost). Respawn, reset and the end of a flight cancel it quietly.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const RAD2DEG: f32 = 57.29578;

/// Seconds to land the next trick before the combo banks.
pub const COMBO_WINDOW_S: f32 = 3.0;
/// The multiplier's cap.
pub const MAX_MULTIPLIER: u32 = 10;
/// How long the bank badge and the bail callout stay up.
const BANK_SHOW_S: f32 = 2.0;
const BAIL_SHOW_S: f32 = 1.2;
/// The session score stays up this long after the bank or bail callout ends, switching to
/// HIGH SCORE cleanly before fading out.
const SCORE_HOLD_S: f32 = 4.0;
const SCORE_FADE_S: f32 = 0.6;
/// Tricks listed under the score; older ones are counted as "+N".
const LIST_LEN: usize = 4;
/// How long the newest trick name stays highlighted in the chain.
const NEW_TRICK_FLASH_S: f32 = 0.6;
/// A rotation of the same kind within this long of the last one is a Double/Triple, not a repeat.
const DOUBLE_WINDOW_S: f32 = 1.0;

/// Proximity skim: this close to a surface at this speed, for this long before it counts.
const SKIM_DIST_M: f32 = 1.5;
const SKIM_SPEED_MS: f32 = 10.0;
const SKIM_START_S: f32 = 0.3;
const SKIM_POINTS_PER_S: f32 = 50.0;
/// Gap: surfaces on two opposite sides, both this close, at this speed. Ground, dunes and car hoods
/// (a normal this steep) are no sides. The second within GAP_APART_S of the first.
const GAP_DIST_M: f32 = 1.6;
const GAP_SPEED_MS: f32 = 5.0;
const GAP_FLAT: f32 = 0.6;
const GAP_APART_S: f64 = 0.35;
const GAP_WAIT_S: f32 = 2.0;
/// Knife Edge: 72 degrees of bank or more (a sine), so a banked turn is none.
const KNIFE_HOLD_S: f32 = 0.3;
const KNIFE_SIDE: f32 = 0.95;
const KNIFE_PITCH_DPS: f32 = 70.0;
const KNIFE_SPEED_MS: f32 = 3.0;
/// Near Miss: a car this close, passed this much faster than it goes; closer for a parked one.
const MISS_DIST_M: f32 = 2.0;
const MISS_SPEED_MS: f32 = 8.0;
const MISS_WAIT_S: f32 = 2.0;
const MISS_PARKED_M: f32 = 1.2;
const PARKED_SPEED_MS: f32 = 2.0;
/// Slide: no thrust, this fast (until SLIDE_END_MS once it counts), a surface this close, level
/// within 35 degrees (a cosine).
const SLIDE_HOLD_S: f32 = 0.4;
const SLIDE_SPEED_MS: f32 = 4.0;
pub const SLIDE_END_MS: f32 = 2.0;
pub const SLIDE_NEAR_M: f32 = 0.5;
const SLIDE_LEVEL: f32 = 0.82;
pub const SLIDE_THROTTLE: f32 = -0.9;
/// Grind: a slide on something narrow or on an edge. It may hang over by 50 degrees (a cosine).
const GRIND_HOLD_S: f32 = 0.25;
const GRIND_LEVEL: f32 = 0.64;
/// Seconds a slow Power Loop, and a slow Split-S or Immelmann, may take.
const LONG_MOVE_S: f32 = 5.0;
const SLOW_SPLIT_S: f32 = 4.0;
/// Rubik's Cube: its turns within CUBE_WINDOW_S, at least CUBE_RATE_DPS, less yaw than CUBE_YAW_DEG,
/// the way it flies within 20 degrees (a cosine) when faster than CUBE_SLOW_MS. One of three turns is
/// half a turn, a whole one on the other axis, and half a turn.
const CUBE_WINDOW_S: f64 = 2.5;
const CUBE_RATE_DPS: f32 = 150.0;
const CUBE_YAW_DEG: f32 = 60.0;
const CUBE_WAY: f32 = 0.94;
const CUBE_SLOW_MS: f32 = 3.0;
const CUBE_HALF_DEG: f32 = 130.0;
const CUBE_WHOLE_DEG: f32 = 300.0;
/// Yaw Spin: quick enough that a wide circle is none, within 45 degrees of level (a cosine).
const SPIN_RATE_DPS: f32 = 180.0;
const SPIN_LEVEL: f32 = 0.7;
/// Rewind: so far over, back in time, with less of the other turns than REWIND_OTHER_DEG.
const REWIND_OVER_DEG: f32 = 150.0;
const REWIND_BACK_DEG: f32 = 140.0;
const REWIND_TIME_S: f32 = 1.2;
const REWIND_OTHER_DEG: f32 = 60.0;
/// Stall: from STALL_FAST_MS up by STALL_CLIMB_M in time, then slower than STALL_SLOW_MS without thrust.
const STALL_FAST_MS: f32 = 10.0;
const STALL_CLIMB_M: f32 = 2.0;
const STALL_TIME_S: f32 = 2.5;
const STALL_SLOW_MS: f32 = 3.0;
const STALL_HANG_S: f32 = 0.2;
const STALL_THROTTLE: f32 = -0.5;
/// Building Dive: a wall this close for this long in the dive.
const WALL_DIST_M: f32 = 6.0;
const WALL_TIME_S: f32 = 0.4;
/// Juicy Flick: over by FLICK_LEAST_DEG or more and back in time, this quick, level after it.
const FLICK_LEAST_DEG: f32 = 45.0;
const FLICK_TIME_S: f32 = 0.65;
const FLICK_OUT_DPS: f32 = 420.0;
const FLICK_BACK_DPS: f32 = 320.0;
const FLICK_HOLD_S: f32 = 0.15;
const FLICK_LEVEL: f32 = 0.8;
/// Barani: degrees of yaw in a front flip.
const TWIST_DEG: f32 = 130.0;
/// Wall Ride: banked 50 degrees or more (a cosine).
const RIDE_DIST_M: f32 = 2.2;
const RIDE_SPEED_MS: f32 = 8.0;
const RIDE_HOLD_S: f32 = 0.55;
const RIDE_BANK: f32 = 0.65;
/// Orbit: sideways (the nose at least 40 degrees off the way, a cosine) through ORBIT_TURN_DEG, the
/// lines of sight meeting within ORBIT_MISS of the distance. A look every 0.1 s: 30 s at most.
const ORBIT_TURN_DEG: f32 = 330.0;
const ORBIT_SIDE: f32 = 0.77;
const ORBIT_SPEED_MS: f32 = 1.5;
const ORBIT_MISS: f32 = 0.3;
const ORBIT_NEAR_M: f32 = 1.5;
const ORBIT_FAR_M: f32 = 40.0;
const ORBIT_LOOKS: usize = 300;
/// Trippy Spin: an orbit on its back; the up axis's z at most.
const TRIPPY_TURN_DEG: f32 = 260.0;
const TRIPPY_OVER: f32 = 0.1;
/// Barrel Roll: a roll with the throttle on, so the drone flies a spiral. The speed to the side goes
/// out and comes back to SPIRAL_BACK of that; the stick is hardly ever under 20 %.
const SPIRAL_MS: f32 = 2.5;
const SPIRAL_BACK: f32 = 0.5;
const ROLL_THROTTLE: f32 = -0.6;
const ROLL_CUT_S: f32 = 0.1;
/// Snap Roll: a whole roll quicker than this, about 700 degrees a second.
const SNAP_ROLL_S: f32 = 0.45;
/// Immelmann: pulled up and over first (this little roll by the time it is upside down), then rolled
/// upright and higher, no longer rolling on.
const OVER_FIRST_DEG: f32 = 70.0;
const IMMEL_CLIMB_M: f32 = 2.0;
const IMMEL_RATE_DPS: f32 = 150.0;
/// Backwards Dive: falling tail first (the cosine between the nose and the way it goes).
const TAIL_FIRST: f32 = -0.6;
const BACK_DIVE_MS: f32 = 8.0;
const BACK_DIVE_HOLD_S: f32 = 0.5;
/// Vanny Roll: a half turn on the yaw, a roll while it flies backwards, and the same half turn again.
const HALF_LEAST_DEG: f32 = 120.0;
const HALF_MOST_DEG: f32 = 260.0;
const HALF_RATE_DPS: f32 = 150.0;
const VANNY_TIME_S: f64 = 1.5;
/// Wall Tap, Ceiling Tap: the drone flies on for this long after the touch.
const TAP_AFTER_S: f32 = 0.4;
/// Perch: still for PERCH_HOLD_S, upright, after PERCH_AIR_S in the air, at rest in time.
const PERCH_HOLD_S: f32 = 0.4;
const PERCH_SLOW_MS: f32 = 0.5;
const PERCH_AIR_S: f32 = 1.0;
const PERCH_SETTLE_S: f32 = 1.0;
const PERCH_LEVEL: f32 = 0.5;
/// Degrees beside the span between the frame's axis and the camera's.
const MIX_ROOM_DEG: f32 = 10.0;
/// Bonus conditions for a single trick.
const CLOSE_BONUS_DIST_M: f32 = 3.0;
const FAST_BONUS_SPEED_MS: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trick {
    Roll,
    FrontFlip,
    BackFlip,
    SplitS,
    InvertedYaw,
    PowerDive,
    PowerLoop,
    MattyFlip,
    Skim,
    Gap,
    YawSpin,
    Rewind,
    JuicyFlick,
    Barani,
    Stall,
    WallRide,
    BuildingDive,
    KnifeEdge,
    SnapRoll,
    NearMiss,
    RubiksCube,
    Slide,
    Orbit,
    BarrelRoll,
    Immelmann,
    Grind,
    BackwardsDive,
    TrippySpin,
    VannyRoll,
    BlindLoop,
    WallTap,
    CeilingTap,
    Perch,
}

impl Trick {
    pub const fn base_points(self) -> f32 {
        match self {
            Trick::Roll | Trick::FrontFlip | Trick::BackFlip => 100.0,
            Trick::YawSpin | Trick::SnapRoll => 150.0,
            Trick::Stall | Trick::KnifeEdge | Trick::BarrelRoll => 200.0,
            Trick::SplitS | Trick::InvertedYaw | Trick::PowerDive | Trick::Slide | Trick::Immelmann => 250.0,
            Trick::Rewind | Trick::NearMiss | Trick::BackwardsDive | Trick::WallTap => 300.0,
            Trick::JuicyFlick | Trick::WallRide | Trick::Grind | Trick::CeilingTap => 350.0,
            Trick::Gap | Trick::BuildingDive | Trick::Orbit | Trick::VannyRoll | Trick::Perch => 400.0,
            Trick::Barani | Trick::TrippySpin => 450.0,
            Trick::PowerLoop | Trick::MattyFlip | Trick::RubiksCube => 500.0,
            Trick::BlindLoop => 550.0,
            Trick::Skim => 0.0, // points accrue per second
        }
    }

    /// Rotations that chain into Doubles and Triples.
    const fn doubles(self) -> bool {
        matches!(
            self,
            Trick::Roll | Trick::FrontFlip | Trick::BackFlip | Trick::YawSpin | Trick::SnapRoll | Trick::BarrelRoll
        )
    }

    /// The piece of art for this trick on the combo sheet (tools/bake_combo_sheet.py).
    pub const fn sheet_key(self) -> &'static str {
        match self {
            Trick::Roll => "roll",
            Trick::FrontFlip | Trick::BackFlip => "flip",
            Trick::SplitS => "split-s",
            Trick::InvertedYaw => "inverted-yaw",
            Trick::PowerDive => "power-dive",
            Trick::PowerLoop => "power-loop",
            Trick::MattyFlip => "matty-flip",
            Trick::Skim => "skim",
            Trick::Gap => "gap",
            Trick::YawSpin => "yaw-spin",
            Trick::Rewind => "rewind",
            Trick::JuicyFlick => "juicy-flick",
            Trick::Barani => "barani",
            Trick::Stall => "stall",
            Trick::WallRide => "wall-ride",
            Trick::BuildingDive => "building-dive",
            Trick::KnifeEdge => "knife-edge",
            Trick::SnapRoll => "snap-roll",
            Trick::NearMiss => "near-miss",
            Trick::RubiksCube => "rubiks-cube",
            Trick::Slide => "slide",
            Trick::Orbit => "orbit",
            Trick::BarrelRoll => "barrel-roll",
            Trick::Immelmann => "immelmann",
            Trick::Grind => "grind",
            Trick::BackwardsDive => "backwards-dive",
            Trick::TrippySpin => "trippy-spin",
            Trick::VannyRoll => "vanny-roll",
            Trick::BlindLoop => "blind-loop",
            Trick::WallTap => "wall-tap",
            Trick::CeilingTap => "ceiling-tap",
            Trick::Perch => "perch",
        }
    }

    pub fn name(self, count: u32) -> String {
        let base = match self {
            Trick::Roll => "Roll",
            Trick::FrontFlip => "Front Flip",
            Trick::BackFlip => "Back Flip",
            Trick::SplitS => "Split-S",
            Trick::InvertedYaw => "Inverted Yaw",
            Trick::PowerDive => "Power Dive",
            Trick::PowerLoop => "Power Loop",
            Trick::MattyFlip => "Matty Flip",
            Trick::Skim => "Skim",
            Trick::Gap => "Gap",
            Trick::YawSpin => "Yaw Spin",
            Trick::Rewind => "Rewind",
            Trick::JuicyFlick => "Juicy Flick",
            Trick::Barani => "Barani",
            Trick::Stall => "Stall",
            Trick::WallRide => "Wall Ride",
            Trick::BuildingDive => "Building Dive",
            Trick::KnifeEdge => "Knife Edge",
            Trick::SnapRoll => "Snap Roll",
            Trick::NearMiss => "Near Miss",
            Trick::RubiksCube => "Rubik's Cube",
            Trick::Slide => "Slide",
            Trick::Orbit => "Orbit",
            Trick::BarrelRoll => "Barrel Roll",
            Trick::Immelmann => "Immelmann",
            Trick::Grind => "Grind",
            Trick::BackwardsDive => "Backwards Dive",
            Trick::TrippySpin => "Trippy Spin",
            Trick::VannyRoll => "Vanny Roll",
            Trick::BlindLoop => "Blind Loop",
            Trick::WallTap => "Wall Tap",
            Trick::CeilingTap => "Ceiling Tap",
            Trick::Perch => "Perch",
        };
        match count {
            0 | 1 => String::from(base),
            2 => format!("Double {base}"),
            3 => format!("Triple {base}"),
            n => format!("{n}x {base}"),
        }
    }
}

/// Points multiplier for a rotation repeated `count` times in one go.
fn double_factor(count: u32) -> f32 {
    match count {
        0 | 1 => 1.0,
        2 => 2.5,
        3 => 4.0,
        n => 4.0 + 1.5 * (n - 3) as f32,
    }
}

/// Share of the points for the `nth` time a trick type appears in one chain (0 = first).
fn variety_factor(nth: usize) -> f32 {
    match nth {
        0 => 1.0,
        1 => 0.5,
        _ => 0.25,
    }
}

/// What the world probes say about the space around the drone this tick.
#[derive(Clone, Default, Debug)]
pub struct Surroundings {
    /// Distance to the nearest surface any probe hit, metres.
    pub nearest: Option<f32>,
    /// The same for an upright surface.
    pub wall: Option<f32>,
    /// The way to each surface that can be a side of a gap.
    pub sides: Vec<[f32; 3]>,
    /// The closest car.
    pub car: Option<Car>,
}

impl Surroundings {
    pub const fn none() -> Self {
        Self { nearest: None, wall: None, sides: Vec::new(), car: None }
    }

    /// From the probes' hits (world metres) with their surface normals, the drone's centre and velocity.
    pub fn from_hits(hits: impl Iterator<Item = ([f32; 3], [f32; 3])>, at: [f32; 3], vel: [f32; 3]) -> Self {
        let speed = len3(vel);
        let mut out = Self::none();
        for (point, normal) in hits {
            let d = sub3(point, at);
            let dist = len3(d);
            if !dist.is_finite() || dist < 0.01 {
                continue;
            }
            let steep = normal[2].abs();
            out.nearest = Some(out.nearest.map_or(dist, |n| n.min(dist)));
            if steep < 0.5 {
                out.wall = Some(out.wall.map_or(dist, |n| n.min(dist)));
            }
            let dir = scale3(d, 1.0 / dist);
            if speed >= GAP_SPEED_MS && dist < GAP_DIST_M && steep <= GAP_FLAT && dot3(dir, vel).abs() < 0.5 * speed {
                out.sides.push(dir);
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
struct Entry {
    trick: Trick,
    /// Repeats folded into this entry (Double = 2).
    count: u32,
    points: f32,
    /// Seconds since the combo started, when this entry last changed.
    at: f32,
}

/// What the HUD shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Idle,
    Live,
    Bank,
    Bail,
}

/// The combo rules, separate from detection so they can be tested without flight data.
pub struct Combo {
    chain: Vec<Entry>,
    timer: f32,
    clock: f32,
    session: u32,
    best: u32,
    phase: Phase,
    phase_timer: f32,
    /// The combo score at bank or bail, shown on the badge or struck through.
    last_result: u32,
    result_multiplier: u32,
    flash: f32,
    skimming: bool,
    /// Counts down once nothing is live; the session score hides at zero.
    score_timer: f32,
}

impl Combo {
    pub const fn new() -> Self {
        Self {
            chain: Vec::new(),
            timer: 0.0,
            clock: 0.0,
            session: 0,
            best: 0,
            phase: Phase::Idle,
            phase_timer: 0.0,
            last_result: 0,
            result_multiplier: 0,
            flash: 0.0,
            skimming: false,
            score_timer: 0.0,
        }
    }

    #[allow(dead_code)] // tests and later HUD use
    pub fn live(&self) -> bool {
        !self.chain.is_empty()
    }

    pub fn multiplier(&self) -> u32 {
        let mut kinds: Vec<Trick> = Vec::new();
        for e in &self.chain {
            if !kinds.contains(&e.trick) {
                kinds.push(e.trick);
            }
        }
        (kinds.len() as u32).clamp(1, MAX_MULTIPLIER)
    }

    pub fn points(&self) -> f32 {
        self.chain.iter().map(|e| e.points).sum()
    }

    /// The live combo score (points x multiplier), rounded.
    pub fn score(&self) -> u32 {
        if self.chain.is_empty() {
            return 0;
        }
        libm::roundf(self.points() * self.multiplier() as f32) as u32
    }

    #[allow(dead_code)] // tests and later HUD use
    pub fn session(&self) -> u32 {
        self.session
    }

    #[allow(dead_code)] // tests and later HUD use
    pub fn best(&self) -> u32 {
        self.best
    }

    #[allow(dead_code)] // tests and later HUD use
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Lands a trick. `nearest` and `speed` decide the close and fast bonuses.
    pub fn land(&mut self, trick: Trick, nearest: Option<f32>, speed: f32) {
        if self.chain.is_empty() {
            self.clock = 0.0;
        }
        let mut bonus = 1.0;
        if nearest.is_some_and(|d| d < CLOSE_BONUS_DIST_M) {
            bonus += 0.25;
        }
        if speed > FAST_BONUS_SPEED_MS {
            bonus += 0.25;
        }
        let clock = self.clock;
        let upgrade = trick.doubles()
            && self.chain.last().is_some_and(|e| e.trick == trick && clock - e.at <= DOUBLE_WINDOW_S);
        if upgrade {
            let nth = self.chain.iter().filter(|e| e.trick == trick).count() - 1;
            let e = self.chain.last_mut().unwrap();
            e.count += 1;
            e.points = trick.base_points() * double_factor(e.count) * variety_factor(nth) * bonus;
            e.at = clock;
        } else {
            let nth = self.chain.iter().filter(|e| e.trick == trick).count();
            let points = trick.base_points() * variety_factor(nth) * bonus;
            self.chain.push(Entry { trick, count: 1, points, at: clock });
        }
        self.timer = COMBO_WINDOW_S;
        self.flash = NEW_TRICK_FLASH_S;
        self.phase = Phase::Live;
    }

    /// Skimming this tick: the first `SKIM_START_S` don't count, then 50 points a second on one
    /// Skim entry per skim, and the timer stays full.
    pub fn skim(&mut self, dt: f32, skim_secs: f32) {
        if skim_secs < SKIM_START_S {
            return;
        }
        if !self.skimming {
            self.skimming = true;
            self.land(Trick::Skim, None, 0.0);
            let nth = self.chain.iter().filter(|e| e.trick == Trick::Skim).count() - 1;
            if let Some(e) = self.chain.last_mut() {
                e.points = SKIM_POINTS_PER_S * skim_secs * variety_factor(nth);
            }
            return;
        }
        let nth = self.chain.iter().filter(|e| e.trick == Trick::Skim).count().saturating_sub(1);
        let clock = self.clock;
        if let Some(e) = self.chain.iter_mut().rev().find(|e| e.trick == Trick::Skim) {
            e.points += SKIM_POINTS_PER_S * dt * variety_factor(nth);
            e.at = clock;
        }
        self.timer = COMBO_WINDOW_S;
    }

    pub fn end_skim(&mut self) {
        self.skimming = false;
    }

    /// Adds the combo to the session score.
    pub fn bank(&mut self) {
        if self.chain.is_empty() {
            return;
        }
        let score = self.score();
        self.session = self.session.saturating_add(score);
        self.best = self.best.max(self.session);
        self.finish(Phase::Bank, BANK_SHOW_S, score);
    }

    /// Loses the combo.
    pub fn bail(&mut self) {
        if self.chain.is_empty() {
            return;
        }
        let score = self.score();
        self.finish(Phase::Bail, BAIL_SHOW_S, score);
    }

    /// Drops the combo without a bank or bail callout.
    pub fn cancel(&mut self) {
        self.chain.clear();
        self.timer = 0.0;
        self.skimming = false;
        self.flash = 0.0;
        if self.phase == Phase::Live {
            self.phase = Phase::Idle;
        }
    }

    fn finish(&mut self, phase: Phase, show: f32, score: u32) {
        self.result_multiplier = self.multiplier();
        self.last_result = score;
        self.chain.clear();
        self.timer = 0.0;
        self.skimming = false;
        self.flash = 0.0;
        self.phase = phase;
        self.phase_timer = show;
        self.score_timer = show + SCORE_HOLD_S;
    }

    /// Runs the clocks. Banks when the window runs out.
    pub fn tick(&mut self, dt: f32) {
        self.clock += dt;
        self.flash = (self.flash - dt).max(0.0);
        if self.chain.is_empty() {
            self.score_timer = (self.score_timer - dt).max(0.0);
        } else {
            self.score_timer = SCORE_HOLD_S;
        }
        if !self.chain.is_empty() {
            if !self.skimming {
                self.timer -= dt;
            }
            if self.timer <= 0.0 {
                self.bank();
            }
        } else if matches!(self.phase, Phase::Bank | Phase::Bail) {
            self.phase_timer -= dt;
            if self.phase_timer <= 0.0 {
                self.phase = Phase::Idle;
                self.phase_timer = 0.0;
            }
        }
    }

    /// The last `LIST_LEN` entries as `key:count` (newest last), and how many older ones there are.
    fn list_text(&self) -> (String, usize) {
        let start = self.chain.len().saturating_sub(LIST_LEN);
        let mut s = String::new();
        for (i, e) in self.chain[start..].iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("{}:{}", e.trick.sheet_key(), e.count));
        }
        (s, start)
    }

    /// The HUD line:
    /// `trick:<phase>|<mult>|<score>|<timer%>|<list>|<newest>|<flash%>|<session>|<best>|<show%>|<session%>|<older>`.
    /// Phase is 0 idle, 1 live, 2 bank, 3 bail. On bank and bail, mult and score are the result.
    /// `list` is `key:count,...` newest last; `older` is how many entries came before it.
    pub fn payload(&self) -> Option<String> {
        if self.phase == Phase::Idle && self.score_timer <= 0.0 {
            return None;
        }
        let (phase, mult, score) = match self.phase {
            Phase::Idle => (0, 0, 0),
            Phase::Live => (1, self.multiplier(), self.score()),
            Phase::Bank => (2, self.result_multiplier, self.last_result),
            Phase::Bail => (3, self.result_multiplier, self.last_result),
        };
        let timer = if self.phase == Phase::Live {
            libm::roundf((self.timer / COMBO_WINDOW_S).clamp(0.0, 1.0) * 100.0) as i32
        } else {
            0
        };
        let newest = self.chain.last().map_or(String::new(), |e| e.trick.name(e.count));
        let flash = libm::roundf((self.flash / NEW_TRICK_FLASH_S).clamp(0.0, 1.0) * 100.0) as i32;
        let show = match self.phase {
            Phase::Bank => libm::roundf((self.phase_timer / BANK_SHOW_S).clamp(0.0, 1.0) * 100.0) as i32,
            Phase::Bail => libm::roundf((self.phase_timer / BAIL_SHOW_S).clamp(0.0, 1.0) * 100.0) as i32,
            _ => 0,
        };
        let session_alpha = if self.session == 0 {
            0
        } else if self.phase == Phase::Idle && self.best > 0 && self.score_timer <= 2.3 {
            let a = libm::roundf((self.score_timer / SCORE_FADE_S).clamp(0.0, 1.0) * 100.0) as i32;
            if a > 0 { 100 + a } else { 0 }
        } else {
            libm::roundf((self.score_timer / SCORE_FADE_S).clamp(0.0, 1.0) * 100.0) as i32
        };
        let (list, older) = self.list_text();
        Some(format!(
            "trick:{phase}|{mult}|{score}|{timer}|{list}|{newest}|{flash}|{}|{}|{show}|{session_alpha}|{older}",
            self.session, self.best
        ))
    }
}

/// One tick of flight, world axes, z up. The drone's own axes: x right, y forward, z up.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub armed: bool,
    pub on_ground: bool,
    pub crashed: bool,
    /// A hard knock since the last tick.
    pub hit: bool,
    /// The belly touched a wall or a ceiling since the last tick: WallTap or CeilingTap.
    pub tap: Option<Trick>,
    pub rotation: [f32; 4],
    /// rad/s, world axes.
    pub spin: [f32; 3],
    pub velocity: [f32; 3],
    pub position: [f32; 3],
    /// Metres above the ground.
    pub altitude: f32,
    /// The stick, -1 (idle) to 1.
    pub throttle: f32,
    /// The camera's uptilt, degrees.
    pub uptilt: f32,
    /// Metres to what is straight below or above, when it is close.
    pub surface: Option<f32>,
    /// What is below ends close beside the drone: a rail, a wall's top, the edge of a roof.
    pub edge: bool,
    /// It stands on something high that ends close beside it.
    pub perch: bool,
}

/// The way from the drone to something beside it, and when it was seen.
struct Side {
    d: [f32; 3],
    at: f64,
}

/// One quick turn of a Rubik's Cube.
#[derive(Clone, Copy)]
struct Turn {
    /// 0 pitch, 1 roll.
    axis: usize,
    at: f64,
    /// The yaw summed up to its start.
    yaw: f32,
    velocity: [f32; 3],
    degrees: f32,
}

/// A rewind on one axis, degrees: the turn so far, the furthest it went, seconds since then, and
/// the other axes' turns since then.
#[derive(Clone, Copy, Default)]
struct Back {
    sum: f32,
    peak: f32,
    age: f32,
    other: f32,
}

#[derive(Clone, Copy, Default)]
struct Flick {
    /// 0 pitch, 1 roll.
    axis: Option<usize>,
    way: f32,
    over: f32,
    back: f32,
    out_rate: f32,
    back_rate: f32,
    time: f32,
    hold: f32,
    other: f32,
}

/// The roll that runs or just landed: at its start the velocity and its right, level; the speed to
/// the side at most and now; seconds with the throttle cut.
#[derive(Clone, Copy, Default)]
struct Spiral {
    v: [f32; 2],
    right: [f32; 2],
    most: f32,
    side: f32,
    cut: f32,
}

impl Spiral {
    fn is_barrel_roll(&self) -> bool {
        self.most >= SPIRAL_MS && self.side.abs() <= SPIRAL_BACK * self.most && self.cut <= ROLL_CUT_S
    }
}

/// From where the nose looked which way, and the degrees turned so far.
#[derive(Clone, Copy)]
struct Look {
    px: f32,
    py: f32,
    x: f32,
    y: f32,
    turn: f32,
}

/// An orbit so far.
struct Circle {
    looks: Vec<Look>,
    off: f32,
    wait: f32,
}

impl Circle {
    const fn new() -> Self {
        Self { looks: Vec::new(), off: 0.0, wait: 0.0 }
    }

    /// Takes a look ten times a second while the drone flies sideways. After `whole` degrees: do the
    /// lines of sight meet in one place, always ahead and about as far away? Nothing has to stand there.
    fn step(&mut self, whole: f32, dt: f32, p: &Pose, ahead: [f32; 3], lies: bool, level: f32) -> bool {
        let flat = libm::hypotf(ahead[0], ahead[1]);
        let sideways = lies
            && flat > 0.3
            && level >= ORBIT_SPEED_MS
            && (ahead[0] * p.velocity[0] + ahead[1] * p.velocity[1]).abs() < ORBIT_SIDE * flat * level;
        if !sideways {
            self.off += dt;
            if self.off > 0.5 {
                self.looks.clear();
            }
            return false;
        }
        self.off = 0.0;
        self.wait -= dt;
        if self.wait > 0.0 {
            return false;
        }
        self.wait = 0.1;
        let mut now = Look { px: p.position[0], py: p.position[1], x: ahead[0] / flat, y: ahead[1] / flat, turn: 0.0 };
        if let Some(l) = self.looks.last() {
            now.turn = l.turn + libm::atan2f(l.x * now.y - l.y * now.x, l.x * now.x + l.y * now.y) * RAD2DEG;
        }
        self.looks.push(now);
        if self.looks.len() > ORBIT_LOOKS {
            self.looks.remove(0);
        }
        if (now.turn - self.looks[0].turn).abs() < whole {
            return false;
        }
        // The point closest to all the lines: [a b; b c] m = (u, w).
        let (mut a, mut b, mut c, mut u, mut w) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for l in &self.looks {
            let (xx, xy, yy) = (1.0 - l.x * l.x, -l.x * l.y, 1.0 - l.y * l.y);
            let (px, py) = (l.px - now.px, l.py - now.py);
            a += xx;
            b += xy;
            c += yy;
            u += xx * px + xy * py;
            w += xy * px + yy * py;
        }
        let det = a * c - b * b;
        let n = self.looks.len() as f32;
        let mut good = det > 0.01 * n * n;
        if good {
            let mx = (c * u - b * w) / det + now.px;
            let my = (a * w - b * u) / det + now.py;
            let (mut away, mut miss, mut least, mut most) = (0.0f32, 0.0f32, 1e9f32, 0.0f32);
            for l in &self.looks {
                let (dx, dy) = (mx - l.px, my - l.py);
                let along = dx * l.x + dy * l.y;
                let beside = dx * l.y - dy * l.x;
                away += along / n;
                miss += beside * beside / n;
                least = least.min(along);
                most = most.max(along);
            }
            good = (ORBIT_NEAR_M..=ORBIT_FAR_M).contains(&away)
                && libm::sqrtf(miss) <= ORBIT_MISS * away
                && least > 0.4 * away
                && most < 1.8 * away;
            if good {
                self.looks.clear();
            }
        }
        while self.looks.last().is_some_and(|l| (l.turn - self.looks[0].turn).abs() >= whole) {
            self.looks.remove(0);
        }
        good
    }
}

/// Seconds until each kind may count again.
#[derive(Default)]
struct Waits {
    flip: f32,
    roll: f32,
    yaw: f32,
    dive: f32,
    gap: f32,
    knife: f32,
    slide: f32,
    back: f32,
    stall: f32,
    flick: f32,
    ride: f32,
    tail: f32,
    tap: f32,
}

impl Waits {
    const fn new() -> Self {
        Self {
            flip: 0.0, roll: 0.0, yaw: 0.0, dive: 0.0, gap: 0.0, knife: 0.0, slide: 0.0,
            back: 0.0, stall: 0.0, flick: 0.0, ride: 0.0, tail: 0.0, tap: 0.0,
        }
    }

    fn tick(&mut self, dt: f32) {
        for w in [
            &mut self.flip, &mut self.roll, &mut self.yaw, &mut self.dive, &mut self.gap,
            &mut self.knife, &mut self.slide, &mut self.back, &mut self.stall, &mut self.flick,
            &mut self.ride, &mut self.tail, &mut self.tap,
        ] {
            *w = (*w - dt).max(0.0);
        }
    }
}

/// The turns in progress. All of it goes at once after a landing, a crash or low tumbling.
struct Moves {
    pitch: f32,
    roll: f32,
    yaw: f32,
    idle: f32,
    inverted: f32,
    inverted_at: f32,
    low: f32,
    high: f32,
    roll_in: f32,
    roll_time: f32,
    /// Seconds upside down by its bank, for a roll.
    rolled: f32,
    came: f32,
    twist: f32,
    dive: f32,
    diving: bool,
    wall: f32,
    tail: f32,
    knife: f32,
    knife_off: f32,
    spin: f32,
    spin_off: f32,
    spin_way: i32,
    half: f32,
    half_off: f32,
    half_way: i32,
    halved: i32,
    halved_at: f64,
    vanny: i32,
    vanny_at: f64,
    fast: f32,
    fast_at: f32,
    hang: f32,
    back: [Back; 2],
    flick: Flick,
    flicked: f32,
    ride: f32,
    ride_off: f32,
    orbit: Circle,
    trippy: Circle,
    cube: Vec<Turn>,
    /// The quick turn that runs: its axis and way.
    turn: Option<(usize, bool)>,
    turn_deg: f32,
    turn_off: f32,
    turn_at: f64,
    turn_yaw: f32,
    turn_v: [f32; 3],
    long: Long,
}

/// The sums of the slow, wide moves. Only calm level flight or LONG_MOVE_S clears them.
struct Long {
    time: f32,
    calm: f32,
    pitch: f32,
    roll: f32,
    roll_in: f32,
    inverted: f32,
    inverted_at: f32,
    low: f32,
    high: f32,
    came: f32,
}

impl Long {
    const fn new(height: f32) -> Self {
        Self {
            time: 0.0, calm: 0.0, pitch: 0.0, roll: 0.0, roll_in: 0.0, inverted: 0.0,
            inverted_at: height, low: height, high: height, came: 0.0,
        }
    }
}

impl Moves {
    const fn new(height: f32) -> Self {
        const BACK: Back = Back { sum: 0.0, peak: 0.0, age: 0.0, other: 0.0 };
        Self {
            pitch: 0.0, roll: 0.0, yaw: 0.0, idle: 0.0, inverted: 0.0, inverted_at: height,
            low: height, high: height, roll_in: 0.0, roll_time: 0.0, rolled: 0.0, came: 0.0,
            twist: 0.0, dive: 0.0, diving: false, wall: 0.0, tail: 0.0, knife: 0.0, knife_off: 0.0,
            spin: 0.0, spin_off: 0.0, spin_way: 0, half: 0.0, half_off: 0.0, half_way: 0,
            halved: 0, halved_at: 0.0, vanny: 0, vanny_at: 0.0, fast: STALL_TIME_S + 1.0,
            fast_at: height, hang: 0.0, back: [BACK; 2],
            flick: Flick {
                axis: None, way: 0.0, over: 0.0, back: 0.0, out_rate: 0.0, back_rate: 0.0,
                time: 0.0, hold: 0.0, other: 0.0,
            },
            flicked: 0.0, ride: 0.0, ride_off: 0.0, orbit: Circle::new(), trippy: Circle::new(),
            cube: Vec::new(), turn: None, turn_deg: 0.0, turn_off: 0.0, turn_at: 0.0,
            turn_yaw: 0.0, turn_v: [0.0; 3], long: Long::new(height),
        }
    }
}

/// A car being passed: its id, how much faster the drone went at most, the car's own speed at
/// most, and the closest the drone came.
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub id: u32,
    pub faster: f32,
    pub own: f32,
    pub near: f32,
}

pub struct TrickTracker {
    combo: Combo,
    around: Surroundings,
    /// The tricks landed since the caller took them.
    pub landed: Vec<Trick>,
    speed: f32,
    now: f64,
    wait: Waits,
    m: Moves,
    spiral: Spiral,
    yaw_sum: f32,
    skim_secs: f32,
    low_time: f32,
    in_gap: bool,
    sides: Vec<Side>,
    car: Option<Car>,
    /// Cars passed, and how long until each counts again.
    passed: Vec<(u32, f32)>,
    slide: f32,
    slide_off: f32,
    edge: f32,
    edge_off: f32,
    grinded: bool,
    rest: bool,
    perch: f32,
    perch_good: bool,
    down: f32,
    off: f32,
    aloft: f32,
    bounced: f64,
    tap: Option<Trick>,
    tapped: f32,
    was_crashed: bool,
    flying: bool,
}

impl TrickTracker {
    pub const fn new() -> Self {
        Self {
            combo: Combo::new(),
            around: Surroundings::none(),
            landed: Vec::new(),
            speed: 0.0,
            now: 0.0,
            wait: Waits::new(),
            m: Moves::new(0.0),
            spiral: Spiral { v: [0.0; 2], right: [0.0; 2], most: 0.0, side: 0.0, cut: 0.0 },
            yaw_sum: 0.0,
            skim_secs: 0.0,
            low_time: 0.0,
            in_gap: false,
            sides: Vec::new(),
            car: None,
            passed: Vec::new(),
            slide: 0.0,
            slide_off: 0.0,
            edge: 0.0,
            edge_off: 0.0,
            grinded: false,
            rest: true,
            perch: 0.0,
            perch_good: false,
            down: 0.0,
            off: 0.0,
            aloft: 0.0,
            bounced: -10.0,
            tap: None,
            tapped: 0.0,
            was_crashed: false,
            flying: false,
        }
    }

    /// New flight or F4 reset: everything back to zero, session score included,
    /// while preserving the all-time best combo score.
    pub fn reset_all(&mut self) {
        let best = self.combo.best;
        *self = Self::new();
        self.combo.best = best;
    }

    pub fn best(&self) -> u32 {
        self.combo.best
    }

    pub fn set_best(&mut self, best: u32) {
        self.combo.best = self.combo.best.max(best);
    }

    #[allow(dead_code)] // tests
    pub fn combo(&mut self) -> &mut Combo {
        &mut self.combo
    }

    /// The flight ended or the drone was respawned: the running combo is dropped quietly.
    pub fn break_streak(&mut self) {
        self.combo.cancel();
        self.forget();
        self.slide = 0.0;
        self.slide_off = 0.0;
        self.edge = 0.0;
        self.rest = true;
        self.m = Moves::new(0.0);
    }

    /// The world probes' latest look around the drone (called once per probe round).
    pub fn set_surroundings(&mut self, s: Surroundings) {
        self.around = s;
    }

    /// What is beside the drone.
    fn forget(&mut self) {
        self.skim_secs = 0.0;
        self.in_gap = false;
        self.sides.clear();
        self.car = None;
    }

    fn award(&mut self, trick: Trick) {
        self.combo.land(trick, self.around.nearest, self.speed);
        self.landed.push(trick);
        // Nobody took them for a long while: keep the list short.
        if self.landed.len() > 64 {
            self.landed.remove(0);
        }
    }

    /// The drone flies on much as it did when turn `from` of the cube began: straight, or on the
    /// curve its weight makes, with little yaw.
    fn cube_steady(&self, from: usize, v: [f32; 3]) -> bool {
        let first = self.m.cube[from];
        let along = |now: [f32; 3], fallen: f32| {
            let b = [now[0], now[1], now[2] + fallen];
            let (sa, sb) = (len3(first.velocity), len3(b));
            // Slower than CUBE_SLOW_MS: a cube in a hover, any way will do.
            sa < CUBE_SLOW_MS || sb < CUBE_SLOW_MS || dot3(first.velocity, b) >= CUBE_WAY * sa * sb
        };
        let same_way = |b: [f32; 3], at: f64| along(b, 0.0) || along(b, 9.81 * (at - first.at) as f32);
        same_way(v, self.now)
            && (self.yaw_sum - first.yaw).abs() < CUBE_YAW_DEG
            && self.m.cube[from..].iter().all(|t| same_way(t.velocity, t.at))
    }

    fn land_cube(&mut self, height: f32) {
        self.award(Trick::RubiksCube);
        self.wait.flip = 0.6;
        self.wait.roll = 0.6;
        let m = &mut self.m;
        m.pitch = 0.0;
        m.roll = 0.0;
        m.inverted = 0.0;
        m.roll_time = 0.0;
        m.cube.clear();
        m.long = Long::new(height);
    }

    pub fn step(&mut self, dt: f32, p: &Pose) {
        let dt = dt.clamp(0.0, 0.15);
        self.combo.tick(dt);
        self.wait.tick(dt);
        self.now += dt as f64;
        let now = self.now;

        let v = p.velocity;
        let height = p.position[2]; // not above the ground: that jumps at the edge of a roof
        if p.crashed || p.hit {
            if !self.was_crashed || p.hit {
                self.combo.bail();
                self.forget();
                self.m = Moves::new(height);
            }
            self.tap = None;
            self.aloft = 0.0;
            self.perch = 0.0;
            self.was_crashed = p.crashed;
            self.flying = false;
            self.slide = 0.0;
            self.slide_off = 0.0;
            self.edge = 0.0;
            self.wait.slide = 1.0; // what is left of it skids on: no slide
            return;
        }
        self.was_crashed = false;
        let speed = len3(v);
        self.speed = speed;
        let level = libm::hypotf(v[0], v[1]);
        let right = rotate_vec(p.rotation, [1.0, 0.0, 0.0]);
        let ahead = rotate_vec(p.rotation, [0.0, 1.0, 0.0]);
        let up = rotate_vec(p.rotation, [0.0, 0.0, 1.0]);

        self.step_slide(dt, p, up, speed);
        self.step_perch(dt, p, up, speed);

        // Wall Tap, Ceiling Tap: a touch that the drone flies on from.
        if !p.armed || p.on_ground {
            self.tap = None;
        } else if p.tap.is_some() {
            self.tap = p.tap;
            self.tapped = 0.0;
        } else if let Some(t) = self.tap {
            self.tapped += dt;
            if self.tapped >= TAP_AFTER_S {
                if self.wait.tap == 0.0 {
                    self.award(t);
                    self.wait.tap = 1.0;
                }
                self.tap = None;
            }
        }

        if !p.armed || p.on_ground {
            // Touching down or disarming on purpose banks what was flown. The combo runs on through
            // a slide, which banks it where it ends, and at a perch.
            if self.slide > 0.0 || (p.on_ground && p.perch) {
                self.flying = true;
            } else if self.flying {
                self.combo.bank();
                self.flying = false;
            }
            self.forget();
            self.combo.end_skim();
            self.m = Moves::new(height);
            return;
        }
        self.flying = true;

        self.step_beside(dt, speed);

        // Turns this low are tumbles. One frame over the top of a wall is not low.
        self.low_time = if p.altitude < 1.0 { self.low_time + dt } else { 0.0 };
        if self.low_time > 0.2 {
            self.m = Moves::new(height);
            return;
        }

        let turn = |a: [f32; 3]| dot3(p.spin, a) * RAD2DEG;
        let (wx, mut wy, mut wz) = (turn(right), turn(ahead), turn(up)); // pitch, roll, yaw
        let rate = libm::sqrtf(wx * wx + wy * wy + wz * wz);
        // With an uptilted camera a pilot rolls and spins about the camera's axes, by hand or with
        // Betaflight's FPV angle mix, so the picture turns about its middle and the frame rolls and
        // yaws at once. Any axis from the frame's to the camera's is one whole roll or one whole yaw.
        let both = libm::hypotf(wy, wz);
        if p.uptilt > 0.0 && both > 60.0 {
            // 0: about the frame's roll axis; the uptilt: about the camera's.
            let axis = libm::atanf(wz / if wy.abs() > 1e-3 { wy } else { 1e-3 }) * RAD2DEG;
            if axis >= -MIX_ROOM_DEG && axis <= p.uptilt + MIX_ROOM_DEG {
                wy = both.copysign(wy);
                wz = 0.0;
            } else if axis >= 90.0 - MIX_ROOM_DEG || axis <= p.uptilt + MIX_ROOM_DEG - 90.0 {
                wz = both.copysign(wz);
                wy = 0.0;
            }
        }
        let lean = p.uptilt / RAD2DEG;
        // Level by the frame or by the picture.
        let seen_level = up[2].max(up[2] * libm::cosf(lean) - ahead[2] * libm::sinf(lean));
        let upright = up[2] > 0.45;
        let inverted = up[2] < -0.4;
        // Fast flight leans far forward, the nose up to 75 degrees down: that is calm too, and a
        // roll there is over by its bank.
        let bank = up[2] / libm::hypotf(up[2], right[2]).max(0.15);
        let lies = upright || (ahead[2] < 0.0 && up[2] > 0.26 && bank > 0.7);
        let forward = dot3(v, ahead);

        // Knife Edge: on its side, flying or coasting on. The pilot may hold it with the rudder and
        // correct the roll a little; a hard banked turn pulls pitch instead. A blip does not end it.
        // It counts when it ends.
        if right[2].abs() >= KNIFE_SIDE && ahead[2].abs() < 0.6 && wx.abs() < KNIFE_PITCH_DPS
            && wy.abs() < 90.0 && speed > KNIFE_SPEED_MS
        {
            self.m.knife += dt;
            self.m.knife_off = 0.0;
        } else {
            self.m.knife_off += dt;
            if self.m.knife <= 0.0 || self.m.knife_off >= 0.12 {
                if self.m.knife >= KNIFE_HOLD_S && self.wait.knife == 0.0 {
                    self.award(Trick::KnifeEdge);
                    self.wait.knife = 1.0;
                }
                self.m.knife = 0.0;
                self.m.knife_off = 0.0;
            }
        }

        // The short sums, which calm flight clears.
        let leads = (v[0] * ahead[0] + v[1] * ahead[1]) / libm::hypotf(ahead[0], ahead[1]).max(0.1); // below 0: backwards
        {
            let m = &mut self.m;
            if lies && rate < 75.0 {
                m.idle += dt;
                if m.idle > 0.35 {
                    m.pitch = 0.0;
                    m.roll = 0.0;
                    m.yaw = 0.0;
                    m.inverted = 0.0;
                    m.rolled = 0.0;
                    m.roll_time = 0.0;
                    m.low = height;
                    m.high = height;
                    m.back = [Back::default(); 2];
                }
            } else {
                m.idle = 0.0;
            }
            m.pitch += wx * dt;
            m.roll += wy * dt;
            m.yaw += wz * dt;
            if wy.abs() > 100.0 {
                m.roll_time += dt;
            }
            if bank < -0.4 {
                m.rolled += dt;
            }
            let flat = libm::hypotf(right[0], right[1]);
            if m.roll.abs() < 25.0 {
                let r = if flat > 0.1 { [right[0] / flat, right[1] / flat] } else { [0.0; 2] };
                self.spiral = Spiral { v: [v[0], v[1]], right: r, ..Spiral::default() };
            } else {
                let s = &mut self.spiral;
                s.side = (v[0] - s.v[0]) * s.right[0] + (v[1] - s.v[1]) * s.right[1];
                s.most = s.most.max(s.side.abs());
                if p.throttle < ROLL_THROTTLE {
                    s.cut += dt;
                }
            }
            if m.pitch.abs() < 25.0 {
                m.came = leads;
            }
            if m.long.pitch.abs() < 25.0 {
                m.long.came = leads;
            }
            m.twist = if m.pitch.abs() < 30.0 { 0.0 } else { m.twist + wz * dt };
            m.low = m.low.min(height);
            m.high = m.high.max(height);
            if inverted {
                if m.inverted == 0.0 {
                    m.inverted_at = height;
                    m.roll_in = m.roll.abs();
                }
                m.inverted += dt;
            }
        }

        // Yaw Spin: a whole turn on the spot or on the way, level and quick. After one, 300 degrees
        // more for the next.
        let way = if wz > 0.0 { 1 } else { -1 };
        if seen_level > SPIN_LEVEL && wz.abs() >= SPIN_RATE_DPS {
            if way != self.m.spin_way {
                self.m.spin = 0.0;
                self.m.spin_way = way;
            }
            self.m.spin += wz.abs() * dt;
            self.m.spin_off = 0.0;
        } else {
            self.m.spin_off += dt;
            if self.m.spin_off >= 0.1 {
                self.m.spin = 0.0;
                self.m.spin_way = 0;
            }
        }
        if self.m.spin >= 300.0 && self.wait.yaw == 0.0 {
            self.award(Trick::YawSpin);
            self.wait.yaw = 0.65;
            self.m.spin -= 360.0;
            self.m.yaw = 0.0;
        }

        // The half turns of a Vanny Roll. The second one counts once the nose leads again.
        if seen_level > 0.4 && wz.abs() >= HALF_RATE_DPS {
            if way != self.m.half_way {
                self.m.half = 0.0;
                self.m.half_way = way;
            }
            self.m.half += wz.abs() * dt;
            self.m.half_off = 0.0;
            if self.m.half >= HALF_LEAST_DEG && forward > 0.0 && self.m.vanny == way
                && now - self.m.vanny_at <= VANNY_TIME_S
            {
                self.award(Trick::VannyRoll);
                self.m.vanny = 0;
            }
        } else {
            self.m.half_off += dt;
            if self.m.half_off >= 0.12 && self.m.half > 0.0 {
                if (HALF_LEAST_DEG..=HALF_MOST_DEG).contains(&self.m.half) {
                    self.m.halved = self.m.half_way;
                    self.m.halved_at = now;
                }
                self.m.half = 0.0;
            }
        }

        self.step_rewind(dt, [wx, wy], wz, lies, height);
        self.step_flick(dt, [wx, wy], wz, up);

        // Wall Ride: on its side, fast along a wall. A frame without the wall (a window) does not end it.
        if p.altitude >= 1.5 && speed >= RIDE_SPEED_MS && up[2] < RIDE_BANK && up[2] > -0.2
            && self.around.wall.is_some_and(|d| d < RIDE_DIST_M)
        {
            let counted = self.m.ride >= RIDE_HOLD_S;
            self.m.ride += dt;
            self.m.ride_off = 0.0;
            if !counted && self.m.ride >= RIDE_HOLD_S && self.wait.ride == 0.0 {
                self.award(Trick::WallRide);
                self.wait.ride = 1.4;
            }
        } else {
            self.m.ride_off += dt;
            if self.m.ride_off >= 0.1 {
                self.m.ride = 0.0;
            }
        }

        if self.m.orbit.step(ORBIT_TURN_DEG, dt, p, ahead, upright, level) {
            self.award(Trick::Orbit);
        }
        if self.m.trippy.step(TRIPPY_TURN_DEG, dt, p, ahead, up[2] < TRIPPY_OVER, level) {
            self.award(Trick::TrippySpin);
            // Its turns make nothing else.
            self.m.yaw = 0.0;
            self.m.roll = 0.0;
            self.m.pitch = 0.0;
            self.m.inverted = 0.0;
            self.wait.yaw = 1.0;
            self.wait.roll = 1.5;
            self.wait.tail = 1.5;
            self.m.long = Long::new(height);
        }

        // Stall: up on its momentum with the throttle down, hanging at the top, then falling.
        // Braking to a hover is none.
        if speed >= STALL_FAST_MS {
            self.m.fast = 0.0;
            self.m.fast_at = height;
        } else {
            self.m.fast += dt;
        }
        if speed < STALL_SLOW_MS && p.throttle < STALL_THROTTLE && self.m.fast <= STALL_TIME_S
            && height - self.m.fast_at >= STALL_CLIMB_M
        {
            self.m.hang += dt;
        } else if self.m.hang > 0.0 {
            if self.m.hang >= STALL_HANG_S && v[2] < -1.5 && self.wait.stall == 0.0 {
                self.award(Trick::Stall);
                self.wait.stall = 1.0;
            }
            if speed >= STALL_SLOW_MS || v[2] < -1.5 {
                self.m.hang = 0.0;
            }
        }

        // Slow, wide moves: a Power Loop over seconds, a Split-S with a long inverted glide.
        // shortcut: a window that restarts, not a sliding one; a loop flown in a long chain of
        // tricks can be cut in two.
        {
            let l = &mut self.m.long;
            let calm = lies && rate < 75.0 && v[2].abs() < 1.5 && ahead[2] < 0.35 && right[2].abs() < 0.35;
            l.calm = if calm { l.calm + dt } else { 0.0 };
            l.time += dt;
            if l.calm > 0.35 || l.time > LONG_MOVE_S {
                *l = Long { came: l.came, roll_in: l.roll_in, ..Long::new(height) };
            }
            l.pitch += wx * dt;
            l.roll += wy * dt;
            l.low = l.low.min(height);
            l.high = l.high.max(height);
            if inverted {
                if l.inverted == 0.0 {
                    l.inverted_at = height;
                    l.roll_in = l.roll.abs();
                }
                l.inverted += dt;
            }
        }

        let cube_soon = self.step_cube(dt, [wx, wy], wz, v, height);

        // Split-S: rolled over, held, pulled through, and lower at the end; slowly, with a long
        // glide, within SLOW_SPLIT_S. Pulled over first it is an Immelmann.
        let m = &self.m;
        let l = &m.long;
        let split = m.roll_in >= OVER_FIRST_DEG && m.roll.abs() < 260.0 && m.inverted >= 0.08
            && m.roll.abs() >= 120.0 && m.pitch.abs() >= 110.0 && m.inverted_at - height >= 3.5;
        let slow_split = l.roll_in >= OVER_FIRST_DEG && l.roll.abs() < 260.0 && l.time <= SLOW_SPLIT_S
            && l.inverted >= 0.08 && l.roll.abs() >= 120.0 && l.pitch.abs() >= 110.0
            && l.inverted_at - height >= 3.5;
        // Immelmann: pulled over, rolled upright at the top, and higher at the end; slowly too.
        let immel = m.inverted >= 0.08 && m.pitch >= 110.0 && m.roll.abs() >= 120.0
            && m.roll_in < OVER_FIRST_DEG && height - m.low >= IMMEL_CLIMB_M;
        let slow_immel = l.time <= SLOW_SPLIT_S && l.inverted >= 0.08 && l.pitch >= 110.0
            && l.roll.abs() >= 120.0 && l.roll_in < OVER_FIRST_DEG && height - l.low >= IMMEL_CLIMB_M;
        if self.wait.flip == 0.0 && self.wait.roll == 0.0 && lies {
            let trick = if (split || slow_split) && v[2] < 4.0 {
                Some(Trick::SplitS)
            } else if (immel || slow_immel) && wy.abs() < IMMEL_RATE_DPS {
                self.m.back = [Back::default(); 2]; // its half roll is no half of a Rewind
                Some(Trick::Immelmann)
            } else {
                None
            };
            if let Some(trick) = trick {
                self.award(trick);
                self.wait.flip = 0.7;
                self.wait.roll = 0.7;
                self.m.roll = 0.0;
                self.m.pitch = 0.0;
                self.m.inverted = 0.0;
                self.m.roll_time = 0.0;
                self.m.long = Long::new(height);
                return;
            }
        }

        // Backwards Dive: it falls tail first, the nose up. It counts when the pilot caught it, and
        // is no Power Dive too.
        if v[2] < -BACK_DIVE_MS && forward < TAIL_FIRST * speed && up[2] > -0.2 && p.altitude > 3.0 {
            self.m.tail += dt;
        } else if self.m.tail > 0.0 && v[2] > -4.0 {
            if self.m.tail >= BACK_DIVE_HOLD_S && self.wait.tail == 0.0 {
                self.award(Trick::BackwardsDive);
                self.wait.tail = 1.2;
                self.wait.dive = 1.2;
                self.m.diving = false;
                self.m.dive = 0.0;
                self.m.wall = 0.0;
            }
            self.m.tail = 0.0;
        } else if forward > 0.3 * speed {
            self.m.tail = 0.0; // the nose came over: an ordinary dive
        }

        // Power Dive, and Building Dive beside a wall, on the pull-out.
        if v[2] < -15.0 && p.altitude > 3.0 {
            self.m.dive += dt;
            if self.m.dive >= 0.9 {
                self.m.diving = true;
            }
            if self.around.wall.is_some_and(|d| d < WALL_DIST_M) {
                self.m.wall += dt;
            }
        } else if self.m.diving && v[2] > -4.0 && upright && self.wait.dive == 0.0 {
            self.award(if self.m.wall >= WALL_TIME_S { Trick::BuildingDive } else { Trick::PowerDive });
            self.wait.dive = 1.2;
            self.m.diving = false;
            self.m.dive = 0.0;
            self.m.wall = 0.0;
        } else if v[2] > -8.0 && !self.m.diving {
            self.m.dive = 0.0;
            self.m.wall = 0.0;
        }

        if inverted && self.wait.yaw == 0.0 && self.m.yaw.abs() >= 270.0 {
            self.award(Trick::InvertedYaw);
            self.wait.yaw = 0.65;
            self.m.yaw = 0.0;
        }

        // Barani: a front flip with half a twist on the way.
        if self.wait.flip == 0.0 && self.m.inverted >= 0.08 && self.m.pitch <= -300.0 && self.m.twist.abs() >= TWIST_DEG {
            self.award(Trick::Barani);
            self.wait.flip = 0.6;
            self.wait.yaw = 0.5;
            self.m.pitch = 0.0;
            self.m.inverted = 0.0;
            self.m.yaw = 0.0;
            self.m.low = height;
            self.m.high = height;
            self.m.long = Long::new(height);
        }

        // A flip pushed forward that ends flying backwards, over something and back under it, is a
        // Matty Flip. If it flew backwards already when it began, it is a power loop without a view,
        // a Blind Loop; at its end it may still come straight down.
        let loop_kind = |pitch: f32, came: f32| {
            if pitch < 0.0 && came < -2.0 && leads < 2.0 {
                Trick::BlindLoop
            } else if pitch < 0.0 && came > 2.0 && leads < -2.0 {
                Trick::MattyFlip
            } else {
                Trick::PowerLoop
            }
        };
        // A slow, wide power loop: over the top, back to upright, higher on the way.
        let l = &self.m.long;
        let slow = loop_kind(l.pitch, l.came);
        if self.wait.flip == 0.0 && !cube_soon && upright && l.inverted >= 0.08 && l.pitch.abs() >= 300.0
            && l.high - l.low >= 4.5 && (level >= 5.5 || slow == Trick::BlindLoop)
            && !(l.pitch > 0.0 && forward < -2.0)
        {
            self.award(slow);
            if slow != Trick::PowerLoop {
                self.wait.tail = 1.5;
            }
            self.wait.flip = 0.6;
            self.m.pitch = 0.0;
            self.m.inverted = 0.0;
            self.m.low = height;
            self.m.high = height;
            self.m.long = Long::new(height);
        }
        // A hard flat turn pulls pitch too, so it has to have been upside down.
        if self.wait.flip == 0.0 && !cube_soon && self.m.inverted >= 0.08 && self.m.pitch.abs() >= 300.0 {
            let kind = loop_kind(self.m.pitch, self.m.came);
            let matty = kind == Trick::MattyFlip || (self.m.pitch > 0.0 && forward < -2.0);
            let wide = self.m.high - self.m.low >= 4.5 && (level >= 5.5 || kind == Trick::BlindLoop);
            self.award(if matty {
                Trick::MattyFlip
            } else if wide {
                kind
            } else if self.m.pitch > 0.0 {
                Trick::BackFlip
            } else {
                Trick::FrontFlip
            });
            if matty || kind == Trick::BlindLoop {
                self.wait.tail = 1.5; // its way back down is no dive of its own
            }
            self.wait.flip = 0.6;
            self.m.pitch -= 360.0f32.copysign(self.m.pitch);
            self.m.inverted = 0.0;
            self.m.low = height;
            self.m.high = height;
            self.m.long = Long::new(height);
        }

        if self.wait.roll == 0.0 && !cube_soon && self.m.rolled >= 0.03 && self.m.roll.abs() >= 305.0 {
            if forward < -2.0 && self.m.halved != 0 && now - self.m.halved_at <= VANNY_TIME_S {
                self.m.vanny = self.m.halved;
                self.m.vanny_at = now;
            }
            self.m.halved = 0;
            self.award(if self.spiral.is_barrel_roll() {
                Trick::BarrelRoll
            } else if self.m.roll_time < SNAP_ROLL_S {
                Trick::SnapRoll
            } else {
                Trick::Roll
            });
            self.wait.roll = 0.55;
            self.m.roll -= 360.0f32.copysign(self.m.roll);
            self.m.inverted = 0.0;
            self.m.rolled = 0.0;
            self.m.roll_time = 0.0;
            self.m.long.roll = 0.0;
        }
    }

    /// Slide: throttle down or disarmed, flat along a surface or under one on its momentum, touching
    /// it or not. It counts once it has lasted; a blip of 0.1 s does not end it. Not from a rest: a
    /// drone carried off on a truck. On something narrow or along an edge it is a Grind.
    // shortcut: the speed over the world, so a landing on a moving truck's bed is one.
    fn step_slide(&mut self, dt: f32, p: &Pose, up: [f32; 3], speed: f32) {
        if p.on_ground && speed < 1.0 {
            self.rest = true;
        } else if p.armed && !p.on_ground {
            self.rest = false;
        }
        let counted = self.slide >= SLIDE_HOLD_S;
        let sliding = !self.rest
            && (!p.armed || p.throttle < SLIDE_THROTTLE)
            && speed >= if counted { SLIDE_END_MS } else { SLIDE_SPEED_MS }
            && up[2] > if p.edge { GRIND_LEVEL } else { SLIDE_LEVEL }
            && (p.on_ground || p.surface.is_some_and(|d| d <= SLIDE_NEAR_M));
        if sliding {
            self.slide += dt;
            self.slide_off = 0.0;
            if p.edge {
                self.edge += dt;
                self.edge_off = 0.0;
            } else {
                self.edge_off += dt;
                if self.edge_off >= 0.1 {
                    self.edge = 0.0; // hole after hole makes no edge
                }
            }
            let grind = self.edge >= GRIND_HOLD_S && !self.grinded;
            if !counted && self.slide >= SLIDE_HOLD_S && self.wait.slide == 0.0 {
                self.award(if grind { Trick::Grind } else { Trick::Slide });
                self.wait.slide = 1.0;
                self.grinded = grind;
            } else if counted && grind {
                self.award(Trick::Grind); // the slide went on to an edge
                self.grinded = true;
            }
            return;
        }
        if self.slide > 0.0 {
            self.slide_off += dt;
            if self.slide_off < 0.1 {
                return;
            }
        }
        self.slide = 0.0;
        self.slide_off = 0.0;
        self.edge = 0.0;
        self.grinded = false;
    }

    /// Perch: set down on something that ends beside the drone, and held there, armed or not.
    /// Contact that is gone for less than 0.1 s is no bounce.
    fn step_perch(&mut self, dt: f32, p: &Pose, up: [f32; 3], speed: f32) {
        if p.on_ground {
            self.down += dt;
            self.off = 0.0;
            if p.perch && up[2] > PERCH_LEVEL && speed < PERCH_SLOW_MS {
                if self.perch == 0.0 {
                    self.perch_good = self.aloft >= PERCH_AIR_S && self.down <= PERCH_SETTLE_S && self.now - self.bounced > 1.0;
                }
                self.perch += dt;
                if self.perch >= PERCH_HOLD_S && self.perch_good {
                    self.award(Trick::Perch);
                    self.perch_good = false;
                }
            } else {
                self.perch = 0.0;
            }
            if self.down > PERCH_SETTLE_S {
                self.aloft = 0.0;
            }
        } else {
            self.off += dt;
            if self.off >= 0.1 {
                if self.down > 0.0 && self.down <= PERCH_SETTLE_S && self.perch < PERCH_HOLD_S {
                    self.bounced = self.now;
                }
                self.down = 0.0;
                self.perch = 0.0;
                self.aloft += dt;
            }
        }
    }

    /// What the drone passes: skims, gaps and near misses.
    fn step_beside(&mut self, dt: f32, speed: f32) {
        if speed >= SKIM_SPEED_MS && self.around.nearest.is_some_and(|d| d < SKIM_DIST_M) {
            self.skim_secs += dt;
            self.combo.skim(dt, self.skim_secs);
        } else {
            self.skim_secs = 0.0;
            self.combo.end_skim();
        }

        // Gap: surfaces on two opposite sides, the second soon after the first (two trunks are not
        // level, and each is beside the drone for a frame or two), then out: a crash in it is no gap.
        // A bridge's posts make one again and again, so one in GAP_WAIT_S.
        let now = self.now;
        for d in &self.around.sides {
            self.in_gap |= self.sides.iter().any(|s| now - s.at <= GAP_APART_S && dot3(*d, s.d) < -0.7);
            self.sides.push(Side { d: *d, at: now });
        }
        self.sides.retain(|s| now - s.at <= GAP_APART_S);
        if self.in_gap && self.around.sides.is_empty() {
            if self.wait.gap == 0.0 {
                self.award(Trick::Gap);
                self.wait.gap = GAP_WAIT_S;
            }
            self.in_gap = false;
            self.sides.clear();
        }

        // Near Miss: a car this close, passed this much faster than it goes. It counts on the way
        // out (a crash into it is none), once in MISS_WAIT_S for each car.
        for w in &mut self.passed {
            w.1 -= dt;
        }
        self.passed.retain(|w| w.1 > 0.0);
        let seen = self.around.car;
        self.car = match (self.car, seen) {
            (Some(c), Some(s)) if c.id == s.id => {
                Some(Car { id: c.id, faster: c.faster.max(s.faster), own: c.own.max(s.own), near: c.near.min(s.near) })
            }
            (was, _) => {
                if let Some(c) = was {
                    let close = if c.own < PARKED_SPEED_MS { MISS_PARKED_M } else { MISS_DIST_M };
                    if c.faster >= MISS_SPEED_MS && c.near <= close && self.passed.iter().all(|w| w.0 != c.id) {
                        self.award(Trick::NearMiss);
                        self.passed.push((c.id, MISS_WAIT_S));
                    }
                }
                seen
            }
        };
    }

    /// Rewind: over on one axis, and back the same way with little of the other turns: those make a
    /// Split-S or a cube.
    fn step_rewind(&mut self, dt: f32, w: [f32; 2], wz: f32, lies: bool, height: f32) {
        for a in 0..2 {
            let b = &mut self.m.back[a];
            b.sum += w[a] * dt;
            if b.peak.abs() < REWIND_OVER_DEG {
                if b.sum * b.peak <= 0.0 || b.sum.abs() > b.peak.abs() {
                    b.peak = b.sum;
                }
            } else if b.sum * b.peak > 0.0 && b.sum.abs() > b.peak.abs() {
                b.peak = b.sum;
                b.age = 0.0;
                b.other = 0.0;
            } else {
                b.age += dt;
                b.other += (w[1 - a].abs() + wz.abs()) * dt;
            }
            if b.sum.abs() >= 305.0 || b.age > REWIND_TIME_S || b.other > REWIND_OTHER_DEG {
                *b = Back::default();
            } else if b.peak.abs() >= REWIND_OVER_DEG && (b.peak - b.sum).abs() >= REWIND_BACK_DEG && lies
                && self.wait.back == 0.0
            {
                self.award(Trick::Rewind);
                self.wait.back = 0.9;
                let m = &mut self.m;
                m.back = [Back::default(); 2];
                m.pitch = 0.0;
                m.roll = 0.0;
                m.inverted = 0.0;
                m.roll_time = 0.0;
                m.long = Long::new(height);
            }
        }
    }

    /// Juicy Flick: a snap over and back at once on one axis. It counts once the drone has stayed
    /// level for a moment: a slalom goes on.
    fn step_flick(&mut self, dt: f32, w: [f32; 2], wz: f32, up: [f32; 3]) {
        let k = &mut self.m.flick;
        if k.axis.is_none() && up[2] > FLICK_LEVEL {
            let a = (w[1].abs() > w[0].abs()) as usize;
            if w[a].abs() >= 200.0 {
                *k = Flick { axis: Some(a), way: if w[a] > 0.0 { 1.0 } else { -1.0 }, ..Flick::default() };
            }
        }
        if let Some(a) = k.axis {
            let r = w[a] * k.way;
            k.time += dt;
            k.other += (w[1 - a].abs() + wz.abs()) * dt;
            k.hold = if r.abs() < 100.0 { k.hold + dt } else { 0.0 };
            if r > 0.0 && k.back == 0.0 {
                k.over += r * dt;
                k.out_rate = k.out_rate.max(r);
            } else if r < 0.0 {
                k.back -= r * dt;
                k.back_rate = k.back_rate.max(-r);
            }
            if k.time > FLICK_TIME_S || k.over >= REWIND_OVER_DEG || k.other > 45.0 || k.hold > FLICK_HOLD_S {
                k.axis = None;
            } else if k.back >= 0.75 * k.over && up[2] > FLICK_LEVEL {
                if k.over >= FLICK_LEAST_DEG && k.out_rate >= FLICK_OUT_DPS && k.back_rate >= FLICK_BACK_DPS {
                    self.m.flicked = FLICK_HOLD_S;
                }
                k.axis = None;
            }
        }
        if self.m.flicked > 0.0 {
            if up[2] < FLICK_LEVEL {
                self.m.flicked = 0.0;
            } else {
                self.m.flicked -= dt;
                if self.m.flicked <= 0.0 && self.wait.flick == 0.0 {
                    self.award(Trick::JuicyFlick);
                    self.wait.flick = 0.5;
                }
            }
        }
    }

    /// Rubik's Cube: quick turns of 90 degrees or more, pitch and roll by turns, hardly any yaw, and
    /// the drone flies on the way it went: rotation only. Four of them, or half a flip, a whole roll
    /// and half a flip (or the other way round). True while the last half turn of one runs: its flip
    /// waits.
    fn step_cube(&mut self, dt: f32, w: [f32; 2], wz: f32, v: [f32; 3], height: f32) -> bool {
        self.yaw_sum += wz * dt;
        let now = self.now;
        let a = (w[1].abs() > w[0].abs()) as usize;
        let now_turn = (w[a].abs() >= CUBE_RATE_DPS).then_some((a, w[a] > 0.0));
        let mut blip = false; // between two halves of one turn
        if now_turn.is_none() && self.m.turn.is_some() {
            self.m.turn_off += dt;
            blip = self.m.turn_off < 0.1;
        }
        if now_turn.is_some() && now_turn == self.m.turn {
            self.m.turn_deg += w[a].abs() * dt;
            self.m.turn_off = 0.0;
        } else if !blip {
            if let Some((was, _)) = self.m.turn.filter(|_| self.m.turn_deg >= 90.0) {
                let m = &mut self.m;
                if m.cube.last().is_some_and(|t| t.axis == was) {
                    m.cube.clear();
                }
                m.cube.push(Turn { axis: was, at: m.turn_at, yaw: m.turn_yaw, velocity: m.turn_v, degrees: m.turn_deg });
                // A long roll alone is older than the window, so one always stays.
                while m.cube.len() > 1 && now - m.cube[0].at > CUBE_WINDOW_S {
                    m.cube.remove(0);
                }
                if self.m.cube.len() >= 4 && self.cube_steady(0, v) {
                    self.land_cube(height);
                }
            }
            let m = &mut self.m;
            m.turn = now_turn;
            m.turn_deg = w[a].abs() * dt;
            m.turn_off = 0.0;
            m.turn_at = now;
            m.turn_yaw = self.yaw_sum;
            m.turn_v = v;
        }
        let n = self.m.cube.len();
        let Some((axis, _)) = self.m.turn.filter(|_| n >= 2) else { return false };
        let (half, whole) = (self.m.cube[n - 2], self.m.cube[n - 1]);
        let soon = axis == half.axis
            && (CUBE_HALF_DEG..CUBE_WHOLE_DEG).contains(&half.degrees)
            && whole.degrees >= CUBE_WHOLE_DEG
            && now - half.at <= CUBE_WINDOW_S
            && self.cube_steady(n - 2, v);
        if soon && self.m.turn_deg >= CUBE_HALF_DEG {
            self.land_cube(height);
        }
        soon
    }

    pub fn format_payload(&self, enabled: bool) -> Option<String> {
        if !enabled {
            return None;
        }
        self.combo.payload()
    }
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn len3(a: [f32; 3]) -> f32 {
    libm::hypotf(libm::hypotf(a[0], a[1]), a[2])
}

fn rotate_vec(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let tx = 2.0 * (q[1] * v[2] - q[2] * v[1]);
    let ty = 2.0 * (q[2] * v[0] - q[0] * v[2]);
    let tz = 2.0 * (q[0] * v[1] - q[1] * v[0]);
    [
        v[0] + q[3] * tx + (q[1] * tz - q[2] * ty),
        v[1] + q[3] * ty + (q[2] * tx - q[0] * tz),
        v[2] + q[3] * tz + (q[0] * ty - q[1] * tx),
    ]
}
