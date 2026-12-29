//! A drone standing on the ground is probed from one fixed point. Probed from its own centre, each
//! tiny move made the rays hit rough ground a little elsewhere, the new discs moved the drone, and
//! that moved the next rays: it never came to rest. No game types here, so the tests run anywhere.

extern crate alloc;
use alloc::vec::Vec;

/// The drone stands while it stays this close to where it came to rest, m...
const NEAR: f32 = 0.03;
/// ...this close to the surface under its centre, m...
const FLOOR: f32 = 0.15;
/// ...and slower than this, m/s.
const SLOW: f32 = 0.4;
/// It has to stay for this long first, so slow flight next to the ground is probed as usual.
const AFTER_US: u64 = 250_000;

#[derive(Clone, Copy, Debug)]
pub struct Rest {
    at: [f32; 3],
    since: u64,
}

impl Rest {
    pub const fn new() -> Self {
        Rest { at: [0.0; 3], since: 0 }
    }

    /// Where to probe from instead of `at`, while the drone stands. `floor`: how far the last round
    /// found the surface under the centre.
    pub fn point(&mut self, at: [f32; 3], speed: f32, floor: f32, now_us: u64) -> Option<[f32; 3]> {
        let d = [at[0] - self.at[0], at[1] - self.at[1], at[2] - self.at[2]];
        let near = d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < NEAR * NEAR;
        if self.since == 0 || !near || !(speed < SLOW) || !(floor < FLOOR) || now_us < self.since {
            *self = Rest { at, since: now_us.max(1) };
            return None;
        }
        (now_us - self.since >= AFTER_US).then_some(self.at)
    }
}

/// The gap under the drone may differ by this much and still be the same ground, m.
const SAME_GAP: f32 = 0.02;

/// The surfaces a standing drone keeps. Probed anew for every picture, they came out a little
/// different now and then, even from one point, and each difference made the drone hop.
pub struct Held<P> {
    at: [f32; 3],
    gap: f32,
    planes: Vec<P>,
}

impl<P: Clone> Held<P> {
    pub const fn new() -> Self {
        Held { at: [0.0; 3], gap: f32::NAN, planes: Vec::new() }
    }

    /// The surfaces to use for a round of probes that found `new` and `gap` below. `stand`: from
    /// `Rest::point`. `moves`: some surface found now or kept belongs to a thing that moves.
    pub fn keep(&mut self, stand: Option<[f32; 3]>, gap: f32, new: Vec<P>, moves: impl Fn(&P) -> bool) -> Vec<P> {
        let Some(at) = stand else {
            self.planes.clear();
            return new;
        };
        let same = !self.planes.is_empty() && self.at == at && (gap - self.gap).abs() < SAME_GAP
            && !new.iter().chain(&self.planes).any(moves);
        if !same {
            *self = Held { at, gap, planes: new };
        }
        self.planes.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn keeps_the_ground_while_it_stands() {
        let at = Some([1.0, 2.0, 3.0]);
        let still = |p: &i32| *p < 0; // negative: moves
        let mut h = Held::new();
        assert_eq!(h.keep(None, 0.05, vec![1], still), [1]);
        assert_eq!(h.keep(at, 0.05, vec![2, 3], still), [2, 3]);
        assert_eq!(h.keep(at, 0.06, vec![4], still), [2, 3]);
        assert_eq!(h.keep(at, 0.06, vec![], still), [2, 3]);
        // Something moving comes near, and leaves again.
        assert_eq!(h.keep(at, 0.05, vec![5, -1], still), [5, -1]);
        assert_eq!(h.keep(at, 0.05, vec![6], still), [6]);
        // The ground under it goes away, or the drone moved on.
        assert_eq!(h.keep(at, 0.5, vec![7], still), [7]);
        assert_eq!(h.keep(at, f32::NAN, vec![8], still), [8]);
        assert_eq!(h.keep(Some([1.0, 2.0, 3.1]), 0.05, vec![9], still), [9]);
        assert_eq!(h.keep(None, 0.05, vec![10], still), [10]);
        assert_eq!(h.keep(Some([1.0, 2.0, 3.1]), 0.05, vec![11], still), [11]);
    }

    #[test]
    fn stands_still_after_a_moment() {
        let mut r = Rest::new();
        assert_eq!(r.point([1.0, 2.0, 3.0], 0.1, 0.04, 1_000), None);
        assert_eq!(r.point([1.0, 2.01, 3.0], 0.1, 0.04, 100_000), None);
        for i in 0..50 {
            let shake = 0.005 * (i % 3) as f32;
            assert_eq!(r.point([1.0 + shake, 2.0, 3.0], 0.1, 0.04, 300_000 + i * 33_000), Some([1.0, 2.0, 3.0]));
        }
    }

    #[test]
    fn flying_is_probed_from_the_drone() {
        for (speed, floor) in [(0.5, 0.04), (0.0, 0.2), (0.0, f32::INFINITY), (f32::NAN, 0.04), (0.1, f32::NAN)] {
            let mut r = Rest::new();
            for i in 1..40 {
                assert_eq!(r.point([0.0; 3], speed, floor, i * 33_000), None);
            }
        }
        // Creeping over the ground at 0.3 m/s.
        let mut r = Rest::new();
        for i in 1..40 {
            assert_eq!(r.point([i as f32 * 0.01, 0.0, 0.0], 0.3, 0.04, i * 33_000), None);
        }
    }

    #[test]
    fn lets_go_at_once() {
        let mut r = Rest::new();
        r.point([0.0; 3], 0.0, 0.04, 1);
        assert!(r.point([0.0; 3], 0.0, 0.04, 400_000).is_some());
        assert_eq!(r.point([0.0, 0.0, 0.01], 0.6, 0.04, 433_000), None);
        assert_eq!(r.point([0.0, 0.0, 0.05], 0.0, 0.04, 466_000), None);
        assert_eq!(r.point([f32::NAN, 0.0, 0.0], 0.0, 0.04, 900_000), None);
    }
}
