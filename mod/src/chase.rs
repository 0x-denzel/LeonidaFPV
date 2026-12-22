//! Chase view, from LarpFPV's wing chase: the same game-tick pose and self-filtered surfaces as
//! the drawn aircraft. Never smooth its world position separately from the mesh.
//! A wing is followed along its nose. A quad's nose points at the ground in fast flight and goes
//! round in a flip, so a quad is followed along the way it flies, with a level horizon.
use crate::airframe::Airframe;
use crate::bridge::Plane;
use zrox::Vec3;

// Preserve the original level-flight view (1.52 m behind, 0.51 m above).
pub const RANGE: f32 = 1.60328;
const MIN_RANGE: f32 = 0.48;
const WALL_PAD: f32 = 0.08;
/// A quad this fast (m/s, level) is followed along its way, a slower one along its nose.
const WAY_MS: f32 = 3.0;
/// How quickly the view swings round to a new heading, per second.
const TURN_PER_S: f32 = 5.0;

#[derive(Clone, Copy)]
pub struct Chase {
    ratio: f32,
    /// The level way a quad is followed along. None until it is known.
    way: Option<Vec3>,
    turned_ms: u64,
    distance: f32,
    last_ms: u64,
    release_ms: u64,
    shortest: f32,
}

impl Default for Chase {
    fn default() -> Self {
        Self {
            ratio: 1.0,
            way: None,
            turned_ms: 0,
            distance: RANGE,
            last_ms: 0,
            release_ms: 0,
            shortest: RANGE,
        }
    }
}

// The flight probes have already skipped our own body and pusher and trimmed
// surface discs at gaps. Only a static disc across the camera path can shorten it.
fn clearance(origin: Vec3, back: Vec3, planes: &[Plane], mut limit: f32) -> f32 {
    for p in planes {
        if p.object != 0 || !(p.radius > 0.0) {
            continue;
        }
        let [x, y, z] = p.normal;
        let normal = Vec3::new(x, y, z);
        let into = -back.dot(normal);
        if into < 0.001 {
            continue;
        }
        let [x, y, z] = p.point;
        let relative = Vec3::new(x, y, z) - origin;
        let distance = -relative.dot(normal) / into;
        if !(0.0..limit + WALL_PAD).contains(&distance) {
            continue;
        }
        if (back * distance - relative).length() <= p.radius {
            limit = distance - WALL_PAD;
        }
    }
    limit
}

impl Chase {
    /// The same framing on the 1.30 m GT, the 0.80 m Chupito and a palm-sized whoop. A preset
    /// change also invalidates the prior aircraft's camera obstruction.
    pub fn frame_for(&mut self, kind: Airframe) {
        self.frame(match kind {
            Airframe::MojitoGT => 1.625,
            Airframe::Chupito => 1.0,
            Airframe::Air65 => 0.36,
            Airframe::Meteor75 => 0.42,
            Airframe::Avata2 => 0.60,
            Airframe::Mavic3 | Airframe::Nomade => 1.0,
            Airframe::Fluid75 => 0.42,
            Airframe::Slayer3 | Airframe::Slayer4 => 0.60,
            _ => 0.75,
        });
    }

    fn frame(&mut self, ratio: f32) {
        if self.ratio != ratio {
            let distance = RANGE * ratio;
            *self = Self { ratio, distance, shortest: distance, ..Self::default() };
        }
    }

    /// The pose behind a quad: `velocity` and the body's `rows`, the nose in rows[1].
    pub fn pose_quad(
        &mut self, origin: Vec3, rows: [Vec3; 3], velocity: Vec3, planes: &[Plane], now: u64,
    ) -> Option<(Vec3, Vec3)> {
        let level = |v: Vec3| {
            let flat = Vec3::new(v.x, v.y, 0.0);
            let n = flat.length();
            (n.is_finite() && n > 0.2).then(|| (flat * (1.0 / n), n))
        };
        // Upside down or on its side the nose says nothing about where it goes.
        let nose = level(rows[1]).filter(|_| rows[2].z > 0.3).map(|w| w.0);
        // Flying backwards keeps the view: only a way within 100 degrees of the nose counts.
        let way = level(velocity).filter(|w| w.1 >= WAY_MS).map(|w| w.0)
            .filter(|w| nose.map_or(true, |n| n.dot(*w) > -0.17));
        let target = way.or(nose);
        let dt = now.saturating_sub(self.turned_ms).min(100) as f32 * 0.001;
        self.turned_ms = now;
        self.way = match (self.way, target) {
            (Some(old), Some(new)) => {
                // Round the short way by angle, so a reversal swings instead of passing through zero.
                let angle = libm::atan2f(old.x * new.y - old.y * new.x, old.dot(new));
                let (s, c) = libm::sincosf(angle * (1.0 - libm::expf(-TURN_PER_S * dt)));
                Some(Vec3::new(old.x * c - old.y * s, old.x * s + old.y * c, 0.0))
            }
            (old, new) => old.or(new),
        };
        self.pose(origin, [rows[0], self.way?, Vec3::UP], planes, now)
    }

    pub fn pose(
        &mut self,
        origin: Vec3,
        rows: [Vec3; 3],
        planes: &[Plane],
        now: u64,
    ) -> Option<(Vec3, Vec3)> {
        let nose = rows[1];
        if !origin.is_finite() || !nose.is_finite() {
            return None;
        }
        // Stabilize the horizon in normal turns. Blend to body up in a vertical
        // climb or dive. Normalize so pitch alone cannot zoom the camera.
        let vertical = ((nose.z.abs() - 0.82) / 0.18).clamp(0.0, 1.0);
        let up = Vec3::UP * (1.0 - vertical) + rows[2] * vertical;
        let offset = up * 0.51 - nose * 1.52;
        let length = offset.length();
        if !length.is_finite() || length < 0.5 {
            return None;
        }
        let back = offset * (1.0 / length);
        let limit = clearance(origin, back, planes, RANGE * self.ratio);
        if limit < MIN_RANGE * self.ratio {
            return None;
        }

        // Pull in immediately at a wall. Bridge a missed probe and then ease
        // only the extension, so a turn or throttle change never adds lag.
        if limit < self.distance {
            self.distance = limit;
            self.release_ms = now + 60;
        } else {
            let dt = now
                .saturating_sub(self.last_ms.max(self.release_ms))
                .min(80);
            self.distance = (self.distance + dt as f32 * 0.003).min(limit);
        }
        self.last_ms = now;
        self.shortest = self.shortest.min(self.distance);
        let look = nose * 0.85 - back * RANGE;
        Some((origin + back * self.distance, look * (1.0 / look.length())))
    }

    pub fn take_min_range(&mut self) -> f32 {
        core::mem::replace(&mut self.shortest, RANGE * self.ratio)
    }
}
