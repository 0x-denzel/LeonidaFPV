//! The drone's LEDs light the world around it: up to four game lights a frame, where fpvhost puts them
//! (leds.h). Range, brightness and height are Vice City FPV's (bwcon, GPL-3.0).
//!
//! The game empties its list of lights once a frame, so each has to be added again in every frame.
//! Our own tick is a job the game runs near the start or the end of a frame: two could land between
//! the same two resets, which lit the ground twice as bright, and the next frame got none and was
//! dark. That was the flicker. The lights are now added right after the reset itself, from the
//! drone's pose at that moment.
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};

use zrox::commands::Args;
use zrox::{hooks, Game, Vec3};
use zrox_rt::hooks::CallSite;
use zrox_rt::layout::game::SUPPORTED;
use zrox_rt::sys;

use crate::bridge::{self, Bridge};
use crate::gear::checked;
use crate::model;

const DRAW_LIGHT: (u64, usize) = (0xf206_d80b_2d26_1fb3, 0x03c0_7a90);
/// What that command calls: `void(const Vec4*, i32 r, i32 g, i32 b, f32 range, f32 intensity)`. The
/// game's add-light function under it takes the light list's own lock.
const ADD_LIGHT_RVA: usize = 0x03c3_4b80;
/// `void()`: swaps and empties the light lists. Called from one place, once a frame.
const RESET_RVA: u32 = 0x054c_1c20;
const RESET_CALL_RVA: u32 = 0x0041_aa54;

const RANGE_M: f32 = 8.0;
const INTENSITY: f32 = 4.0;
/// Just under the frame, so the drone's own body doesn't shade the ground.
const DROP_M: f32 = 0.06;
/// The lights go out when the flight's tick has been away this long (its longest wait so far: 219 ms).
const HOLD_MS: u64 = 500;
const LOG_MS: u64 = 30_000;

static HOOKED: AtomicBool = AtomicBool::new(false);
static LIT_UNTIL: AtomicU64 = AtomicU64::new(0);
/// Ticks since the last reset, and for the log: frames, those left dark, and those in which the tick
/// ran not at all or more than once (what used to flicker).
static TICKS: AtomicU32 = AtomicU32::new(0);
static FRAMES: AtomicU32 = AtomicU32::new(0);
static DARK: AtomicU32 = AtomicU32::new(0);
static MISSED: AtomicU32 = AtomicU32::new(0);
static TWICE: AtomicU32 = AtomicU32::new(0);
static LOG_AT: AtomicU64 = AtomicU64::new(0);

#[repr(C, align(16))]
struct Vec4([f32; 4]);

pub fn install() {
    let site = CallSite { call_rva: RESET_CALL_RVA, original_rva: RESET_RVA, replacement: after_reset as *const c_void };
    // SAFETY: game build 1.0.2.1 (the loader links only into it); the SDK checks that the site is
    // still a call of the stock reset, and the replacement has its signature.
    match unsafe { hooks::redirect_with_tail_jumps(hooks::game_base(), SUPPORTED.size_of_image as usize, &[site], &[]) } {
        Ok(status) => {
            HOOKED.store(true, Relaxed);
            zrox::log!("leonidafpv: LED light hook {status:?}");
        }
        Err(e) => zrox::log!("leonidafpv: LED light hook unavailable ({e}); the lights may flicker"),
    }
}

/// The lit LEDs in the world, at the drone's pose right now.
fn each(b: &Bridge, drone: Vec3, rows: [Vec3; 3], mut light: impl FnMut(Vec3, [i32; 3])) -> bool {
    let (count, at, rgb) = b.led_lights();
    let [right, forward, up] = rows;
    let mut any = false;
    for i in 0..count.min(4) {
        let [x, y, z] = at[i];
        let p = drone + right * x + forward * y + up * z - Vec3::UP * DROP_M;
        if p.is_finite() {
            let c = rgb[i];
            light(p, [(c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32]);
            any = true;
        }
    }
    any
}

unsafe extern "system" fn after_reset() {
    let reset: unsafe extern "system" fn() = core::mem::transmute(hooks::game_base() + RESET_RVA as usize);
    reset();
    if sys::now_ms() >= LIT_UNTIL.load(Relaxed) {
        return;
    }
    let Ok(b) = bridge::get() else { return };
    if b.led_color() == 0 {
        return;
    }
    let add: unsafe extern "system" fn(*const Vec4, i32, i32, i32, f32, f32) =
        core::mem::transmute(hooks::game_base() + ADD_LIGHT_RVA);
    let lit = each(b, b.position(), model::rows(b.rotation()), |p, [r, g, bl]| {
        add(&Vec4([p.x, p.y, p.z, 0.0]), r, g, bl, RANGE_M, INTENSITY);
    });
    FRAMES.fetch_add(1, Relaxed);
    DARK.fetch_add(!lit as u32, Relaxed);
    match TICKS.swap(0, Relaxed) {
        0 => MISSED.fetch_add(1, Relaxed),
        1 => 0,
        _ => TWICE.fetch_add(1, Relaxed),
    };
}

/// Every tick of a flight: keeps the lights on.
pub fn draw(game: &Game<'_>, b: &Bridge, drone: Vec3, rows: [Vec3; 3]) {
    if b.led_color() == 0 || !checked(game, DRAW_LIGHT) {
        stop();
        return;
    }
    if !HOOKED.load(Relaxed) {
        each(b, drone, rows, |p, [r, g, bl]| {
            let mut a = Args::new();
            a.vec3(p).i32(r).i32(g).i32(bl).f32(RANGE_M).f32(INTENSITY);
            // SAFETY: (vec3, i32 r, g, b, f32 range, f32 intensity), the handler checked above.
            let _ = unsafe { game.call_by_hash(DRAW_LIGHT.0, &a, 0) };
        });
        return;
    }
    let now = sys::now_ms();
    if now >= LIT_UNTIL.load(Relaxed) {
        // A new flight, or back from a pause.
        for n in [&TICKS, &FRAMES, &DARK, &MISSED, &TWICE] {
            n.store(0, Relaxed);
        }
        LOG_AT.store(now + LOG_MS, Relaxed);
    }
    TICKS.fetch_add(1, Relaxed);
    LIT_UNTIL.store(now + HOLD_MS, Relaxed);
    if now >= LOG_AT.load(Relaxed) {
        LOG_AT.store(now + LOG_MS, Relaxed);
        zrox::log!("lights: {} frames, {} dark; the tick missed {} and ran twice in {}",
            FRAMES.swap(0, Relaxed), DARK.swap(0, Relaxed), MISSED.swap(0, Relaxed), TWICE.swap(0, Relaxed));
    }
}

/// The flight is over.
pub fn stop() {
    LIT_UNTIL.store(0, Relaxed);
}
