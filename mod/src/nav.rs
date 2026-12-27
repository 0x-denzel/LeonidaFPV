//! Pilot marker, pause-map blip tracking, and GTA waypoint-style direction radar telemetry.

use alloc::format;
use alloc::string::String;
use core::cell::UnsafeCell;

use zrox::{Blip, BlipType, Game, GameEvent, Vec3};

use crate::math::{atan2f, hypotf, tanf};

struct NavState {
    player_blip: Option<Blip>,
    waypoint: Option<[f32; 2]>,
}

struct Slot(UnsafeCell<NavState>);
unsafe impl Sync for Slot {}

static STATE: Slot = Slot(UnsafeCell::new(NavState {
    player_blip: None,
    waypoint: None,
}));

fn state() -> &'static mut NavState {
    // SAFETY: Z-ROX home thread only.
    unsafe { &mut *STATE.0.get() }
}

/// Updates tracked map waypoint coordinates from game events.
pub fn on_event(ev: &GameEvent<'_>) {
    match ev {
        GameEvent::WaypointSet { x, y } => {
            if x.is_finite() && y.is_finite() {
                state().waypoint = Some([*x, *y]);
            }
        }
        GameEvent::WaypointCleared | GameEvent::WaypointReached { .. } => {
            state().waypoint = None;
        }
        _ => {}
    }
}

pub fn waypoint() -> Option<[f32; 2]> {
    state().waypoint
}

/// Keeps a friendly "Pilot" blip attached to the player ped on the pause/minimap while flying.
pub fn sync_blip(game: &Game<'_>, enabled: bool) {
    if !enabled {
        clear_blip(game);
        return;
    }
    let st = state();
    if let Some(b) = st.player_blip {
        if game.blip_exists(b) {
            return;
        }
        st.player_blip = None;
    }
    let Ok(ped) = game.player() else { return };
    let created = game
        .add_blip_on_ped(BlipType::LOCATION, &ped)
        .or_else(|_| ped.position().and_then(|pos| game.add_blip(BlipType::LOCATION, pos)));
    if let Ok(b) = created {
        let _ = game.set_blip_style(b, BlipType::FRIENDLY, true);
        let _ = game.set_blip_name(b, "Pilot");
        st.player_blip = Some(b);
    }
}

/// Removes the pilot blip when leaving FPV or unloading.
pub fn clear_blip(game: &Game<'_>) {
    if let Some(b) = state().player_blip.take() {
        if game.blip_exists(b) {
            let _ = game.remove_blip(b);
        }
    }
}

fn norm3(v: [f32; 3]) -> Option<[f32; 3]> {
    let len = hypotf(hypotf(v[0], v[1]), v[2]);
    if !len.is_finite() || len < 1e-4 {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn wrap180(mut deg: f32) -> f32 {
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg < -180.0 {
        deg += 360.0;
    }
    deg
}

pub struct NavInput {
    pub drone_pos: Vec3,
    pub cam_fwd: [f32; 3],
    pub cam_right: [f32; 3],
    pub fov_y_deg: f32,
    pub wide: bool,
    pub pilot_pos: Option<Vec3>,
    pub waypoint: Option<[f32; 2]>,
    pub rth_state: u32,
    pub radar_on: bool,
    pub minimap_on: bool,
    pub marker_on: bool,
}

/// Computes compass heading, pilot/waypoint relative bearings, in-view projected pilot coords,
/// and RTH state encoded as `"nav:<radar>,<hdg>,<h_deg>,<h_dist>,<wp_on>,<wp_deg>,<wp_dist>,<pm_on>,<pm_u>,<pm_v>,<pm_dist>,<rth>"`.
/// Field 0: `1` = custom top compass active, `2` = native GTA minimap top compass active (keep sticks pushed down), `0` = off.
pub fn format_payload(inp: &NavInput) -> Option<String> {
    if !inp.radar_on && !inp.minimap_on && !inp.marker_on && inp.rth_state == 0 {
        return None;
    }
    let fwd = norm3(inp.cam_fwd)?;
    let right = norm3(inp.cam_right)?;
    let up = norm3(cross3(right, fwd))?;

    // Compass heading: 0 = North (+Y), 90 = East (+X).
    let hdg_rad = atan2f(fwd[0], fwd[1]);
    let mut hdg_deg = hdg_rad * 57.29578;
    if hdg_deg < 0.0 {
        hdg_deg += 360.0;
    }

    let (mut h_deg, mut h_dist) = (0.0f32, 0.0f32);
    let (mut pm_mode, mut pm_u, mut pm_v, mut pm_dist) = (0u8, 0.5f32, 0.5f32, 0.0f32);

    if let Some(p) = inp.pilot_pos {
        let dx = p.x - inp.drone_pos.x;
        let dy = p.y - inp.drone_pos.y;
        h_dist = hypotf(dx, dy);
        if h_dist > 0.2 {
            let target_rad = atan2f(dx, dy);
            h_deg = wrap180((target_rad - hdg_rad) * 57.29578);
        }

        if inp.marker_on {
            let d = [dx, dy, (p.z + 1.45) - inp.drone_pos.z];
            let dist_3d = hypotf(h_dist, d[2]);
            pm_dist = h_dist;
            let zc = dot3(d, fwd);
            let xc = dot3(d, right);
            if dist_3d > 2.5 {
                let half_y = (inp.fov_y_deg.clamp(3.0, 145.0) * 0.5) * 0.017453292; // zoomed in it is a few degrees
                let tan_y = tanf(half_y).max(0.02);
                let aspect = if inp.wide { 16.0 / 9.0 } else { 4.0 / 3.0 };
                let tan_x = tan_y * aspect;
                if zc > 1.2 {
                    let u = 0.5 + 0.5 * (xc / (zc * tan_x));
                    let v = 0.5 - 0.5 * (dot3(d, up) / (zc * tan_y));
                    if u < 0.04 {
                        pm_mode = 2;
                    } else if u > 0.96 {
                        pm_mode = 3;
                    } else {
                        pm_mode = 1;
                        pm_u = u;
                        pm_v = v.clamp(0.08, 0.88);
                    }
                } else if xc < 0.0 {
                    pm_mode = 2;
                } else {
                    pm_mode = 3;
                }
            }
        }
    }

    let (wp_on, wp_deg, wp_dist) = if let Some([wx, wy]) = inp.waypoint {
        let dx = wx - inp.drone_pos.x;
        let dy = wy - inp.drone_pos.y;
        let dist = hypotf(dx, dy);
        let rel = if dist > 0.2 {
            wrap180((atan2f(dx, dy) - hdg_rad) * 57.29578)
        } else {
            0.0
        };
        (1, rel, dist)
    } else {
        (0, 0.0, 0.0)
    };

    let top_mode = if inp.radar_on { 1 } else if inp.minimap_on { 2 } else { 0 };
    Some(format!(
        "nav:{},{:.0},{:.0},{:.0},{},{:.0},{:.0},{},{:.2},{:.2},{:.0},{}",
        top_mode,
        hdg_deg,
        h_deg,
        h_dist,
        wp_on,
        wp_deg,
        wp_dist,
        pm_mode,
        pm_u,
        pm_v,
        pm_dist,
        inp.rth_state
    ))
}
