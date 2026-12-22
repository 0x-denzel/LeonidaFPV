//! The drone's LEDs light the world around it: up to four game lights a tick, where fpvhost puts them
//! (leds.h). Range, brightness and height are Vice City FPV's (bwcon, GPL-3.0).
use zrox::commands::Args;
use zrox::{Game, Vec3};

use crate::bridge::Bridge;
use crate::gear::checked;

const DRAW_LIGHT: (u64, usize) = (0xf206_d80b_2d26_1fb3, 0x03c0_7a90);
const RANGE_M: f32 = 8.0;
const INTENSITY: f32 = 4.0;
/// Just under the frame, so the drone's own body doesn't shade the ground.
const DROP_M: f32 = 0.06;

/// What could make the light flicker, for the log: updates with no lit LED, the longest wait
/// between two draws, and calls of the game that did nothing.
struct Watch {
    from: u64,
    last: u64,
    draws: u32,
    dark: u32,
    longest: u64,
    skipped: u32,
}
struct Slot(core::cell::UnsafeCell<Watch>);
// SAFETY: only touched on Z-ROX's home thread.
unsafe impl Sync for Slot {}
static WATCH: Slot = Slot(core::cell::UnsafeCell::new(Watch { from: 0, last: 0, draws: 0, dark: 0, longest: 0, skipped: 0 }));
const LOG_MS: u64 = 30_000;

fn watch(now: u64, lit: bool) {
    // SAFETY: home thread only, see `Slot`.
    let w = unsafe { &mut *WATCH.0.get() };
    let skipped = zrox::skipped_calls();
    if now.saturating_sub(w.last) > 1000 {
        // A new flight, or back from a pause.
        *w = Watch { from: now, last: now, draws: 0, dark: 0, longest: 0, skipped };
    }
    w.longest = w.longest.max(now - w.last);
    w.last = now;
    w.draws += 1;
    w.dark += !lit as u32;
    if now - w.from >= LOG_MS {
        zrox::log!("lights: {} updates, {} with no lit LED, longest wait {} ms, {} calls skipped",
            w.draws, w.dark, w.longest, skipped.wrapping_sub(w.skipped));
        *w = Watch { from: now, last: now, draws: 0, dark: 0, longest: 0, skipped };
    }
}

pub fn draw(game: &Game<'_>, b: &Bridge, drone: Vec3, rows: [Vec3; 3]) {
    let (count, at, rgb) = b.led_lights();
    if b.led_color() != 0 {
        watch(game.now_ms(), count != 0);
    }
    if count == 0 || !checked(game, DRAW_LIGHT) {
        return;
    }
    let [right, forward, up] = rows;
    for i in 0..count {
        let [x, y, z] = at[i];
        let p = drone + right * x + forward * y + up * z - Vec3::UP * DROP_M;
        if !p.is_finite() {
            continue;
        }
        let c = rgb[i];
        let mut a = Args::new();
        a.vec3(p).i32((c >> 16 & 255) as i32).i32((c >> 8 & 255) as i32).i32((c & 255) as i32).f32(RANGE_M).f32(INTENSITY);
        // SAFETY: (vec3, i32 r, g, b, f32 range, f32 intensity), the handler checked above.
        let _ = unsafe { game.call_by_hash(DRAW_LIGHT.0, &a, 0) };
    }
}
