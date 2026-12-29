//! Test builds only (`cargo build --release --features jitter-test`, and fpvhost with
//! `-DLEONIDA_JITTER_TEST=1`): B turns the steady camera (fpvhost\camera_clock.h) off and on in flight.

use core::sync::atomic::{AtomicU64, Ordering};

use zrox::Game;

const KEY: i32 = 0x42;

static STARTED: AtomicU64 = AtomicU64::new(0);
static TOOK: AtomicU64 = AtomicU64::new(0);
static USUAL: AtomicU64 = AtomicU64::new(0);

/// Around each of our ticks: says when the game froze, and how much of it was our own work.
pub struct Tick(u64);

impl Tick {
    pub fn start(flying: bool) -> Self {
        let now = zrox_rt::sys::now_us();
        let before = STARTED.swap(now, Ordering::Relaxed);
        let gap = now.saturating_sub(before);
        let usual = USUAL.load(Ordering::Relaxed);
        if before != 0 && usual != 0 && gap > usual + usual / 2 + 15_000 {
            zrox::log!("freeze: {} ms between ticks (usual {}), our tick before it took {:.1} ms, {}",
                gap / 1000, usual / 1000, TOOK.load(Ordering::Relaxed) as f32 / 1000.0, if flying { "flying" } else { "on foot" });
        }
        let gap = gap.min(200_000);
        USUAL.store(if usual == 0 { gap } else { (usual * 15 + gap) / 16 }, Ordering::Relaxed);
        Tick(now)
    }
}

impl Drop for Tick {
    fn drop(&mut self) {
        TOOK.store(zrox_rt::sys::now_us().saturating_sub(self.0), Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct JitterTest {
    was: bool,
    off: bool,
}

impl JitterTest {
    pub fn tick(&mut self, game: &Game<'_>, allowed: bool) {
        let down = allowed && zrox_rt::win32::async_key_down(KEY);
        let pressed = down && !self.was;
        self.was = down;
        if !pressed {
            return;
        }
        let Ok(b) = crate::bridge::get() else { return };
        self.off = !self.off;
        b.send_host_cmd_args(99, self.off as i32, 0, 0, 0, [0.0; 4]);
        zrox::log!("jitter test: steady camera {}", if self.off { "OFF" } else { "ON" });
        let _ = game.notify(if self.off { "Steady camera OFF" } else { "Steady camera ON" });
    }
}
