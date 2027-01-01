//! Builds the world out of simple shapes. Texture positions come from world positions, so one
//! painted pixel is the same size on every surface, and everything lands in one buffer that the
//! graphics card can draw in one go.
use crate::math::*;
use crate::pixels::hex;
use crate::tiles::TILE_UNITS;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Vertex {
    pub at: [f32; 3],
    pub normal: [i8; 4],
    pub uv: [f32; 2],
    pub color: [u8; 4],
    /// What to paint it with, which moving part it belongs to, its own light, how much it sways.
    pub extra: [u8; 4],
}
pub const STRIDE: usize = 32;

pub fn bytes(v: &[Vertex]) -> &[u8] {
    // Safe: Vertex is plain numbers with no padding.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * STRIDE) }
}

/// A texture layer or a flat colour. `glow` is brightness in sixty-fourths; anything above 0 ignores lighting.
/// All of it is packed in one number, because every call in the game that builds something hands one over.
#[derive(Clone, Copy, PartialEq)]
pub struct Surf(u64);
const fn surf(layer: u8, rgb: u32, glow: u8) -> Surf { Surf(layer as u64 | (glow as u64) << 8 | ((rgb ^ 0xffffff) as u64) << 16) }
const fn tile(layer: u8) -> Surf { surf(layer, 0xffffff, 0) }
pub const COBBLE: Surf = tile(0);
pub const ASHLAR: Surf = tile(1);
pub const PALE: Surf = tile(2);
pub const BRICK: Surf = tile(3);
pub const PLASTER: Surf = tile(4);
pub const PLANK: Surf = tile(5);
pub const DARKWOOD: Surf = tile(6);
pub const ROOF_RED: Surf = tile(7);
pub const ROOF_BLUE: Surf = tile(8);
pub const COPPER: Surf = tile(9);
pub const CANVAS: Surf = tile(10);
pub const GRASS: Surf = tile(11);
pub const BARK: Surf = tile(12);
pub const SLATE: Surf = tile(13);
pub const WATER: Surf = surf(SWIRL, 0xffffff, 64);
pub const GLOW_WARM: Surf = glow(0xffb347, 134);
pub const GLOW_TEAL: Surf = glow(0x4fe3cf, 109);
pub const GLOW_WINDOW: Surf = glow(0xffc466, 86);
/// The same surface, seen through coloured glass.
pub const fn tint(s: Surf, rgb: u32) -> Surf { surf(s.0 as u8, rgb, (s.0 >> 8) as u8) }
pub const fn paint(rgb: u32) -> Surf { glow(rgb, 0) }
pub const fn glow(rgb: u32, power: u8) -> Surf { surf(PLAIN, rgb, power) }

/// Shapes as whole hundredths of a unit, because a townful of plain numbers is a far smaller download than a townful of calls.
pub const fn cm(v: f32) -> i16 { (v * 100.0 + if v < 0.0 { -0.5 } else { 0.5 }) as i16 }
macro_rules! shapes { ($($s:ident $($v:literal)+;)*) => { const { &[$((crate::mesh::$s, [$(crate::mesh::cm($v)),+])),*] } } }
pub(crate) use shapes;

/// Layer numbers with a meaning of their own; the shaders know them too.
pub const PLAIN: u8 = 255;
pub const SPRITE: u8 = 254;
pub const SWIRL: u8 = 253;

#[derive(Clone)]
pub struct Mesh {
    pub v: Vec<Vertex>,
    /// Which moving part new shapes belong to; 0 never moves.
    pub part: u8,
    pub frame: Pose3,
}
impl Default for Mesh {
    fn default() -> Self { Self { v: vec![], part: 0, frame: Pose3::ID } }
}
fn snorm(v: V3) -> [i8; 4] { [(v.x * 127.0) as i8, (v.y * 127.0) as i8, (v.z * 127.0) as i8, 0] }

impl Mesh {
    pub fn tri(&mut self, s: Surf, p: [V3; 3]) {
        let p = p.map(|q| self.frame.point(q));
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.len() < 1e-7 { return; }
        let n = n.unit();
        let up = (1.0 - n.y * n.y).max(0.25).sqrt();
        let c = hex((s.0 >> 16) as u32 ^ 0xffffff);
        for q in p {
            let uv = if n.y.abs() > 0.82 { [q.x, q.z] } else if n.x.abs() > n.z.abs() { [q.z, -q.y / up] } else { [q.x, -q.y / up] };
            self.v.push(Vertex { at: q.arr(), normal: snorm(n), uv: uv.map(|k| k / TILE_UNITS), color: [c[0], c[1], c[2], (s.0 >> 8) as u8], extra: [s.0 as u8, self.part, 0, 0] });
        }
    }
    /// Corners in order, counter-clockwise from the front.
    pub fn quad(&mut self, s: Surf, p: [V3; 4]) {
        self.tri(s, [p[0], p[1], p[2]]);
        self.tri(s, [p[0], p[2], p[3]]);
    }
    /// Build with a turn or a move applied on top.
    pub fn with(&mut self, f: Pose3, build: impl FnOnce(&mut Mesh)) {
        let was = self.frame;
        self.frame = was.then(f);
        build(self);
        self.frame = was;
    }
    /// Box by its base centre: x, floor y, z, then width, height, depth.
    #[allow(clippy::too_many_arguments)]
    pub fn boxy(&mut self, s: Surf, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, turn: f32) {
        self.with(Pose3::at(x, y, z).then(Pose3::rot_y(turn)), |m| {
            let (w, d) = (w / 2.0, d / 2.0);
            let c = |i: u8| v3(if i & 1 == 0 { -w } else { w }, if i & 2 == 0 { 0.0 } else { h }, if i & 4 == 0 { -d } else { d });
            for f in [[4, 5, 7, 6], [1, 0, 2, 3], [5, 1, 3, 7], [0, 4, 6, 2], [6, 7, 3, 2], [0, 1, 5, 4]] { m.quad(s, f.map(c)); }
        });
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cube(&mut self, s: Surf, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) { self.boxy(s, x, y, z, w, h, d, 0.0) }
    /// Bottom radius, top radius, height, sides. A top radius of 0 makes a cone.
    #[allow(clippy::too_many_arguments)]
    pub fn cyl(&mut self, s: Surf, x: f32, y: f32, z: f32, r0: f32, r1: f32, h: f32, sides: usize) {
        self.with(Pose3::at(x, y, z), |m| {
            let p = |i: usize, r: f32, y: f32| { let a = i as f32 / sides as f32 * TAU; v3(a.sin() * r, y, a.cos() * r) };
            for i in 0..sides {
                m.quad(s, [p(i, r0, 0.0), p(i + 1, r0, 0.0), p(i + 1, r1, h), p(i, r1, h)]);
                m.tri(s, [p(i, r1, h), p(i + 1, r1, h), v3(0.0, h, 0.0)]);
                m.tri(s, [p(i + 1, r0, 0.0), p(i, r0, 0.0), v3(0.0, 0.0, 0.0)]);
            }
        });
    }
    /// A list of boxes around `at`: x, floor y, z, width, height, depth.
    pub fn boxes(&mut self, at: V3, list: &[(Surf, [i16; 6])]) {
        for (s, b) in list { let [x, y, z, w, h, d] = b.map(|v| v as f32 / 100.0); self.cube(*s, at.x + x, at.y + y, at.z + z, w, h, d); }
    }
    /// A list of cylinders around `at`: x, floor y, z, bottom and top radius, height, sides.
    pub fn cyls(&mut self, at: V3, list: &[(Surf, [i16; 7])]) {
        for (s, b) in list { let [x, y, z, r0, r1, h, n] = b.map(|v| v as f32 / 100.0); self.cyl(*s, at.x + x, at.y + y, at.z + z, r0, r1, h, n as usize); }
    }
    /// A flat ring on the floor.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(&mut self, s: Surf, x: f32, y: f32, z: f32, r0: f32, r1: f32, sides: usize) {
        let p = |i: usize, r: f32| { let a = i as f32 / sides as f32 * TAU; v3(x + a.sin() * r, y, z + a.cos() * r) };
        for i in 0..sides { self.quad(s, [p(i, r0), p(i, r1), p(i + 1, r1), p(i + 1, r0)]); }
    }
    /// A ball around the origin, or just its top part when `down` is less than half a turn.
    pub fn ball(&mut self, s: Surf, r: f32, around: usize, rows: usize, down: f32) {
        let p = |i: usize, j: usize| {
            let (a, b) = (i as f32 / around as f32 * TAU, j as f32 / rows as f32 * down);
            v3(a.sin() * b.sin(), b.cos(), a.cos() * b.sin()) * r
        };
        for j in 0..rows { for i in 0..around { self.quad(s, [p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)]); } }
    }
    pub fn torus(&mut self, s: Surf, r: f32, tube: f32, sides: usize, around: usize) {
        let p = |i: usize, j: usize| {
            let (a, b) = (i as f32 / around as f32 * TAU, j as f32 / sides as f32 * TAU);
            let k = r + b.cos() * tube;
            v3(a.sin() * k, b.sin() * tube, a.cos() * k)
        };
        for j in 0..sides { for i in 0..around { self.quad(s, [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)]); } }
    }
    /// Gabled roof with its ridge along x, closed ends and a board under each eave.
    #[allow(clippy::too_many_arguments)]
    pub fn gable(&mut self, s: Surf, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, eave: f32) {
        let (hw, hd, w2, d2) = (w / 2.0 + eave, d / 2.0 + eave, w / 2.0, d / 2.0);
        self.with(Pose3::at(x, y, z), |m| {
            let p = |x, y, z| v3(x, y + 0.16, z);
            m.quad(s, [p(-hw, 0.0, hd), p(hw, 0.0, hd), p(hw, h, 0.0), p(-hw, h, 0.0)]);
            m.quad(s, [p(hw, 0.0, -hd), p(-hw, 0.0, -hd), p(-hw, h, 0.0), p(hw, h, 0.0)]);
            m.tri(PLASTER, [v3(w2, 0.0, d2), v3(w2, 0.0, -d2), v3(w2, h * 0.9, 0.0)]);
            m.tri(PLASTER, [v3(-w2, 0.0, -d2), v3(-w2, 0.0, d2), v3(-w2, h * 0.9, 0.0)]);
            for k in [hd, -hd] { m.cube(DARKWOOD, 0.0, -0.06, k, hw * 2.0, 0.2, 0.12); }
            m.cube(s, 0.0, h + 0.08, 0.0, hw * 2.0 + 0.06, 0.16, 0.26);
        });
    }
    /// Roof sloping on all four sides, by the middle of its foot; `ridge` is half the length of its top line.
    #[allow(clippy::too_many_arguments)]
    pub fn hip(&mut self, s: Surf, x: f32, y: f32, z: f32, hw: f32, hd: f32, ridge: f32, h: f32) {
        self.with(Pose3::at(x, y, z), |m| {
            let (a, b, c, d) = (v3(-hw, 0.0, hd), v3(hw, 0.0, hd), v3(hw, 0.0, -hd), v3(-hw, 0.0, -hd));
            let (l, r) = (v3(-ridge, h, 0.0), v3(ridge, h, 0.0));
            m.quad(s, [a, b, r, l]);
            m.quad(s, [c, d, l, r]);
            m.tri(s, [b, c, r]);
            m.tri(s, [d, a, l]);
            m.cube(DARKWOOD, 0.0, -0.12, 0.0, hw * 2.0, 0.14, hd * 2.0);
            m.cube(s, 0.0, h - 0.06, 0.0, ridge * 2.0 + 0.2, 0.16, 0.26);
        });
    }
    /// Puts what was built in order from near to far, so the graphics card can skip most of what ends up hidden.
    /// Every view looks north and a little down, so one order does for all of them. Things built one after another
    /// within a few steps, such as a whole house, stay together in the order they were built: where two of their
    /// surfaces share a plane, the later one still shows. `part` says where a moving part starts out.
    pub fn near_first(&mut self, part: impl Fn(usize) -> Pose3) {
        const QUAD: usize = 6;
        let all = self.v.len();
        let mut lumps: Vec<(u32, usize, usize)> = vec![];
        let (mut from, mut sum) = (0, V3::default());
        for i in (0..all).step_by(QUAD) {
            let (a, c) = (self.v[i].at, self.v[i + 2].at); // opposite corners, so halfway is its middle
            sum = sum + v3(a[0] + c[0], a[1] + c[1], a[2] + c[2]);
            let (first, end) = (&self.v[from], (i + QUAD).min(all));
            if let Some(next) = self.v.get(end) {
                let (x, z) = (next.at[0] - first.at[0], next.at[2] - first.at[2]);
                if x * x + z * z < 36.0 && next.extra[1] == first.extra[1] { continue; }
            }
            let mid = part(first.extra[1] as usize).point(sum * (0.5 / (end - from).div_ceil(QUAD) as f32));
            lumps.push((((1000.0 - mid.z - mid.y * 0.5) * 64.0) as u32, from, end));
            (from, sum) = (end, V3::default());
        }
        lumps.sort_unstable();
        let mut v = Vec::with_capacity(all);
        for (_, from, end) in lumps { v.extend_from_slice(&self.v[from..end]); }
        self.v = v;
    }

    /// An eight-sided gem.
    pub fn gem(&mut self, s: Surf, r: f32) { self.ball(s, r, 4, 2, PI) }

    /// An upright painted card, by the middle of its foot. `uv` is left, top, right, bottom.
    #[allow(clippy::too_many_arguments)]
    pub fn card(&mut self, at: V3, w: f32, h: f32, uv: [f32; 4], rgb: [u8; 3], own_light: u8, normal: V3, sway: u8) {
        let (l, r) = (at.x - w / 2.0, at.x + w / 2.0);
        self.corners([v3(l, at.y, at.z), v3(r, at.y, at.z), v3(r, at.y + h, at.z), v3(l, at.y + h, at.z)], uv, [rgb[0], rgb[1], rgb[2], 0], [SPRITE, self.part, own_light, sway], normal);
    }
    /// Four corners with texture positions of their own: bottom left, bottom right, top right, top left.
    pub fn corners(&mut self, p: [V3; 4], uv: [f32; 4], color: [u8; 4], extra: [u8; 4], normal: V3) {
        let [l, t, r, b] = uv;
        let uvs = [[l, b], [r, b], [r, t], [l, t]];
        for i in [0, 1, 2, 0, 2, 3] {
            self.v.push(Vertex { at: p[i].arr(), normal: snorm(normal), uv: uvs[i], color, extra });
        }
    }
}
