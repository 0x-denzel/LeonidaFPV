//! Freestyle FPV trick detector and combo scorer.
//!
//! Detection: flips, rolls, Split-S, Power Loop, Matty Flip, Inverted Yaw Spin and Power Dive come
//! from live angular velocity, orientation, velocity and altitude. Proximity skims and gaps come
//! from the world probes' surface distances (see `Surroundings::from_points`).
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
/// Gap: surfaces on two opposite sides, both this close, at this speed.
const GAP_DIST_M: f32 = 1.6;
const GAP_SPEED_MS: f32 = 5.0;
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
}

impl Trick {
    pub const fn base_points(self) -> f32 {
        match self {
            Trick::Roll | Trick::FrontFlip | Trick::BackFlip => 100.0,
            Trick::YawSpin => 150.0,
            Trick::Stall => 200.0,
            Trick::SplitS | Trick::InvertedYaw | Trick::PowerDive => 250.0,
            Trick::Rewind => 300.0,
            Trick::JuicyFlick | Trick::WallRide => 350.0,
            Trick::Gap | Trick::BuildingDive => 400.0,
            Trick::Barani => 450.0,
            Trick::PowerLoop | Trick::MattyFlip => 500.0,
            Trick::Skim => 0.0, // points accrue per second
        }
    }

    /// Rotations that chain into Doubles and Triples.
    const fn doubles(self) -> bool {
        matches!(self, Trick::Roll | Trick::FrontFlip | Trick::BackFlip | Trick::YawSpin)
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
        }
    }

    fn name(self, count: u32) -> String {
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
#[derive(Clone, Copy, Default, Debug)]
pub struct Surroundings {
    /// Distance to the nearest surface any probe hit, metres.
    pub nearest: Option<f32>,
    /// Surfaces close on two opposite sides, across the direction of travel.
    pub in_gap: bool,
}

impl Surroundings {
    /// From the probe hit points (world metres), the drone's centre and velocity.
    pub fn from_points(points: &[[f32; 3]], at: [f32; 3], vel: [f32; 3]) -> Self {
        let speed = len3(vel);
        let vhat = if speed > 0.1 { scale3(vel, 1.0 / speed) } else { [0.0; 3] };
        let mut nearest: Option<f32> = None;
        // Close hits across the direction of travel: (unit direction from the drone, distance).
        let mut side: Vec<[f32; 3]> = Vec::new();
        for p in points {
            let d = sub3(*p, at);
            let dist = len3(d);
            if !(dist.is_finite()) || dist < 0.01 {
                continue;
            }
            nearest = Some(nearest.map_or(dist, |n: f32| n.min(dist)));
            let dir = scale3(d, 1.0 / dist);
            if dist < GAP_DIST_M && dot3(dir, vhat).abs() < 0.5 {
                side.push(dir);
            }
        }
        let in_gap = speed >= GAP_SPEED_MS
            && side.iter().enumerate().any(|(i, a)| side[i + 1..].iter().any(|b| dot3(*a, *b) < -0.7));
        Surroundings { nearest, in_gap }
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

pub struct TrickTracker {
    combo: Combo,
    surroundings: Surroundings,
    skim_secs: f32,
    was_in_gap: bool,
    cooldown_gap: f32,
    acc_pitch: f32,
    acc_roll: f32,
    acc_yaw: f32,
    idle_secs: f32,
    inverted_secs: f32,
    alt_min: f32,
    alt_max: f32,
    inv_alt: f32,
    dive_secs: f32,
    dive_active: bool,
    dive_near_wall: bool,
    cooldown_flip: f32,
    cooldown_roll: f32,
    cooldown_yaw: f32,
    cooldown_dive: f32,
    rewind_peak_roll: f32,
    rewind_roll_age: f32,
    rewind_peak_pitch: f32,
    rewind_pitch_age: f32,
    cooldown_rewind: f32,
    flick_axis: u8,
    flick_peak_sign: f32,
    flick_age: f32,
    cooldown_flick: f32,
    stall_entered_fast: bool,
    stall_secs: f32,
    cooldown_stall: f32,
    wall_ride_secs: f32,
    cooldown_wall: f32,
    last_impact_count: u32,
    was_crashed: bool,
    was_flying: bool,
}

impl TrickTracker {
    pub const fn new() -> Self {
        Self {
            combo: Combo::new(),
            surroundings: Surroundings { nearest: None, in_gap: false },
            skim_secs: 0.0,
            was_in_gap: false,
            cooldown_gap: 0.0,
            acc_pitch: 0.0,
            acc_roll: 0.0,
            acc_yaw: 0.0,
            idle_secs: 0.0,
            inverted_secs: 0.0,
            alt_min: 0.0,
            alt_max: 0.0,
            inv_alt: 0.0,
            dive_secs: 0.0,
            dive_active: false,
            dive_near_wall: false,
            cooldown_flip: 0.0,
            cooldown_roll: 0.0,
            cooldown_yaw: 0.0,
            cooldown_dive: 0.0,
            rewind_peak_roll: 0.0,
            rewind_roll_age: 0.0,
            rewind_peak_pitch: 0.0,
            rewind_pitch_age: 0.0,
            cooldown_rewind: 0.0,
            flick_axis: 0,
            flick_peak_sign: 0.0,
            flick_age: 0.0,
            cooldown_flick: 0.0,
            stall_entered_fast: false,
            stall_secs: 0.0,
            cooldown_stall: 0.0,
            wall_ride_secs: 0.0,
            cooldown_wall: 0.0,
            last_impact_count: 0,
            was_crashed: false,
            was_flying: false,
        }
    }

    /// New flight or F4 reset: everything back to zero, session score included,
    /// while preserving the all-time best combo score.
    pub fn reset_all(&mut self, impact_count: u32) {
        let best = self.combo.best;
        *self = Self::new();
        self.combo.best = best;
        self.last_impact_count = impact_count;
    }

    pub fn best(&self) -> u32 {
        self.combo.best
    }

    pub fn set_best(&mut self, best: u32) {
        self.combo.best = self.combo.best.max(best);
    }

    /// The flight ended or the drone was respawned: the running combo is dropped quietly.
    pub fn break_streak(&mut self) {
        self.combo.cancel();
        self.skim_secs = 0.0;
        self.was_in_gap = false;
        self.reset_accumulators(0.0);
    }

    /// The world probes' latest look around the drone (called once per probe round).
    pub fn set_surroundings(&mut self, s: Surroundings) {
        self.surroundings = s;
    }

    fn reset_accumulators(&mut self, alt: f32) {
        self.acc_pitch = 0.0;
        self.acc_roll = 0.0;
        self.acc_yaw = 0.0;
        self.idle_secs = 0.0;
        self.inverted_secs = 0.0;
        self.alt_min = alt;
        self.alt_max = alt;
        self.inv_alt = alt;
        self.dive_secs = 0.0;
        self.dive_active = false;
        self.dive_near_wall = false;
        self.rewind_peak_roll = 0.0;
        self.rewind_roll_age = 0.0;
        self.rewind_peak_pitch = 0.0;
        self.rewind_pitch_age = 0.0;
        self.flick_axis = 0;
        self.flick_peak_sign = 0.0;
        self.flick_age = 0.0;
        self.stall_entered_fast = false;
        self.stall_secs = 0.0;
        self.wall_ride_secs = 0.0;
    }

    fn award(&mut self, trick: Trick, speed: f32) {
        self.combo.land(trick, self.surroundings.nearest, speed);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt: f32,
        armed: bool,
        on_ground: bool,
        crashed: bool,
        impact_count: u32,
        rot: [f32; 4],
        ang_vel: [f32; 3],
        vel: [f32; 3],
        altitude: f32,
    ) {
        let dt = dt.clamp(0.0, 0.15);
        self.combo.tick(dt);
        self.cooldown_flip = (self.cooldown_flip - dt).max(0.0);
        self.cooldown_roll = (self.cooldown_roll - dt).max(0.0);
        self.cooldown_yaw = (self.cooldown_yaw - dt).max(0.0);
        self.cooldown_dive = (self.cooldown_dive - dt).max(0.0);
        self.cooldown_gap = (self.cooldown_gap - dt).max(0.0);
        self.cooldown_rewind = (self.cooldown_rewind - dt).max(0.0);
        self.cooldown_flick = (self.cooldown_flick - dt).max(0.0);
        self.cooldown_stall = (self.cooldown_stall - dt).max(0.0);
        self.cooldown_wall = (self.cooldown_wall - dt).max(0.0);

        let hard_hit = impact_count != self.last_impact_count;
        self.last_impact_count = impact_count;
        if crashed || hard_hit {
            if !self.was_crashed || hard_hit {
                self.combo.bail();
                self.skim_secs = 0.0;
                self.was_in_gap = false;
                self.reset_accumulators(altitude);
            }
            self.was_crashed = crashed;
            self.was_flying = false;
            return;
        }
        self.was_crashed = false;

        if !armed || on_ground {
            // Touching down or disarming on purpose banks what was flown.
            if self.was_flying {
                self.combo.bank();
            }
            self.was_flying = false;
            self.skim_secs = 0.0;
            self.combo.end_skim();
            self.was_in_gap = false;
            self.reset_accumulators(altitude);
            return;
        }
        self.was_flying = true;

        let speed = len3(vel);

        // Proximity skim.
        let skimming = speed >= SKIM_SPEED_MS && self.surroundings.nearest.is_some_and(|d| d < SKIM_DIST_M);
        if skimming {
            self.skim_secs += dt;
            self.combo.skim(dt, self.skim_secs);
        } else {
            self.skim_secs = 0.0;
            self.combo.end_skim();
        }

        // Gap: counted on the way out, so flying into a gap and crashing scores nothing.
        let in_gap = self.surroundings.in_gap;
        if self.was_in_gap && !in_gap && self.cooldown_gap == 0.0 {
            self.award(Trick::Gap, speed);
            self.cooldown_gap = 1.0;
        }
        self.was_in_gap = in_gap;

        // Below a metre only skims and gaps count: rotations there are crash tumbles.
        if altitude < 1.0 {
            self.reset_accumulators(altitude);
            return;
        }

        let body_right = rotate_vec(rot, [1.0, 0.0, 0.0]);
        let body_fwd = rotate_vec(rot, [0.0, 1.0, 0.0]);
        let body_up = rotate_vec(rot, [0.0, 0.0, 1.0]);

        let wx = dot3(ang_vel, body_right) * RAD2DEG;
        let wy = dot3(ang_vel, body_fwd) * RAD2DEG;
        let wz = dot3(ang_vel, body_up) * RAD2DEG;

        let rate_mag = libm::hypotf(libm::hypotf(wx, wy), wz);
        let upright = body_up[2] > 0.45;
        let inverted = body_up[2] < -0.40;

        if upright && rate_mag < 75.0 {
            self.idle_secs += dt;
            if self.idle_secs > 0.35 {
                self.acc_pitch = 0.0;
                self.acc_roll = 0.0;
                self.acc_yaw = 0.0;
                self.inverted_secs = 0.0;
                self.alt_min = altitude;
                self.alt_max = altitude;
                self.rewind_peak_roll = 0.0;
                self.rewind_roll_age = 0.0;
                self.rewind_peak_pitch = 0.0;
                self.rewind_pitch_age = 0.0;
            }
            if self.idle_secs > 1.5 {
                self.stall_entered_fast = false;
                self.stall_secs = 0.0;
            }
        } else {
            self.idle_secs = 0.0;
        }

        // Wall Ride: fast banked carve close alongside a surface.
        if altitude >= 1.5 && speed >= 10.0 && body_up[2] < 0.65 && self.surroundings.nearest.is_some_and(|d| d < 2.2) {
            self.wall_ride_secs += dt;
            if self.wall_ride_secs >= 0.55 && self.cooldown_wall == 0.0 {
                self.award(Trick::WallRide, speed);
                self.cooldown_wall = 1.4;
                self.wall_ride_secs = 0.0;
            }
        } else {
            self.wall_ride_secs = 0.0;
        }

        // Stall: bleed momentum from fast flight into a mid-air hang, then drop/resume.
        if speed >= 10.0 && altitude >= 4.0 {
            self.stall_entered_fast = true;
        }
        if altitude < 3.5 {
            self.stall_entered_fast = false;
            self.stall_secs = 0.0;
        } else if self.stall_entered_fast && speed < 3.0 {
            self.stall_secs += dt;
            if self.stall_secs >= 0.28 && vel[2] < -1.5 && self.cooldown_stall == 0.0 {
                self.award(Trick::Stall, speed);
                self.cooldown_stall = 1.5;
                self.stall_entered_fast = false;
                self.stall_secs = 0.0;
            }
        } else if self.stall_secs >= 0.28 && self.cooldown_stall == 0.0 && (speed >= 3.0 || vel[2] < -1.5) {
            self.award(Trick::Stall, speed);
            self.cooldown_stall = 1.5;
            self.stall_entered_fast = false;
            self.stall_secs = 0.0;
        }

        self.acc_pitch += wx * dt;
        self.acc_roll += wy * dt;
        self.acc_yaw += wz * dt;
        if altitude < self.alt_min {
            self.alt_min = altitude;
        }
        if altitude > self.alt_max {
            self.alt_max = altitude;
        }
        if inverted {
            if self.inverted_secs == 0.0 {
                self.inv_alt = altitude;
            }
            self.inverted_secs += dt;
        }

        // Split-S: rolled inverted, held briefly high, pulled half-pitch out upright with drop.
        if self.cooldown_flip == 0.0
            && self.cooldown_roll == 0.0
            && upright
            && self.inverted_secs >= 0.08
            && self.acc_roll.abs() >= 120.0
            && self.acc_pitch.abs() >= 110.0
            && (self.inv_alt - altitude) >= 3.5
            && vel[2] < 4.0
        {
            self.award(Trick::SplitS, speed);
            self.cooldown_flip = 0.70;
            self.cooldown_roll = 0.70;
            self.acc_roll = 0.0;
            self.acc_pitch = 0.0;
            self.inverted_secs = 0.0;
            self.rewind_peak_roll = 0.0;
            self.rewind_roll_age = 0.0;
            self.rewind_peak_pitch = 0.0;
            self.rewind_pitch_age = 0.0;
            return;
        }

        // Power Dive & Building Dive (close wall dive) on pull-out.
        if vel[2] < -15.0 && altitude > 3.0 {
            self.dive_secs += dt;
            if self.surroundings.nearest.is_some_and(|d| d < 6.0) {
                self.dive_near_wall = true;
            }
            if self.dive_secs >= 0.90 {
                self.dive_active = true;
            }
        } else if self.dive_active && vel[2] > -4.0 && upright && self.cooldown_dive == 0.0 {
            let trick = if self.dive_near_wall { Trick::BuildingDive } else { Trick::PowerDive };
            self.award(trick, speed);
            self.cooldown_dive = 1.2;
            self.dive_active = false;
            self.dive_secs = 0.0;
            self.dive_near_wall = false;
        } else if vel[2] > -8.0 && !self.dive_active {
            self.dive_secs = 0.0;
            self.dive_near_wall = false;
        }

        // Inverted Yaw Spin (270+ deg yaw while upside down) or upright Yaw Spin (300+ deg).
        if inverted && self.cooldown_yaw == 0.0 && self.acc_yaw.abs() >= 270.0 {
            self.award(Trick::InvertedYaw, speed);
            self.cooldown_yaw = 0.65;
            self.acc_yaw = 0.0;
        } else if upright && !inverted && self.cooldown_yaw == 0.0 && self.acc_yaw.abs() >= 300.0 {
            self.award(Trick::YawSpin, speed);
            self.cooldown_yaw = 0.65;
            self.acc_yaw = 0.0;
        }

        // Juicy Flick: fast high-rate snap (< 150 deg excursion) immediately reversed on the same axis.
        if self.flick_axis == 0 {
            if wy.abs() >= 420.0 && self.rewind_peak_roll.abs() < 150.0 {
                self.flick_axis = 1;
                self.flick_peak_sign = wy.signum();
                self.flick_age = 0.0;
            } else if wx.abs() >= 420.0 && self.rewind_peak_pitch.abs() < 150.0 {
                self.flick_axis = 2;
                self.flick_peak_sign = wx.signum();
                self.flick_age = 0.0;
            }
        } else {
            self.flick_age += dt;
            let (cur, peak_deg) = if self.flick_axis == 1 {
                (wy, self.rewind_peak_roll.abs().max(self.acc_roll.abs()))
            } else {
                (wx, self.rewind_peak_pitch.abs().max(self.acc_pitch.abs()))
            };
            if peak_deg >= 150.0 {
                self.flick_axis = 0;
                self.flick_age = 0.0;
            } else if self.flick_age <= 0.65 && cur * self.flick_peak_sign <= -320.0 && self.cooldown_flick == 0.0 {
                self.award(Trick::JuicyFlick, speed);
                self.cooldown_flick = 0.85;
                self.cooldown_rewind = 0.85;
                if self.flick_axis == 1 {
                    self.acc_roll = 0.0;
                    self.rewind_peak_roll = 0.0;
                    self.rewind_roll_age = 0.0;
                } else {
                    self.acc_pitch = 0.0;
                    self.rewind_peak_pitch = 0.0;
                    self.rewind_pitch_age = 0.0;
                }
                self.flick_axis = 0;
                self.flick_age = 0.0;
            } else if self.flick_age > 0.65 {
                self.flick_axis = 0;
                self.flick_age = 0.0;
            }
        }

        // Full pitch maneuvers: Barani, Matty Flip, Power Loop, Backflip, Frontflip.
        if self.cooldown_flip == 0.0 && self.acc_pitch.abs() >= 300.0 {
            let v_fwd = dot3(vel, body_fwd);
            let h_speed = libm::hypotf(vel[0], vel[1]);
            let arc = self.alt_max - self.alt_min;
            let trick = if self.acc_pitch < 0.0 && self.acc_yaw.abs() >= 150.0 {
                self.acc_yaw = 0.0;
                self.cooldown_yaw = 0.50;
                Trick::Barani
            } else if v_fwd < -1.5 {
                Trick::MattyFlip
            } else if arc >= 4.5 && h_speed >= 5.5 {
                Trick::PowerLoop
            } else if self.acc_pitch > 0.0 {
                Trick::BackFlip
            } else {
                Trick::FrontFlip
            };
            self.award(trick, speed);
            self.cooldown_flip = 0.60;
            self.acc_pitch = 0.0;
            self.rewind_peak_pitch = 0.0;
            self.rewind_pitch_age = 0.0;
            self.inverted_secs = 0.0;
            self.alt_min = altitude;
            self.alt_max = altitude;
        }

        // Full Roll.
        if self.cooldown_roll == 0.0 && self.acc_roll.abs() >= 305.0 {
            self.award(Trick::Roll, speed);
            self.cooldown_roll = 0.55;
            self.acc_roll = 0.0;
            self.rewind_peak_roll = 0.0;
            self.rewind_roll_age = 0.0;
            self.inverted_secs = 0.0;
        }

        // Rewind: partial rotation (>= 150 deg) unwound back >= 140 deg on roll or pitch.
        if self.acc_roll.abs() > self.rewind_peak_roll.abs()
            && (self.rewind_peak_roll == 0.0 || self.acc_roll * self.rewind_peak_roll >= 0.0)
        {
            self.rewind_peak_roll = self.acc_roll;
            self.rewind_roll_age = 0.0;
        } else if self.rewind_peak_roll.abs() >= 120.0 {
            self.rewind_roll_age += dt;
            let pull_back = (self.rewind_peak_roll - self.acc_roll) * self.rewind_peak_roll.signum();
            if self.rewind_peak_roll.abs() >= 150.0
                && pull_back >= 140.0
                && self.rewind_roll_age <= 1.2
                && self.cooldown_rewind == 0.0
                && self.cooldown_roll == 0.0
            {
                self.award(Trick::Rewind, speed);
                self.cooldown_rewind = 0.9;
                self.cooldown_roll = 0.55;
                self.acc_roll = 0.0;
                self.rewind_peak_roll = 0.0;
                self.rewind_roll_age = 0.0;
            } else if self.rewind_roll_age > 1.2 {
                self.rewind_peak_roll = 0.0;
                self.rewind_roll_age = 0.0;
            }
        }

        if self.acc_pitch.abs() > self.rewind_peak_pitch.abs()
            && (self.rewind_peak_pitch == 0.0 || self.acc_pitch * self.rewind_peak_pitch >= 0.0)
        {
            self.rewind_peak_pitch = self.acc_pitch;
            self.rewind_pitch_age = 0.0;
        } else if self.rewind_peak_pitch.abs() >= 120.0 {
            self.rewind_pitch_age += dt;
            let pull_back = (self.rewind_peak_pitch - self.acc_pitch) * self.rewind_peak_pitch.signum();
            if self.rewind_peak_pitch.abs() >= 150.0
                && pull_back >= 140.0
                && self.rewind_pitch_age <= 1.2
                && self.cooldown_rewind == 0.0
                && self.cooldown_flip == 0.0
            {
                self.award(Trick::Rewind, speed);
                self.cooldown_rewind = 0.9;
                self.cooldown_flip = 0.55;
                self.acc_pitch = 0.0;
                self.rewind_peak_pitch = 0.0;
                self.rewind_pitch_age = 0.0;
            } else if self.rewind_pitch_age > 1.2 {
                self.rewind_peak_pitch = 0.0;
                self.rewind_pitch_age = 0.0;
            }
        }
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
