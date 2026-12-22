//! Three of GTA VI's own drones, read from the player's game files when the cache is made, so none
//! of Rockstar's geometry is in this repository. The game keeps them as vehicles, which the mod
//! cannot place as props: each is scaled, never reshaped, to the motor spacing of a quad that has no
//! model of ours, and split into the same frame, two rotors and complete drone as the embedded meshes.
//!
//! Offsets below are specific to the SHA-256 checked 1.0.2.1 resources.
use std::collections::HashMap;

/// Part of the cache's digest: change it when anything here changes what is written.
pub const VERSION: &str = "game-drones-3";
/// Archive in levels.rpf with the vehicle models.
pub const GROUP: u64 = 0xeb92_2417_0237_f312;

/// What a geometry's colours come from. The game mixes most of them from tables that only its
/// vehicle shader reads, by the number each vertex carries.
#[derive(Clone, Copy)]
enum Paint {
    Table,
    Glass,
    Lamp,
    Body,
    Dark,
    Prop,
}
use Paint::*;

pub struct Source {
    pub key: u64,
    pub hash: &'static str,
    /// Bytes of the resource before its vertex data.
    virt: usize,
    /// Every geometry but the blurred propeller discs.
    geometries: &'static [(usize, Paint)],
    /// Part numbers: the front left propeller, all four, and the lens and lamps that are off.
    rotor: u8,
    rotors: [u8; 4],
    unlit: &'static [u8],
    glass: [i16; 2],
    lamp: [i16; 2],
    /// Front right motor, metres.
    hub: [f64; 2],
}

static SOURCES: [Source; 3] = [
    // The 7 cm whoop, dzy80_hi (its key is the hash of that name).
    Source {
        key: 0,
        hash: "7ba229e1d36a33a2408e2a07c0b14b1a28a279a72df2a478659a11634ca14b28",
        virt: 57584,
        geometries: &[(0xc0e0, Table), (0xc180, Glass), (0xc2c0, Dark), (0xc360, Lamp), (0xc400, Body), (0xc4a0, Prop)],
        rotor: 13,
        rotors: [13, 16, 19, 22],
        unlit: &[2],
        glass: BLACK,
        lamp: LAMP,
        hub: [0.0188, 0.0191],
    },
    // The 22 cm ducted quad.
    Source {
        key: 0x7c71_6e34_6c73_3896,
        hash: "6a3f6586f9ede5381582819f0c2f5d30effa3b23c232bf0e67ab8e1bd52f8a35",
        virt: 53376,
        geometries: &[(0xb710, Table), (0xb7b0, Glass), (0xb8f0, Lamp)],
        rotor: 10,
        rotors: [5, 10, 15, 20],
        unlit: &[22, 24],
        glass: BLACK,
        lamp: LAMP,
        hub: [0.0583, 0.0592],
    },
    // The 89 cm race drone, dzy200_hi.
    Source {
        key: 0xf2ec_7b3b_7ed9_d495,
        hash: "140bb75809a83315a1594ff5ded16bd925949f65aeb117a2dac12485f9c8fdb5",
        virt: 51920,
        geometries: &[(0xaee0, Table), (0xaf80, Glass), (0xb0c0, Lamp)],
        rotor: 13,
        rotors: [6, 13, 20, 27],
        unlit: &[29, 31],
        glass: GREEN,
        lamp: GREEN,
        hub: [0.3000, 0.2915],
    },
];

/// One quad: the drone it uses and its own front right motor, metres.
pub struct Quad {
    source: usize,
    hub: [f64; 2],
}

/// In the order of spin_files.rs: Fluid75 II, vtx-slayer-one 3" and 4", Nomade.
pub const QUADS: [Quad; 4] = [
    Quad { source: 0, hub: [0.0265, 0.0265] },
    Quad { source: 1, hub: [0.0486, 0.0567] },
    Quad { source: 1, hub: [0.0670, 0.0555] },
    Quad { source: 2, hub: [0.1114, 0.1114] },
];

impl Quad {
    pub fn source(&self) -> &'static Source {
        &SOURCES[self.source]
    }
}

impl Source {
    pub fn key(&self) -> u64 {
        if self.key == 0 { vicerpf_core::hash::name64("dzy80_hi") } else { self.key }
    }
}

// Points on the skateboard atlas the private drawables use (texel centres, 1/8192).
// Matched to the race drone in the game: near-black all over (its paint table agrees), silver
// motors and green lights on the arms.
const BLACK: [i16; 2] = [1340, 6428]; // 38, 37, 38
const DARK: [i16; 2] = [1500, 396]; // 49, 48, 49
const SILVER: [i16; 2] = [4884, 1516]; // 165, 174, 173
const GREEN: [i16; 2] = [6188, 4236]; // 90, 158, 148
const LAMP: [i16; 2] = [2684, 1308]; // 220, 220, 220

fn colour(source: &Source, paint: Paint, vertex: &Vertex) -> [i16; 2] {
    match paint {
        Table => match vertex.number {
            194 => SILVER,
            19..=23 | 61 | 62 | 142..=144 => DARK,
            _ => BLACK,
        },
        Lamp if source.unlit.contains(&vertex.part) => BLACK,
        Lamp => source.lamp,
        Glass => source.glass,
        Dark => DARK,
        Body | Prop => BLACK,
    }
}

#[derive(Clone, Default)]
struct Mesh {
    pos: Vec<[f64; 3]>,
    normal: Vec<u32>,
    uv: Vec<[i16; 2]>,
    faces: Vec<[usize; 3]>,
}

impl Mesh {
    fn add(&mut self, other: &Mesh, at: [f64; 3]) {
        let base = self.pos.len();
        self.pos.extend(other.pos.iter().map(|p| [p[0] + at[0], p[1] + at[1], p[2] + at[2]]));
        self.normal.extend(&other.normal);
        self.uv.extend(&other.uv);
        self.faces.extend(other.faces.iter().map(|f| f.map(|v| v + base)));
    }

    /// The same propeller for the other direction.
    fn mirrored(&self) -> Mesh {
        let mut m = self.clone();
        for p in &mut m.pos {
            p[0] = -p[0];
        }
        for n in &mut m.normal {
            // Octahedral: x is the low ten bits, and mirroring only negates it.
            *n = (*n & !1023) | (1023 - (*n & 1023));
        }
        for f in &mut m.faces {
            f.swap(1, 2);
        }
        m
    }
}

fn u16_at(b: &[u8], o: usize) -> usize {
    u16::from_le_bytes(b[o..o + 2].try_into().unwrap()) as usize
}
fn u32_at(b: &[u8], o: usize) -> usize {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize
}
fn u64_at(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}
fn f32_at(b: &[u8], o: usize) -> f64 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as f64
}

struct Vertex {
    pos: [f64; 3],
    normal: u32,
    part: u8,
    number: u8,
}

/// One geometry's vertices and triangles.
fn geometry(b: &[u8], virt: usize, geo: usize) -> (Vec<Vertex>, Vec<[usize; 3]>) {
    let v = |o: usize| (u64_at(b, o) - 0x5000_0000) as usize;
    let p = |o: usize| virt + (u64_at(b, o) - 0x6000_0000) as usize;
    let vb = v(geo + 8);
    let vd = p(vb + 0x18);
    let decl = v(vb + 0x40);
    let lets = v(v(geo + 0x40));
    let md = p(lets + 0x18);

    let (count, triangles, refs) = (u16_at(b, md), u32_at(b, md + 4), u32_at(b, md + 8));
    let tri_at = md + 12 + 16 * count;
    let ref_at = tri_at + 4 * triangles;
    // Corner lists are 16 or 32 bits wide: only the narrow ones fit where 32 would not.
    let narrow = ref_at + 4 * refs > md + u32_at(b, lets + 8) * u16_at(b, lets + 12);
    // Each meshlet starts where the last one ended; the 16 bit starts wrap.
    let next = |mut low: usize, last: usize| {
        while low < last {
            low += 65536;
        }
        low
    };
    let mut starts = Vec::with_capacity(count + 1);
    let (mut r, mut t) = (0, 0);
    for k in 0..count {
        r = next(u16_at(b, md + 16 + 16 * k), r);
        t = next(u16_at(b, md + 18 + 16 * k), t);
        starts.push((r, t));
    }
    starts.push((refs, triangles));
    let mut faces = Vec::with_capacity(triangles);
    for w in starts.windows(2) {
        for t in w[0].1..w[1].1 {
            let word = u32_at(b, tri_at + 4 * t);
            faces.push([0, 7, 14].map(|s| {
                let i = w[0].0 + ((word >> s) & 127);
                if narrow { u16_at(b, ref_at + 2 * i) } else { u32_at(b, ref_at + 4 * i) }
            }));
        }
    }
    let n = faces.iter().flatten().max().map_or(0, |m| m + 1);
    let stream = |k: usize| vd + u32_at(b, decl + 4 * k);
    let has = |k: usize, size: u8| b[decl + 0xd0 + k] == size;
    let lanes: [usize; 3] = [[2, 1, 0], [1, 2, 0], [0, 1, 2]][u32_at(b, vd + 0x6c)];
    let vertices = (0..n)
        .map(|i| {
            let raw = lanes_of(u64_at(b, stream(0) + 8 * i));
            let at: [f64; 3] =
                std::array::from_fn(|k| raw[k] as f64 * f32_at(b, vd + 0x70 + 4 * k) + f32_at(b, vd + 0x60 + 4 * k));
            Vertex {
                pos: lanes.map(|k| at[k]),
                normal: (u32_at(b, stream(4) + 4 * i) as u32 & 0xf_ffff) | 1 << 31,
                part: if has(20, 1) { b[stream(20) + i] } else { 0 },
                number: if has(24, 4) { b[stream(24) + 4 * i + 3] } else { 0 },
            }
        })
        .collect();
    (vertices, faces)
}

/// A packed position's 24, 24 and 16 bit numbers.
fn lanes_of(q: u64) -> [u64; 3] {
    [(q >> 8) & 0xff_ffff, ((q >> 32) & 0xffff) << 8 | (q & 0xff), q >> 48]
}

/// The frame, the two rotors and the complete drone, and the front right propeller's hub, metres.
fn refit(b: &[u8], quad: &Quad) -> ([Mesh; 4], [f64; 3]) {
    let s = quad.source();
    // One size for the whole drone, so that it keeps the game's proportions.
    let scale = (quad.hub[0] / s.hub[0] + quad.hub[1] / s.hub[1]) / 2.0;
    let (mut frame, mut rotor) = (Mesh::default(), Mesh::default());
    for &(geo, paint) in s.geometries {
        let (vertices, faces) = geometry(b, s.virt, geo);
        // One colour a triangle, so that no triangle runs across the atlas.
        let mut seen: HashMap<(usize, [i16; 2]), usize> = HashMap::new();
        for f in faces {
            let first = &vertices[f[0]];
            let spins = s.rotors.contains(&first.part);
            if spins && first.part != s.rotor {
                continue;
            }
            let uv = colour(s, paint, first);
            let out = if spins { &mut rotor } else { &mut frame };
            let face = f.map(|i| {
                *seen.entry((i, uv)).or_insert_with(|| {
                    let v = &vertices[i];
                    out.pos.push(v.pos.map(|x| x * scale));
                    out.normal.push(v.normal);
                    out.uv.push(uv);
                    out.pos.len() - 1
                })
            });
            out.faces.push(face);
        }
    }
    // It stands on z = 0.
    let ground = bounds(&frame.pos).0[2];
    for p in &mut frame.pos {
        p[2] -= ground;
    }
    let (low, high) = bounds(&rotor.pos);
    let height = (low[2] + high[2]) / 2.0;
    for p in &mut rotor.pos {
        p[0] += scale * s.hub[0]; // the front left one
        p[1] -= scale * s.hub[1];
        p[2] -= height;
    }
    let other = rotor.mirrored();
    let mut whole = frame.clone();
    let hub = [scale * s.hub[0], scale * s.hub[1], height - ground];
    for (blades, x, y) in [(&rotor, -1.0, 1.0), (&other, 1.0, 1.0), (&other, -1.0, -1.0), (&rotor, 1.0, -1.0)] {
        whole.add(blades, [x * hub[0], y * hub[1], hub[2]]);
    }
    ([frame, rotor, other, whole], hub)
}

fn bounds(points: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let mut low = [f64::MAX; 3];
    let mut high = [f64::MIN; 3];
    for p in points {
        for k in 0..3 {
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    }
    (low, high)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// The smallest half precision number that is not below `x`.
fn half_up(x: f64) -> u16 {
    let e = x.log2().floor().max(-14.0);
    let m = ((x / e.exp2() - 1.0).max(0.0) * 1024.0).ceil() as u16;
    (((e as i32 + 15) as u16) << 10) + m
}

/// The embedded meshes' own format: `encode` in tools/whoops/bake.py.
fn encode(m: &Mesh) -> Vec<u8> {
    const AXES: [usize; 3] = [2, 0, 1];
    let top = [0xff_ffff_u64, 0xff_ffff, 0xffff];
    let (low, high) = bounds(&m.pos);
    let off = AXES.map(|a| low[a] as f32);
    let scale: [f32; 3] =
        std::array::from_fn(|k| (((high[AXES[k]] - low[AXES[k]]) / top[k] as f64 * (1.0 + 1e-6)) as f32).max(1e-9));
    let mut words = Vec::with_capacity(m.pos.len());
    let mut points = Vec::with_capacity(m.pos.len());
    for p in &m.pos {
        let q: [u64; 3] = std::array::from_fn(|k| {
            (((p[AXES[k]] - off[k] as f64) / scale[k] as f64).round().max(0.0) as u64).min(top[k])
        });
        words.push(q[0] << 8 | (q[1] >> 8) << 32 | (q[1] & 0xff) | q[2] << 48);
        let mut at = [0.0; 3];
        for k in 0..3 {
            at[AXES[k]] = q[k] as f64 * scale[k] as f64 + off[k] as f64;
        }
        points.push(at);
    }
    let (low, high) = bounds(&points);
    let mut head: Vec<f32> = off.into_iter().chain(scale).collect();
    head.extend((0..3).map(|k| ((low[k] + high[k]) / 2.0) as f32));
    head.push((distance(low, high) / 2.0) as f32);
    for corner in [low, high] {
        head.extend(corner.map(|x| x as f32));
        head.push(0.0);
    }
    let mut out = (m.pos.len() as u32).to_le_bytes().to_vec();
    out.extend(head.iter().flat_map(|x| x.to_le_bytes()));
    // The type's own id: any eight bytes that are the same every time and differ between meshes.
    let id = m.pos.iter().flatten().fold(0xcbf2_9ce4_8422_2325_u64, |h, x| {
        (h ^ (*x as f32).to_bits() as u64).wrapping_mul(0x100_0000_01b3)
    });
    out.extend(id.to_le_bytes());
    out.extend(words.iter().flat_map(|w| w.to_le_bytes()));
    out.extend(m.normal.iter().flat_map(|n| n.to_le_bytes()));
    out.resize(out.len() + 4 * m.pos.len(), 0xff);
    out.extend(m.uv.iter().flatten().flat_map(|c| c.to_le_bytes()));

    // Meshlets of at most 128 corners and 128 triangles, in triangle order.
    let mut lets: Vec<(Vec<usize>, Vec<[usize; 3]>)> = Vec::new();
    for f in &m.faces {
        let full = lets.last().is_none_or(|(refs, tris)| {
            tris.len() == 128 || refs.len() + f.iter().filter(|v| !refs.contains(v)).count() > 128
        });
        if full {
            lets.push(Default::default());
        }
        let (refs, tris) = lets.last_mut().unwrap();
        tris.push(f.map(|v| {
            refs.iter().position(|r| *r == v).unwrap_or_else(|| {
                refs.push(v);
                refs.len() - 1
            })
        }));
    }
    let (mut descriptors, mut triangles, mut refs) = (Vec::<u8>::new(), Vec::<u8>::new(), Vec::<u8>::new());
    for (i, (r, t)) in lets.iter().enumerate() {
        let (r0, t0) = (refs.len() / 2, triangles.len() / 4);
        let corners: Vec<_> = r.iter().map(|v| points[*v]).collect();
        let (low, high) = bounds(&corners);
        // The culling sphere: its middle is on a 1/16 m grid, and it fits under either reading of that.
        let cell: [i64; 3] = std::array::from_fn(|k| ((low[k] + high[k]) * 8.0).floor() as i64);
        let radius = corners
            .iter()
            .flat_map(|p| [0.5, 1.0].map(|c| distance(*p, cell.map(|x| (x as f64 + c) / 16.0))))
            .fold(0.0, f64::max);
        let flags = (r.len() - 1) | (t.len() - 1) << 7 | (r0 >> 16) << 14 | (t0 >> 16) << 15;
        for x in [flags as u16, half_up(radius * (1.0 + 1e-6) + 1e-7), r0 as u16, t0 as u16] {
            descriptors.extend(x.to_le_bytes());
        }
        let cell = cell.map(|c| (c + 0x800) as u64);
        descriptors.extend((cell[0] | cell[1] << 12 | cell[2] << 32).to_le_bytes());
        for [a, b, c] in t {
            triangles.extend(((a | b << 7 | c << 14 | i << 21) as u32).to_le_bytes());
        }
        refs.extend(r.iter().flat_map(|v| (*v as u16).to_le_bytes()));
    }
    let start = out.len();
    for x in [lets.len() as u32 | 0x8000_0000, m.faces.len() as u32, refs.len() as u32 / 2] {
        out.extend(x.to_le_bytes());
    }
    out.extend(descriptors);
    out.extend(triangles);
    out.extend(refs);
    out.resize(start + (out.len() - start).next_multiple_of(16), 0);
    out
}

/// Frame, rotor a, rotor b and the complete drone for one quad.
pub fn build(resource: &[u8], quad: &Quad) -> [Vec<u8>; 4] {
    refit(resource, quad).0.map(|m| encode(&m))
}

#[cfg(test)]
pub fn hub(resource: &[u8], quad: &Quad) -> [f64; 3] {
    refit(resource, quad).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_precision_rounds_up() {
        assert_eq!(half_up(1.0), 0x3c00);
        assert_eq!(half_up(0.5), 0x3800);
        assert_eq!(half_up(1.0001), 0x3c01);
        assert_eq!(half_up(0.99999), 0x3c00);
    }

    /// Our baker's own output, read and written again, must come out the same.
    #[test]
    fn encodes_like_the_baker() {
        let baked: &[u8] = include_bytes!("../quad/lfpv75_rotor_a.mesh");
        let n = u32_at(baked, 0);
        let f = |k: usize| f32_at(baked, 4 + 4 * k);
        let mut m = Mesh::default();
        for i in 0..n {
            let raw = lanes_of(u64_at(baked, 84 + 8 * i));
            let at: [f64; 3] = std::array::from_fn(|k| raw[k] as f64 * f(3 + k) + f(k));
            m.pos.push([at[1], at[2], at[0]]);
            m.normal.push(u32_at(baked, 84 + 8 * n + 4 * i) as u32);
            let uv = 84 + 16 * n + 4 * i;
            m.uv.push([u16_at(baked, uv) as i16, u16_at(baked, uv + 2) as i16]);
        }
        let md = 84 + 20 * n;
        let (count, triangles) = (u16_at(baked, md), u32_at(baked, md + 4));
        let tri_at = md + 12 + 16 * count;
        let refs = tri_at + 4 * triangles;
        for t in 0..triangles {
            let w = u32_at(baked, tri_at + 4 * t);
            let first = u16_at(baked, md + 12 + 16 * (w >> 21) + 4);
            m.faces.push([0, 7, 14].map(|s| u16_at(baked, refs + 2 * (first + ((w >> s) & 127)))));
        }
        let again = encode(&m);
        assert_eq!(again.len(), baked.len());
        assert_eq!(again[84 + 8 * n..md], baked[84 + 8 * n..md], "normals, colours and atlas points");
        assert_eq!(again[tri_at..], baked[tri_at..], "triangles and corners");
        for k in 0..count {
            let o = md + 12 + 16 * k;
            assert_eq!(again[o + 8..o + 16], baked[o + 8..o + 16], "sphere {k}");
            assert!(u16_at(&again, o + 2).abs_diff(u16_at(baked, o + 2)) <= 1, "radius {k}");
        }
    }
}
