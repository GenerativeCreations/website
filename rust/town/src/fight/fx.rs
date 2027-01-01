//! Shapes of light for the fight, drawn afresh every frame over the still arena, and the odd prop.
use crate::cast::{FRAME_H, FRAME_W, Ink};
use crate::math::*;
use crate::mesh::*;
use crate::pixels::*;
use crate::scene::{SPRITES_H, SPRITES_W, billboard};
use std::f32::consts::{PI, TAU};

/// `soft` adds light to what is behind it, `solid` is bright enough to bloom. The directions are the camera's,
/// and `gain` turns the big glows down for anyone who asked for fewer flashes.
pub struct Brush<'a> { pub solid: &'a mut Mesh, pub soft: &'a mut Mesh, pub right: V3, pub up: V3, pub gain: f32 }
/// Something that plays out once. `draw` is told how far along it is, 0 to 1.
pub struct Fx { pub t: f32, pub life: f32, pub draw: Box<dyn Fn(&mut Brush, f32)> }

/// A burst of rays facing the viewer. Each runs from `near` to `far`, both given as where it starts and how much further it gets.
pub struct Star { pub n: usize, pub turn: f32, pub near: (f32, f32), pub far: (f32, f32), /** Some rays reach further: how much, and how often. */ pub odd: f32, pub every: usize, pub w: f32, pub rgb: [u32; 2], pub fade: f32, pub size: f32 }
pub const STAR: Star = Star { n: 0, turn: 0.0, near: (0.0, 0.0), far: (0.0, 0.0), odd: 0.0, every: 1, w: 0.0, rgb: [0; 2], fade: 1.0, size: 1.0 };

/// Fast away, slow to settle.
pub fn ease(t: f32) -> f32 { 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3) }
/// Up and back down again.
pub fn arch(t: f32) -> f32 { (t.clamp(0.0, 1.0) * PI).sin() }

impl Brush<'_> {
    fn patch(&mut self, p: [V3; 4], c: [(Rgb, f32); 4], kind: u8) {
        for i in [0, 1, 2, 0, 2, 3] {
            let ([r, g, b], a) = c[i];
            self.soft.v.push(Vertex { at: p[i].arr(), normal: [0; 4], uv: [0.0; 2], color: [r, g, b, (a * 255.0) as u8], extra: [kind, 0, 0, 0] });
        }
    }
    /// A ribbon of light. `at` gives its middle, half its width, and its strength, from one end (0) to the
    /// other (1). `core` is how much of the width is bright enough to bloom; with none of it, the ribbon only
    /// adds light to what is behind.
    pub fn band(&mut self, n: usize, rgb: [u32; 2], core: f32, at: &dyn Fn(f32) -> (V3, V3, f32)) {
        let kind = if core > 0.0 { 5 } else { 6 };
        let look = |t: f32| (at(t), mix(hex(rgb[0]), hex(rgb[1]), t));
        let mut was = look(0.0);
        for i in 1..=n {
            let now = look(i as f32 / n as f32);
            let (((a, u, j), c), ((b, v, k), d)) = (was, now);
            for s in [-1.0, 1.0] { self.patch([a, b, b + v * s, a + u * s], [(c, j), (d, k), (d, 0.0), (c, 0.0)], kind); }
            if core > 0.0 {
                let [x, y, z] = mix(c, [255; 3], 0.35);
                self.solid.corners([a - u * core, b - v * core, b + v * core, a + u * core], [0.0; 4], [x, y, z, 120], [PLAIN, 0, 0, 0], self.up);
            }
            was = now;
        }
    }
    pub fn glow(&mut self, at: V3, size: f32, rgb: u32, power: f32) { billboard(self.soft, at, self.right, self.up, size, size, rgb, 1.0, power * self.gain, 0); }
    fn flat(&mut self, at: V3, r: f32, c: [u8; 4], extra: [u8; 4]) {
        let p = [(-r, r), (r, r), (r, -r), (-r, -r)].map(|(x, z)| v3(at.x + x, 0.03, at.z + z));
        self.soft.corners(p, [0.0, 0.0, 1.0, 1.0], c, extra, v3(0.0, 1.0, 0.0));
    }
    /// Light lying on the floor.
    pub fn pool(&mut self, at: V3, r: f32, rgb: u32, power: f32) { let [x, y, z] = hex(rgb); self.flat(at, r, [x, y, z, 255], [0, 0, (power * self.gain * 64.0) as u8, 0]); }
    /// Something dark spilled on the floor.
    pub fn spill(&mut self, at: V3, r: f32, rgb: u32, a: f32) { let [x, y, z] = hex(rgb); self.flat(at, r, [x, y, z, (a * 255.0) as u8], [1, 0, 0, 0]); }
    /// A splinter of light, pointed at both ends.
    pub fn ray(&mut self, a: V3, b: V3, w: f32, rgb: u32, power: f32) {
        let side = (b - a).cross(self.right.cross(self.up)).unit() * w;
        self.band(2, [rgb; 2], 0.35, &|t| (a.lerp(b, t), side * arch(t), power));
    }
    pub fn star(&mut self, at: V3, s: Star, k: f32) {
        let e = ease(k);
        for i in 0..s.n {
            let (y, x) = (i as f32 * TAU / s.n as f32 + s.turn).sin_cos();
            let d = v3(x, y, 0.0);
            let far = s.far.0 + e * (s.far.1 + (i % s.every) as f32 * s.odd);
            self.ray(at + d * ((s.near.0 + e * s.near.1) * s.size), at + d * (far * s.size), s.w * (1.0 - k) * s.size, s.rgb[i % 2], 1.0 - k * s.fade);
        }
    }
    /// The mark of a swing: part of a circle facing the viewer, `k` of its full thickness.
    pub fn slash(&mut self, at: V3, r: f32, from: f32, sweep: f32, w: f32, rgb: u32, k: f32) {
        let (x, y) = (self.right, self.up);
        self.band(14, [rgb; 2], 0.3, &|t| { let (s, c) = (from + sweep * t).sin_cos(); let d = x * c + y * s; (at + d * r, d * (w * arch(t) * k), k.sqrt()) });
    }
    /// A hoop of light, lying on the floor or facing the viewer.
    pub fn ring(&mut self, at: V3, r: f32, w: f32, rgb: u32, k: f32, lying: bool) {
        let (x, y) = if lying { (v3(1.0, 0.0, 0.0), v3(0.0, 0.0, -1.0)) } else { (self.right, self.up) };
        self.band(32, [rgb; 2], 0.18, &|t| { let (s, c) = (t * TAU).sin_cos(); let d = x * c + y * s; (at + d * r, d * (w * k), k) });
    }
    /// A tongue of fire. Any two colours, from foot to tip.
    pub fn flame(&mut self, at: V3, w: f32, h: f32, t: f32, rgb: [u32; 2], k: f32) {
        let (r, u) = (self.right, self.up);
        self.band(6, rgb, 0.0, &|s| (at + u * (h * s) + r * ((s * 4.5 - t * 10.0).sin() * s * w * 0.8), r * (w * (1.0 - s).powf(0.8) * (0.5 + arch(s * 0.9 + 0.1) * 0.6)), k * (1.0 - s * 0.6)));
    }
    /// A shaft of light falling to `at` from somewhere up in the flies.
    pub fn beam(&mut self, from: V3, at: V3, w: f32, rgb: u32, k: f32) {
        let r = self.right;
        self.band(3, [rgb; 2], 0.0, &|t| (from.lerp(at, t), r * lerp(w * 0.25, w, t), k * (0.35 + t * 0.4)));
        self.pool(at, w * 1.5, rgb, k * 1.1);
    }
    /// Splinters thrown out from `at`. The same `seed` always flies the same way.
    #[allow(clippy::too_many_arguments)]
    pub fn spray(&mut self, at: V3, n: usize, seed: u32, far: f32, w: f32, rgb: &[u32], k: f32) {
        let mut d = Rng(seed);
        for i in 0..n {
            let way = v3(d.both(), d.both() * 0.8 + 0.3, d.both() * 0.5).unit() * (far * (0.35 + d.next() * 0.8));
            let p = |k: f32| at + way * ease(k) - v3(0.0, k * k * 1.3, 0.0);
            self.ray(p(k), p(k + 0.14), w * (1.0 - k), rgb[i % rgb.len()], 1.0);
        }
    }
    /// A scrap of paper with a line or two on it.
    pub fn note(&mut self, f: Pose3, s: f32, rgb: u32) {
        self.solid.with(f.then(Pose3::scale(s, s, s)), |m| {
            m.quad(glow(rgb, 46), [v3(-0.5, -0.45, 0.0), v3(0.5, -0.45, 0.0), v3(0.5, 0.45, 0.0), v3(-0.5, 0.45, 0.0)]);
            for (y, w) in [(0.12, 0.34), (-0.12, 0.2)] { m.quad(paint(0x4a4058), [v3(-0.34, y - 0.05, 0.02), v3(w, y - 0.05, 0.02), v3(w, y + 0.05, 0.02), v3(-0.34, y + 0.05, 0.02)]); }
        });
    }
    /// Paper let go in the air.
    #[allow(clippy::too_many_arguments)]
    pub fn papers(&mut self, at: V3, n: usize, seed: u32, far: f32, s: f32, rgb: &[u32], k: f32) {
        let mut d = Rng(seed);
        for i in 0..n {
            let way = v3(d.both(), d.both() * 0.6 + 0.55, d.both() * 0.6).unit() * (far * (0.35 + d.next() * 0.75));
            let mut p = at + way * ease(k) - v3((k * 9.0 + d.next() * 6.0).sin() * 0.2 * k, k * k * 2.6, 0.0);
            p.y = p.y.max(0.06);
            self.note(Pose3 { at: p, ..Pose3::rot_z(d.next() * 6.0 + k * 4.0).then(Pose3::rot_y(d.next() * 6.0 + k * 9.0)) }, s * (1.0 - k.powi(4)), rgb[i % rgb.len()]);
        }
    }
    /// A painted card, by its middle. `own` is how much it shines by itself.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(&mut self, uv: [f32; 4], at: V3, w: f32, h: f32, turn: f32, own: f32, flash: Option<(u32, f32)>) {
        let f = Pose3 { at, ..Pose3::rot_z(turn) };
        let p = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| f.point(v3(x / 2.0, y / 2.0, 0.0)));
        let c = flash.map_or([255, 255, 255, 0], |(rgb, k)| { let c = hex(rgb); [c[0], c[1], c[2], (k * 64.0) as u8] });
        self.solid.corners(p, uv, c, [SPRITE, 0, (own * 255.0) as u8, 0], v3(0.0, 0.55, 0.835));
    }
    /// Night behind the arena: the sky keeps only some of `rgb`, more of it near the floor.
    pub fn night(&mut self, rgb: u32, a: f32) {
        let c = hex(rgb);
        let (low, high) = ((c, a), (mix(c, [4, 6, 12], 0.75), a));
        self.patch([v3(-70.0, -6.0, -4.8), v3(70.0, -6.0, -4.8), v3(70.0, 9.0, -4.8), v3(-70.0, 9.0, -4.8)], [low, low, high, high], 5);
        self.patch([v3(-70.0, 9.0, -4.8), v3(70.0, 9.0, -4.8), v3(70.0, 50.0, -4.8), v3(-70.0, 50.0, -4.8)], [high; 4], 5);
    }
}
/// Where one of the cast's frames sits on the sheet.
pub fn frame_uv((x, y): (i32, i32)) -> [f32; 4] {
    let (w, h) = (SPRITES_W as f32, SPRITES_H as f32);
    [x as f32 / w, y as f32 / h, (x + FRAME_W) as f32 / w, (y + FRAME_H) as f32 / h]
}

// ---------------------------------------------------------------- props
pub fn acorn() -> Grid {
    let mut g = Grid::new(16, 18);
    g.orb(8.0, 10.0, 5.5, 6.5, 0xc98240);
    g.cut(8.0, 7.0, 7.0, 5.0, ramp(0x7a5230), &|_, y| y < 8.0);
    g.bar(7.0, 0.0, 2, 3, 0x4b3426);
    g.outline()
}
/// It listens.
pub fn duck() -> Grid {
    let mut g = Grid::new(44, 42);
    let y = ramp(0xffc928);
    g.ball(21.0, 29.0, 18.0, 11.0, y);
    g.ball(38.0, 24.0, 4.0, 5.0, y);
    g.ball(15.0, 13.0, 11.0, 11.0, y);
    g.orb(25.0, 28.0, 8.0, 5.5, 0xf0a81c);
    g.orb(3.5, 16.0, 4.0, 2.6, 0xf07a2c);
    g.disc(12.0, 11.0, 2.4, 3.0, 0x1c1720);
    g.set(11.0, 10.0, [255; 3]);
    g.outline()
}
/// Five things nobody asked for, in the order they arrive. The last one is the kitchen sink.
pub const PERKS: usize = 5;
/// Where each one sits on the painting of Scope Creep, in its pixels.
pub const PERK_AT: [(f32, f32); PERKS] = [(57.0, 9.0), (18.0, 30.0), (102.0, 14.0), (8.0, 62.0), (58.0, -9.0)];
pub fn perk(i: usize) -> Grid {
    let mut g = Grid::new(30, 30);
    match i {
        0 => { // a hat with a propeller
            for (k, c) in [(0.0, 0xe2483c), (1.0, 0xffd23f), (2.0, 0x3f8fd0)] { g.cut(15.0, 26.0, 11.0, 11.0, ramp(c), &|x, y| y < 26.0 && (x - 4.0) / 7.4 >= k); }
            g.bar(14.0, 8.0, 2, 8, 0x8a93a0);
            g.bar(2.0, 25.0, 26, 3, 0xb8342c);
        }
        1 => { // a dish, for reasons
            g.stroke(15.0, 16.0, 24.0, 29.0, 0x5a6472, 3);
            g.orb(13.0, 13.0, 11.0, 11.0, 0xc8d2da);
            g.orb(11.0, 11.0, 7.0, 7.0, 0x93a3b2);
            g.stroke(12.0, 12.0, 3.0, 3.0, 0x5a6472, 2);
            g.disc(3.5, 3.5, 2.5, 2.5, 0xff5a4a);
        }
        2 => { // a chat window
            g.slab(2.0, 3.0, 26, 17, ramp(0xf2f6f8));
            g.bar(6.0, 20.0, 6, 3, 0xf2f6f8);
            g.bar(6.0, 23.0, 3, 3, 0xf2f6f8);
            g.bar(2.0, 3.0, 26, 4, 0x3fa7d8);
            for x in [7.0, 13.0, 19.0] { g.bar(x, 11.0, 4, 4, 0x4a5868); }
        }
        3 => { // a booster
            g.slab(8.0, 4.0, 13, 20, ramp(0xd8dde2));
            g.cut(14.5, 7.0, 7.0, 7.0, ramp(0xe2483c), &|_, y| y < 6.0);
            g.bar(8.0, 13.0, 13, 3, 0xe2483c);
            g.bar(10.0, 24.0, 9, 3, 0x49525e);
            for x in [4.0, 21.0] { g.slab(x, 17.0, 4, 9, ramp(0xe2483c)); }
        }
        _ => { // the kitchen sink
            g.slab(1.0, 14.0, 28, 11, ramp(0xdfe7ea));
            g.rect(1.0, 13.0, 28, 2, [255; 3]);
            g.bar(4.0, 15.0, 22, 3, 0x8fa3ad);
            g.bar(10.0, 25.0, 10, 3, 0x9aa7ae);
            g.bar(13.0, 4.0, 3, 10, 0xb9c6cc);
            g.bar(13.0, 3.0, 9, 3, 0xb9c6cc);
            g.bar(20.0, 6.0, 2, 3, 0xb9c6cc);
            for (x, c) in [(8.0, 0xe2483c), (19.0, 0x3f8fd0)] { g.bar(x, 10.0, 3, 3, c); }
        }
    }
    g.outline()
}
/// The biggest word there is, in blocks: pale letters with a thick red edge.
pub fn big_no(m: &mut Mesh) {
    for (i, rows) in [[0b10001, 0b11001, 0b10101, 0b10011, 0b10001], [0b01110, 0b10001, 0b10001, 0b10001, 0b01110]].into_iter().enumerate() {
        for (y, row) in rows.into_iter().enumerate() { for x in 0..5 { if row >> (4 - x) & 1 == 1 {
            let (x, y) = (i as f32 * 5.9 + x as f32 - 4.95, 4.0 - y as f32);
            m.cube(glow(0xc8141c, 84), x, y - 0.3, -0.3, 1.6, 1.6, 1.0);
            m.cube(glow(0xfff0dc, 110), x, y, 0.0, 1.0, 1.0, 1.1);
        } } }
    }
}
