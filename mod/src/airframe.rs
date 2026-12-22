//! Live frame identification for model selection and guard probes.
//! A missing drawable must not affect the flight geometry or camera.
use crate::bridge::Props;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Airframe {
    #[default]
    Stock,
    Five,
    Air65,
    Meteor75,
    Avata2,
    Era,
    EraNano,
    Mavic3,
    // GTA VI's own drones, refitted to these quads (loader/src/game_drones.rs).
    Fluid75,
    Slayer3,
    Slayer4,
    Nomade,
    Chupito,
    MojitoGT,
}

impl Airframe {
    pub fn era(self) -> bool {
        matches!(self, Self::Era | Self::EraNano)
    }

    pub fn open_five(self) -> bool {
        self == Self::Five || self.era()
    }

    /// The quads that fly one of the game's own drones: propeller radius and half motor spans of
    /// the preset, metres. The model keeps the game's proportions, so hub_xy differs a little.
    const FROM_GAME: [(Self, f32, f32, f32); 4] = [
        (Self::Fluid75, 0.0199, 0.0265, 0.0265),
        (Self::Slayer3, 0.0381, 0.0486, 0.0567),
        (Self::Slayer4, 0.0508, 0.0670, 0.0555),
        (Self::Nomade, 0.0889, 0.1114, 0.1114),
    ];

    pub fn from_game(self) -> bool {
        Self::FROM_GAME.iter().any(|q| q.0 == self)
    }

    pub fn wing(self) -> bool {
        matches!(self, Self::Chupito | Self::MojitoGT)
    }

    /// Check live geometry first. An old preset on disk can briefly lag a change
    /// in the flight menu, and another ducted aircraft can use the same prop.
    pub fn candidate(p: &Props) -> Self {
        // Both wings have one pusher. Bit 30 disambiguates their live and
        // recorded samples, including older recordings where it was clear.
        if p.wing() {
            return if p.mojito() { Self::MojitoGT } else { Self::Chupito };
        }
        if p.five_inch() {
            // Live and replay frames carry the actual preset. Both ERA
            // variants otherwise have identical 5.1-inch propellers.
            if p.broken & (1 << 27) != 0 {
                return if p.broken & (1 << 26) != 0 { Self::EraNano } else { Self::Era };
            }
            return Self::Five;
        }
        // Nothing else has open two-blade props this big. Its front motors sit wider than the rear.
        if !p.ducted && p.blades == 2 && (p.radius - 0.11938).abs() <= 0.0005 {
            let fits = (0..4).all(|i| {
                let [x, y, _] = p.motor_offset(i);
                let (hx, hy, _) = Self::Mavic3.hub_at((x > 0.0) as usize + 2 * (y < 0.0) as usize);
                (x - hx).abs() <= 0.0005 && (y - hy).abs() <= 0.0005
            });
            return if fits { Self::Mavic3 } else { Self::Stock };
        }
        if !p.ducted && p.blades == 3 {
            let fits = |hx: f32, hy: f32| {
                (0..4).all(|i| {
                    let [x, y, _] = p.motor_offset(i);
                    (x.abs() - hx).abs() <= 0.001 && (y.abs() - hy).abs() <= 0.001
                })
            };
            return Self::FROM_GAME
                .into_iter()
                .find(|&(_, radius, hx, hy)| (p.radius - radius).abs() <= 0.0005 && fits(hx, hy))
                .map_or(Self::Stock, |q| q.0);
        }
        if !p.ducted || p.blades != 3 {
            return Self::Stock;
        }
        let kind = if (p.radius - 0.015494).abs() <= 0.0002 {
            Self::Air65
        } else if (p.radius - 0.022479).abs() <= 0.0002 {
            Self::Meteor75
        } else if (p.radius - 0.0381).abs() <= 0.0005 {
            Self::Avata2
        } else {
            return Self::Stock;
        };
        let (hx, hy, _) = kind.hub_xy();
        let tol = if kind == Self::Avata2 { 0.0005 } else { 0.0002 };
        let mut seen = 0u8;
        for i in 0..4 {
            let [x, y, z] = p.motor_offset(i);
            if !x.is_finite() || !y.is_finite() || !z.is_finite()
                || (x.abs() - hx).abs() > tol || (y.abs() - hy).abs() > tol
            {
                return Self::Stock;
            }
            seen |= 1 << ((x > 0.0) as u8 + 2 * (y < 0.0) as u8);
        }
        if seen == 15 { kind } else { Self::Stock }
    }

    /// Both pilot tracking and glass inspection use the same native frames.
    /// A whoop or a DJI drone must match the confirmed preset and the live motor geometry.
    pub fn supports_los(self, p: &Props) -> bool {
        p.five_inch()
            || (self.wing() && Self::candidate(p) == self)
            || (matches!(self, Self::Air65 | Self::Meteor75 | Self::Avata2 | Self::Mavic3)
                && Self::candidate(p) == self)
    }

    pub fn preset_key(self) -> Option<&'static str> {
        match self {
            Self::Air65 => Some("betafpv-air65-ii"),
            Self::Meteor75 => Some("betafpv-meteor75-pro"),
            Self::Avata2 => Some("dji-avata2"),
            Self::Mavic3 => Some("dji-mavic3"),
            _ => None,
        }
    }

    /// Its own camera never sees the props.
    pub fn hides_props(self) -> bool {
        matches!(self, Self::Avata2 | Self::Mavic3)
    }

    /// Rotor `k` (front left, front right, rear left, rear right) from the mesh origin, metres.
    pub fn hub_at(self, k: usize) -> (f32, f32, f32) {
        // tools/quad/bake_mavic3.py prints these.
        let (x, y, z) = match self {
            Self::Mavic3 if k < 2 => (0.16157, 0.12101, 0.0563),
            Self::Mavic3 => (0.12827, 0.12131, 0.0495),
            _ => self.hub_xy(),
        };
        (if k % 2 == 0 { -x } else { x }, if k < 2 { y } else { -y }, z)
    }

    /// Half lateral/longitudinal motor span and shaft height from the mesh origin, metres.
    pub fn hub_xy(self) -> (f32, f32, f32) {
        match self {
            Self::Five => (0.079549514, 0.079549514, 0.0303),
            Self::Era | Self::EraNano => (0.090, 0.0675, 0.030),
            Self::Air65 => (0.023, 0.023, 0.026),
            Self::Meteor75 => (0.0286, 0.0286, 0.032),
            Self::Avata2 => (0.05875, 0.045, 0.0265),
            // Printed by the loader's ignored test, game_drones_from_the_real_files.
            Self::Fluid75 => (0.0263, 0.0267, 0.0075),
            Self::Slayer3 => (0.0522, 0.0530, 0.0146),
            Self::Slayer4 => (0.0608, 0.0618, 0.0170),
            Self::Nomade => (0.1130, 0.1098, 0.0271),
            Self::Stock | Self::Mavic3 | Self::Chupito | Self::MojitoGT => (0.0, 0.0, 0.0),
        }
    }

    /// Frame the guards from each preset's canopy centre. The stock camera's
    /// 20 mm minimum forward offset can crop the Air65 rims at 30 degrees.
    /// Only the movie's copy moves. The simulator, game camera, probes and
    /// glass clearance must keep using the unmodified flight sample.
    /// Returns outer and inner radii, crown height and skirt depth, in metres.
    pub fn fpv_guards(self, p: &mut Props) -> Option<[f32; 4]> {
        // collision.canopy.offset (Z forward, Y up) and tools/whoops/whoops.py::pod.
        let (forward, up, section) = match self {
            Self::Air65 => (0.014, 0.016, [0.017, 0.01610, 0.0032, 0.0055]),
            Self::Meteor75 => (0.017, 0.020, [0.0245, 0.02332, 0.0041, 0.0073]),
            _ => return None,
        };
        if Self::candidate(p) != self { return None; }
        // Use the live tilt and keep libfpv's relative hub positions and RPM.
        for k in 0..3 {
            let centre = -forward * p.axes[k + 3] - up * p.axes[k + 6];
            let shift = centre - p.center[k];
            p.center[k] = centre;
            for i in 0..4 { p.hubs[4 * i + k] += shift; }
        }
        Some(section)
    }

    /// Initial display height until the existing resting-height calibration completes.
    pub fn drop_m(self) -> f32 {
        match self {
            Self::Stock => 0.085,
            Self::Five | Self::Era | Self::EraNano => 0.047,
            Self::Air65 => 0.038,
            Self::Meteor75 => 0.043,
            Self::Avata2 => 0.0285,
            Self::Mavic3 => 0.053,
            Self::Fluid75 => 0.0377,
            Self::Slayer3 => 0.0477,
            Self::Slayer4 => 0.0527,
            Self::Nomade => 0.0779,
            // The wing mesh is authored about the centre of gravity.
            Self::Chupito | Self::MojitoGT => 0.0,
        }
    }
}
