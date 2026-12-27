//! Test builds only (`cargo build --release --features splash-test`): B plays the next water splash
//! where the view meets the water, M plays the same one again. Vodka's bindings use neither (K and
//! J turn its camera). The effects are in research/water-splash.md.

use zrox::{look_direction, EffectOptions, Game, ParticleEffect, Vec3};

const NEXT_KEY: i32 = 0x42;
const AGAIN_KEY: i32 = 0x4D;
/// How far ahead of the camera the splash may be, m.
const NEAREST: f32 = 5.0;
const FARTHEST: f32 = 15.0;
/// The jet follows the hit, as the hole in the water closes.
const JET_AFTER_MS: u64 = 250;

/// The standard and the thrown object splash together (the user's pick), bigger and deeper.
struct Mix {
    label: &'static str,
    scale: f32,
    /// How far under the surface it starts, m.
    depth: f32,
    jet: bool,
}

const MIXES: [Mix; 7] = [
    Mix { label: "normal size", scale: 1.0, depth: 0.0, jet: false },
    Mix { label: "1.5x", scale: 1.5, depth: 0.0, jet: false },
    Mix { label: "2x", scale: 2.0, depth: 0.0, jet: false },
    Mix { label: "2x, starts deeper", scale: 2.0, depth: 0.4, jet: false },
    Mix { label: "2x, then a jet", scale: 2.0, depth: 0.0, jet: true },
    Mix { label: "3x", scale: 3.0, depth: 0.0, jet: false },
    Mix { label: "3x, starts deeper, then a jet", scale: 3.0, depth: 0.6, jet: true },
];

#[derive(Default)]
pub struct SplashTest {
    next_was: bool,
    again_was: bool,
    at: Option<usize>,
    /// The jet still to come: when, where and its scale.
    jet: Option<(u64, Vec3, f32)>,
}

impl SplashTest {
    pub fn tick(&mut self, game: &Game<'_>, allowed: bool) {
        if let Some((_, at, scale)) = self.jet.take_if(|j| game.now_ms() >= j.0) {
            play(game, "obj_splash_backjet", at, scale);
        }
        let next = allowed && zrox_rt::win32::async_key_down(NEXT_KEY);
        let again = allowed && zrox_rt::win32::async_key_down(AGAIN_KEY);
        let step = if next && !self.next_was {
            Some(self.at.map_or(0, |i| (i + 1) % MIXES.len()))
        } else if again && !self.again_was {
            Some(self.at.unwrap_or(0))
        } else {
            None
        };
        (self.next_was, self.again_was) = (next, again);
        let Some(i) = step else { return };
        let Some(surface) = spot(game) else {
            let _ = game.notify("Splash test: no water ahead, face the water and press again");
            return;
        };
        self.at = Some(i);
        let mix = &MIXES[i];
        let at = Vec3::new(surface.x, surface.y, surface.z - mix.depth);
        let standard = play(game, "obj_splash_in", at, mix.scale);
        let thrown = play(game, "obj_splash_in_thrown", at, mix.scale);
        self.jet = mix.jet.then(|| (game.now_ms() + JET_AFTER_MS, surface, mix.scale));
        let _ = game.notify(&alloc::format!(
            "Splash {} of {}: {}{}",
            i + 1, MIXES.len(), mix.label, if standard && thrown { "" } else { " (not loaded, press M to retry)" }
        ));
    }
}

fn play(game: &Game<'_>, name: &str, at: Vec3, scale: f32) -> bool {
    let r = game.play_particle_effect(ParticleEffect::from_name(name), at, EffectOptions { scale, ..Default::default() });
    zrox::log!("splash test: {name} x{scale:.1} at ({:.1}, {:.1}, {:.2}): {r:?}", at.x, at.y, at.z);
    r.is_ok()
}
/// Where the view meets the water, kept between NEAREST and FARTHEST ahead.
fn spot(game: &Game<'_>) -> Option<Vec3> {
    let view = game.rendered_camera();
    let look = look_direction(view.rotation);
    let flat = Vec3::new(look.x, look.y, 0.0);
    let level = flat.length();
    let ahead = if level > 0.01 { flat * (1.0 / level) } else { Vec3::ZERO };
    let height = |d: f32| {
        let p = view.position + ahead * d;
        game.water_height(p).ok().flatten().map(|z| Vec3::new(p.x, p.y, z))
    };
    let first = height(NEAREST).or_else(|| height(FARTHEST))?;
    let drop = view.position.z - first.z;
    let reach = if look.z < -0.05 && drop > 0.0 { drop * level / -look.z } else { 8.0 };
    height(reach.clamp(NEAREST, FARTHEST)).or(Some(first))
}
