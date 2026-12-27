//! A drone goes into the water (fpvhost\water.h decides what that does to it). Every drone makes a
//! splash, with a jet of water after a heavy or fast hit. One that water kills is shown from outside
//! while it sinks, and this finds the free place in the air where fpvhost puts it back. The effects
//! are in research/water-splash.md.

use core::cell::UnsafeCell;

use zrox::query::Hits;
use zrox::{Camera, EffectOptions, Game, ParticleEffect, Rotation, Vec3};

use crate::bridge::{self, Bridge};

/// The user's pick: the standard and the thrown object splash together, at twice their size.
const SCALE: f32 = 2.0;
/// The jet follows the hit, as the hole in the water closes.
const JET_AFTER_MS: u64 = 250;
/// The outside camera: from behind where it came from, a little to the side.
const CAM_BACK: f32 = 6.0;
const CAM_UP: f32 = 2.2;
const CAM_FOV: f32 = 55.0;
/// Where it comes back: over the water, and the least that will do under a bridge.
const UP_QUAD: f32 = 15.0;
const UP_WING: f32 = 30.0;
const UP_LEAST: f32 = 3.0;

#[derive(Default)]
struct State {
    /// The last splash fpvhost told of (None before the first look).
    seen: Option<i32>,
    /// The jet still to come: when and where.
    jet: Option<(u64, Vec3)>,
    camera: Option<Camera>,
    /// The place to send once fpvhost is free to take a command.
    place: Option<(Vec3, f32)>,
}

struct Slot(UnsafeCell<Option<State>>);
unsafe impl Sync for Slot {}
static STATE: Slot = Slot(UnsafeCell::new(None));

fn state() -> &'static mut State {
    // SAFETY: Z-ROX's home thread only, like the other modules.
    unsafe { &mut *STATE.0.get() }.get_or_insert_with(State::default)
}

/// Whether the outside camera shows the drone sink.
pub fn showing() -> bool {
    state().camera.is_some()
}

/// The outside camera goes; the caller gives the screen to another.
pub fn drop_camera() {
    if let Some(c) = state().camera.take() {
        if c.exists() {
            c.destroy();
        }
    }
}

/// Each tick. `fpv`: the FPV or chase camera while it has the screen (no replay).
/// True: a race's drone went in, and the race puts it back.
pub fn tick(game: &Game<'_>, b: &Bridge, fpv: Option<&Camera>, wing: bool) -> bool {
    let s = state();
    let now = game.now_ms();
    if let Some((_, at)) = s.jet.take_if(|j| now >= j.0) {
        play(game, "obj_splash_backjet", at);
    }
    let mut race_back = false;
    let seq = b.splash_seq();
    if s.seen.replace(seq).is_some_and(|was| was != seq) {
        let (at, velocity, heading, big, dies) = b.splash();
        if at.is_finite() {
            let shown = [play(game, "obj_splash_in", at), play(game, "obj_splash_in_thrown", at)];
            s.jet = big.then_some((now + JET_AFTER_MS, at));
            zrox::log!(
                "leonidafpv: water: splash at ({:.1}, {:.1}, {:.1}), {:.1} m/s, jet {big}, sinks {dies}, effects {shown:?}",
                at.x, at.y, at.z, velocity.length()
            );
            if dies && b.water_state() == 0 {
                race_back = true;
            } else if dies {
                s.place = Some((free_place(game, at, heading, if wing { UP_WING } else { UP_QUAD }), heading));
                if fpv.is_some() && s.camera.is_none() {
                    s.camera = show(game, at, velocity, heading);
                }
            }
        }
    }
    let sinks = b.water_state() == bridge::WATER_SINKS;
    if !sinks {
        s.place = None;
    } else if b.host_idle() {
        if let Some((at, heading)) = s.place.take() {
            b.water_place(at, heading);
        }
    }
    if s.camera.is_some() {
        crate::camera_guard::renew(now + 1500);
        if !sinks || fpv.is_none() || s.camera.as_ref().is_some_and(|c| !c.exists()) {
            if let Some(f) = fpv {
                let _ = game.render_cameras(f, 0);
            }
            drop_camera();
        }
    }
    race_back
}

fn play(game: &Game<'_>, name: &str, at: Vec3) -> bool {
    game.play_particle_effect(ParticleEffect::from_name(name), at, EffectOptions { scale: SCALE, ..Default::default() }).is_ok()
}

const SOLID: [Hits; 3] = [Hits::MAP, Hits::VEHICLES, Hits::OBJECTS];

fn hit(game: &Game<'_>, from: Vec3, to: Vec3) -> Option<Vec3> {
    game.raycast(from, to, SOLID[0] | SOLID[1] | SOLID[2], None).ok().flatten().map(|h| h.position)
}

/// Over the water a little behind where it went in, with nothing above the water in its way. Under
/// a bridge it stays under it.
fn free_place(game: &Game<'_>, splash: Vec3, heading: f32, up: f32) -> Vec3 {
    let ahead = Vec3::new(libm::sinf(heading), libm::cosf(heading), 0.0);
    let mut best = (0.0f32, splash + Vec3::UP * UP_LEAST);
    for back in [6.0f32, 3.0, 0.0, 10.0, -5.0] {
        let foot = splash - ahead * back + Vec3::UP * 0.3;
        let top = foot + Vec3::UP * (up + 2.0);
        let room = hit(game, foot, top).map_or(up, |p| (p.z - foot.z - 2.0).min(up));
        // From above too: a ray that starts inside something does not see it.
        let at = foot + Vec3::UP * room;
        if room < UP_LEAST || hit(game, at, foot).is_some() {
            continue;
        }
        if room > best.0 {
            best = (room, at);
        }
        if room >= up {
            break;
        }
    }
    best.1
}

fn show(game: &Game<'_>, at: Vec3, velocity: Vec3, heading: f32) -> Option<Camera> {
    let flat = Vec3::new(velocity.x, velocity.y, 0.0);
    let base = if flat.length() > 0.5 {
        libm::atan2f(-flat.y, -flat.x)
    } else {
        libm::atan2f(-libm::cosf(heading), -libm::sinf(heading))
    } + 0.35;
    let look = at + Vec3::UP * 0.3;
    let mut best = (0.0f32, look);
    // All round it, then from higher up: beside a pier or a wall only that may be free.
    for k in 0..16 {
        let angle = base + k as f32 * core::f32::consts::FRAC_PI_4;
        let (back, up) = if k < 8 { (CAM_BACK, CAM_UP) } else { (CAM_BACK * 0.5, CAM_UP * 2.2) };
        let to = at + Vec3::new(libm::cosf(angle) * back, libm::sinf(angle) * back, up);
        let full = to.distance(look);
        let room = hit(game, look, to).map_or(full, |p| (p.distance(look) - 0.6).max(0.0));
        if room > best.0 + 0.5 {
            best = (room, look + (to - look) * (room / full));
        }
        if room >= full {
            break;
        }
    }
    if best.0 < 1.2 {
        zrox::log!("leonidafpv: water: no room for the outside camera");
        return None;
    }
    let camera = game.create_camera(best.1, Rotation::default(), CAM_FOV)
        .inspect_err(|e| zrox::log!("leonidafpv: water: no outside camera: {e}")).ok()?;
    let _ = camera.look_at(best.1, look);
    if let Err(e) = game.render_cameras(&camera, 0) {
        zrox::log!("leonidafpv: water: the outside camera did not show: {e}");
        camera.destroy();
        return None;
    }
    Some(camera)
}
