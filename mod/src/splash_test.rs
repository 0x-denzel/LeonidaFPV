//! Test builds only (`cargo build --release --features splash-test`): K plays the next water splash
//! where the view meets the water, J plays the same one again. The names were read from the game's
//! own particle lists (research/water-splash.md).

use zrox::{look_direction, Asset, EffectOptions, Game, ParticleEffect, Vec3};

const NEXT_KEY: i32 = 0x4B;
const AGAIN_KEY: i32 = 0x4A;
/// How far ahead of the camera the splash may be, m.
const NEAREST: f32 = 3.0;
const FARTHEST: f32 = 15.0;

/// Each step's effects start together.
const STEPS: [&[&str]; 9] = [
    &["obj_splash_in_sm"],
    &["obj_splash_in"],
    &["obj_splash_in_thrown"],
    &["obj_splash_backjet"],
    &["obj_splash_in", "obj_splash_backjet"],
    &["obj_splash_out"],
    &["ped_splash_in_small"],
    &["ped_water_entry_surface_small"],
    &["water_splash_obj_in"],
];

#[derive(Default)]
pub struct SplashTest {
    next_was: bool,
    again_was: bool,
    at: Option<usize>,
}

impl SplashTest {
    pub fn tick(&mut self, game: &Game<'_>, allowed: bool) {
        let next = allowed && zrox_rt::win32::async_key_down(NEXT_KEY);
        let again = allowed && zrox_rt::win32::async_key_down(AGAIN_KEY);
        let step = if next && !self.next_was {
            Some(self.at.map_or(0, |i| (i + 1) % STEPS.len()))
        } else if again && !self.again_was {
            Some(self.at.unwrap_or(0))
        } else {
            None
        };
        (self.next_was, self.again_was) = (next, again);
        let Some(i) = step else { return };
        // Holds water_splash_obj_in; the others are in `core`.
        if let Err(e) = game.request_asset(Asset::particle_asset("code_core")) {
            zrox::log!("splash test: code_core: {e}");
        }
        let Some(at) = spot(game) else {
            let _ = game.notify("Splash test: no water ahead, face the water and press again");
            return;
        };
        self.at = Some(i);
        zrox::log!("splash test: {} effects loaded; code_core {:?}", game.particle_effects().len(), game.is_asset_loaded(Asset::particle_asset("code_core")));
        let mut missing = false;
        for name in STEPS[i] {
            let r = game.play_particle_effect(ParticleEffect::from_name(name), at, EffectOptions::default());
            zrox::log!("splash test: {} {name} at ({:.1}, {:.1}, {:.2}): {r:?}", i + 1, at.x, at.y, at.z);
            missing |= r.is_err();
        }
        let _ = game.notify(&alloc::format!(
            "Splash {} of {}: {}{}",
            i + 1, STEPS.len(), STEPS[i].join(" + "), if missing { " (not loaded, press J to retry)" } else { "" }
        ));
    }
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
