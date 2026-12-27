//! The game's own drone races, flown by libfpv. The race goes on in the game: the player sits in its
//! drone, which is moved to where libfpv's is each tick, so its gates, timer and results all work.
//! fpvhost reads the race's state (race_state.h). Ported from Vice City FPV (bwcon, GPL-3.0).
use alloc::string::String;
use core::cell::UnsafeCell;

use zrox::commands::Args;
use zrox::{Game, ScriptHandle, Vec3};

use crate::bridge::Bridge;
use crate::gear::checked;
use crate::race_run::{self, Trail, Watch};

/// The race's drone, `dzy200`.
const DRONE_MODEL: u64 = 0xa63b_aa8e_11cb_bcff;
/// It waits far below the map until the race puts it at its start.
const PLACED_ABOVE_Z: f32 = -50.0;
const LOOK_EVERY_MS: u64 = 250;
/// The race's own camera shows for a moment after the drone is placed.
const CAMERA_WAIT_MS: u64 = 3000;
/// The game moves its drone itself between runs: further than this is a new start.
const MOVED_M: f32 = 5.0;

pub(crate) const FREEZE: (u64, usize) = (0x294e_68ab_8261_0485, 0x03c0_8a00);
const SET_COORDS: (u64, usize) = (0x53e2_5c7a_dc65_ccae, 0x03c1_36d0);
const SET_ROTATION: (u64, usize) = (0x0121_bbe1_6337_ceb2, 0x03c1_4d00);
pub(crate) const SET_VISIBLE: (u64, usize) = (0x37b2_7ed0_e86b_4b03, 0x03c1_4f80);

/// The race's drone with the player in it.
#[derive(Clone, Copy)]
pub struct Seat {
    pub handle: ScriptHandle,
    pub address: usize,
    pub at: Vec3,
    pub heading: f32,
}

pub fn seat(game: &Game<'_>) -> Option<Seat> {
    let player = game.player().ok()?;
    let v = player.vehicle().ok()??;
    let v = v.entity();
    if v.model().ok()?.hash() != DRONE_MODEL {
        return None;
    }
    let (at, heading) = (v.position().ok()?, v.heading().ok()?);
    (at.is_finite() && heading.is_finite()).then_some(Seat { handle: v.handle().ok()?, address: v.address(), at, heading })
}

/// Every command a take-over needs is where the static reading found it.
fn supported(game: &Game<'_>) -> bool {
    [FREEZE, SET_COORDS, SET_ROTATION, SET_VISIBLE].into_iter().all(|c| checked(game, c))
}

pub(crate) fn flag(game: &Game<'_>, command: (u64, usize), entity: ScriptHandle, on: bool) {
    let mut a = Args::new();
    a.handle(entity).bool(on);
    // SAFETY: (Handle entity, bool), checked by the caller (`supported`, or gear.rs) before.
    let _ = unsafe { game.call_by_hash(command.0, &a, 0) };
}

/// Looks for the race's drone between flights.
struct Lookout {
    next: u64,
    placed_since: Option<u64>,
    /// The drone the player took back from libfpv: not again until they leave it.
    declined: Option<usize>,
    seat: Option<Seat>,
}

struct Slot(UnsafeCell<Lookout>);
// SAFETY: the mod's home thread only, like lib.rs's FLIGHT.
unsafe impl Sync for Slot {}
static LOOKOUT: Slot = Slot(UnsafeCell::new(Lookout { next: 0, placed_since: None, declined: None, seat: None }));

fn lookout() -> &'static mut Lookout {
    // SAFETY: home thread only, no reference outlives a call.
    unsafe { &mut *LOOKOUT.0.get() }
}

/// The race's drone at its start, if the player sits in it now.
pub fn waiting(game: &Game<'_>) -> Option<Seat> {
    seat(game).filter(|s| s.at.z > PLACED_ABOVE_Z && supported(game))
}

/// Without a flight: true when libfpv should take the race's drone now.
pub fn look(game: &Game<'_>, b: &Bridge, now: u64) -> bool {
    let l = lookout();
    if now < l.next {
        return false;
    }
    l.next = now + LOOK_EVERY_MS;
    let was = l.seat.is_some();
    l.seat = seat(game);
    b.set_race_in(l.seat.is_some(), false);
    let Some(s) = l.seat else {
        l.placed_since = None;
        l.declined = None;
        return false;
    };
    if !was {
        zrox::log!("leonidafpv: race: the player is in the race's drone, commands {}", if supported(game) { "found" } else { "NOT where expected" });
    }
    if s.at.z <= PLACED_ABOVE_Z {
        l.placed_since = None;
        return false;
    }
    let since = *l.placed_since.get_or_insert(now);
    l.declined != Some(s.address) && b.race_takeover() && supported(game)
        && !race_run::game_has_controls(b.race_state())
        && (!game.cameras_rendering() || now.saturating_sub(since) >= CAMERA_WAIT_MS)
}

/// No take-over of this drone by itself until the player has left it.
pub fn decline(address: usize) {
    lookout().declined = Some(address);
}

/// A race libfpv flies.
pub struct Race {
    seat: Seat,
    start: Vec3,
    heading: f32,
    watch: Watch,
    trail: Trail,
    placed: Vec3,
    hidden: Option<bool>,
    next_look: u64,
    moved_at: u64,
    /// A restart asked for, sent once the host is free.
    wanted: Option<(Vec3, f32)>,
}

impl Race {
    pub fn begin(game: &Game<'_>, seat: Seat, now: u64) -> Self {
        flag(game, FREEZE, seat.handle, true);
        zrox::log!("leonidafpv: race: libfpv flies from ({:.1}, {:.1}, {:.1}) heading {:.2}", seat.at.x, seat.at.y, seat.at.z, seat.heading);
        Self {
            seat,
            start: seat.at,
            heading: seat.heading,
            watch: Watch::default(),
            trail: Trail::default(),
            placed: seat.at,
            hidden: None,
            next_look: now + LOOK_EVERY_MS,
            moved_at: now,
            wanted: None,
        }
    }

    pub fn address(&self) -> usize {
        self.seat.address
    }

    pub fn game_has_controls(&self) -> bool {
        race_run::game_has_controls(self.watch.state())
    }

    /// The player still sits in the drone this race began with.
    pub fn goes_on(&mut self, game: &Game<'_>, now: u64) -> bool {
        if now >= self.next_look {
            self.next_look = now + LOOK_EVERY_MS;
            return seat(game).is_some_and(|s| s.address == self.seat.address);
        }
        true
    }

    /// Back along the flown line, or to the start.
    pub fn back(&mut self) {
        let to = if self.watch.state() == race_run::RACING { self.trail.back() } else { None };
        self.wanted = Some(to.map_or((self.start, self.heading), |([x, y, z], h)| (Vec3::new(x, y, z), h)));
    }

    pub fn restart(&mut self) {
        self.trail.clear();
        self.wanted = Some((self.start, self.heading));
    }

    /// Follows the race's state and moves the drone where it belongs. True: it was just moved.
    pub fn step(&mut self, game: &Game<'_>, b: &Bridge, drone: Vec3, now: u64) -> bool {
        let timer = zrox::commands::game_timer(game);
        let state = b.race_state();
        // The game sets its drone back between runs, or to another route's start.
        if state != race_run::RACING && state >= 0 {
            if let Some(s) = game.vehicle_from_handle(self.seat.handle).and_then(|v| {
                let e = v.entity();
                Some((e.position().ok()?, e.heading().ok()?))
            }).filter(|(p, h)| p.is_finite() && h.is_finite() && p.z > PLACED_ABOVE_Z && p.distance(self.placed) > MOVED_M) {
                zrox::log!("leonidafpv: race: the game moved its drone to ({:.1}, {:.1}, {:.1})", s.0.x, s.0.y, s.0.z);
                (self.start, self.heading) = s;
                self.placed = s.0;
                self.restart();
            }
        }
        if self.watch.step(state, timer) {
            zrox::log!("leonidafpv: race: it begins again");
            self.restart();
        }
        if self.wanted.is_some() && b.host_idle() {
            if let Some((at, heading)) = self.wanted.take() {
                b.race_go_to(at, heading);
                self.moved_at = now;
                return true;
            }
        }
        if state == race_run::RACING && b.armed() && b.flags() & (crate::bridge::FLAG_CRASHED | crate::bridge::FLAG_ON_GROUND) == 0
            && crate::world::ground_clearance().is_some()
        {
            let v = b.velocity();
            self.trail.push(now, [drone.x, drone.y, drone.z], [v.x, v.y, v.z]);
        }
        false
    }

    /// A jump that this race asked for itself, not libfpv's own F4 reset.
    pub fn just_moved(&self, now: u64) -> bool {
        now.saturating_sub(self.moved_at) < 1000
    }

    /// The race's drone goes where libfpv's is; it shows from outside only.
    pub fn place(&mut self, game: &Game<'_>, at: Vec3, rows: [Vec3; 3], fpv_view: bool) {
        let mut a = Args::new();
        a.handle(self.seat.handle).vec3(at).bool(false).bool(false).bool(false).f32(0.0);
        // SAFETY: (Handle entity, vec3, bool, bool, bool, f32), checked in `supported`.
        let _ = unsafe { game.call_by_hash(SET_COORDS.0, &a, 0) };
        self.placed = at;
        let r = zrox_rt::math::rotation_of(rows);
        let mut a = Args::new();
        a.handle(self.seat.handle).vec3(Vec3::new(r.pitch, r.roll, r.yaw)).i32(2).bool(false);
        // SAFETY: (Handle entity, vec3 pitch roll heading, i32 order, bool), checked in `supported`.
        let _ = unsafe { game.call_by_hash(SET_ROTATION.0, &a, 0) };
        if self.hidden != Some(fpv_view) {
            self.hidden = Some(fpv_view);
            flag(game, SET_VISIBLE, self.seat.handle, !fpv_view);
        }
    }

    /// Gives the drone back to the game, if it still has it.
    pub fn release(&self, game: &Game<'_>) {
        if game.vehicle_from_handle(self.seat.handle).is_some_and(|v| v.entity().address() == self.seat.address) {
            flag(game, SET_VISIBLE, self.seat.handle, true);
            flag(game, FREEZE, self.seat.handle, false);
        }
    }

    pub fn line(&self, game: &Game<'_>, b: &Bridge) -> Option<String> {
        let (route, final_ms, target) = b.race_times();
        let elapsed = self.watch.elapsed(zrox::commands::game_timer(game));
        race_run::line(self.watch.state(), route, elapsed, final_ms, target)
    }
}
