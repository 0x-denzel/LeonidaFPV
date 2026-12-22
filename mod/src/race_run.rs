//! The parts of a race that need no game: its clock, the medals and the way back after a crash.
//! Ported from Vice City FPV (bwcon, GPL-3.0). Tested by tools/test-race.rs.
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The game's race states (fpvhost/race_state.h).
pub const RACING: i32 = 4;
pub const RESET: i32 = 5;
pub const FINISHED: i32 = 6;
pub const RESULTS: i32 = 7;

/// The game shows its own result or menu, which needs the player's controls.
pub fn game_has_controls(state: i32) -> bool {
    state >= RESET
}

/// `m:ss.t`, cut off rather than rounded, as the game shows it.
pub fn clock(ms: i32) -> String {
    let ms = ms.max(0);
    format!("{}:{:02}.{}", ms / 60_000, ms / 1000 % 60, ms / 100 % 10)
}

/// The best medal a time still earns, with its limit. The game's time to beat is the bronze.
pub fn medal(ms: i32, target_ms: i32) -> Option<(&'static str, i32)> {
    [("GOLD", 90), ("SILVER", 95), ("BRONZE", 100)]
        .into_iter()
        .map(|(name, share)| (name, (target_ms as i64 * share / 100) as i32))
        .find(|&(_, limit)| ms <= limit)
}

/// The line over the picture: the time so far and the medal it still earns, then the result.
pub fn line(state: i32, route: i32, elapsed_ms: i32, final_ms: i32, target_ms: i32) -> Option<String> {
    if route < 1 {
        return None; // free flight, or not known yet
    }
    match state {
        RACING if target_ms <= 0 => Some(clock(elapsed_ms)),
        RACING => Some(match medal(elapsed_ms, target_ms) {
            Some((name, limit)) => format!("{}   {name} {}   -{}", clock(elapsed_ms), clock(limit), clock(limit - elapsed_ms)),
            None => format!("{}   OUT OF TIME", clock(elapsed_ms)),
        }),
        FINISHED | RESULTS if final_ms > 0 => Some(match medal(final_ms, target_ms) {
            _ if target_ms <= 0 => format!("FINISHED {}", clock(final_ms)),
            Some((name, _)) => format!("FINISHED {}   {name}", clock(final_ms)),
            None => format!("FINISHED {}   NO MEDAL", clock(final_ms)),
        }),
        _ => None,
    }
}

/// Follows the race's states: when its clock starts and when it begins again.
#[derive(Clone, Copy)]
pub struct Watch {
    state: i32,
    over: bool,
    started: Option<u32>,
}

impl Default for Watch {
    fn default() -> Self {
        Self { state: -1, over: false, started: None }
    }
}

impl Watch {
    /// True when the race begins again, so the drone belongs back at the start.
    pub fn step(&mut self, state: i32, timer: u32) -> bool {
        if state == self.state {
            return false;
        }
        self.state = state;
        if state == RACING {
            self.started = Some(timer);
        }
        if game_has_controls(state) {
            self.over = true;
            return false;
        }
        // 0 and 1 only set the race up; the drone goes back once it is being prepared.
        let again = self.over && (2..=RACING).contains(&state);
        self.over &= !again;
        again
    }

    pub fn state(&self) -> i32 {
        self.state
    }

    /// Time since the start signal, by the game's timer (which stops while it is paused).
    pub fn elapsed(&self, timer: u32) -> i32 {
        self.started.map_or(0, |at| timer.wrapping_sub(at).min(i32::MAX as u32) as i32)
    }
}

/// Where the drone flew, to go back a little after a crash.
#[derive(Default)]
pub struct Trail {
    points: Vec<([f32; 3], f32)>,
    next: u64,
}

impl Trail {
    const EVERY_MS: u64 = 500;
    const KEPT: usize = 20;
    /// Three seconds: far enough to be clear of what stopped the drone.
    const BACK: usize = 6;

    pub fn push(&mut self, now: u64, at: [f32; 3], velocity: [f32; 3]) {
        let [x, y, _] = velocity;
        if now < self.next || x * x + y * y < 4.0 {
            return;
        }
        self.next = now + Self::EVERY_MS;
        if self.points.len() == Self::KEPT {
            self.points.remove(0);
        }
        self.points.push((at, libm::atan2f(-x, y)));
    }

    /// The place to go back to and the way it faced; None: the start. What was flown after it is
    /// dropped, so going back again goes back further.
    pub fn back(&mut self) -> Option<([f32; 3], f32)> {
        let keep = self.points.len().saturating_sub(Self::BACK);
        self.points.truncate(keep + 1);
        self.points.pop()
    }

    pub fn clear(&mut self) {
        self.points.clear();
    }
}
