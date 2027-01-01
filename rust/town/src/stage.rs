//! Turns a scene and a camera into a picture.
use crate::pixels::Grid;
use crate::gpu::{Card, Kind, Slot, Target};
use crate::math::*;
use crate::mesh::{Mesh, bytes};
use crate::scene::{Light, MAX_PARTS, Mood, SPRITES_H, SPRITES_W, Scene, Sprites, linear};
use crate::shaders::Prog;
use crate::tiles;
use crate::town::SEA_Y;
use web_sys::HtmlCanvasElement;

// textures
const TILES: usize = 0;
const SPRITES: usize = 1;
const WORDS: usize = 2;
const SHADE: usize = 3;
const EDGES: usize = 4;
const DEPTH: usize = 5;
const PICTURE: usize = 6;
const SOFT: [usize; 2] = [7, 8];
const BLOOM: [usize; 2] = [9, 10];
const MIRROR: [usize; 3] = [11, 12, 13];
// buffers
const GLOBALS: [usize; 2] = [0, 1];
const PARTS: usize = 2;
const POST: [usize; 5] = [3, 4, 5, 6, 7];
const STILL: [usize; 2] = [8, 9];
const MOVING: [usize; 2] = [10, 11];

pub const WORDS_W: u32 = 2048;
pub const WORDS_H: u32 = 1024;

const SOFT_H: u32 = 360;
const BLOOM_H: u32 = 120;

/// Rows kept for the signs over the stalls.
const SIGN_ROWS: u32 = 150;

pub struct Camera { pub eye: V3, pub target: V3, pub fov: f32 }
/// The finishing touches: lens blur, how far the wipe has closed, flash.
#[derive(Clone, Copy, Default)]
pub struct Finish { pub lens: f32, pub wipe: f32, pub flash: f32 }

pub struct Stage {
    pub card: Box<dyn Card>,
    pub canvas: HtmlCanvasElement,
    pub sprites: Sprites,
    rich: bool,
    size: (u32, u32),
    ratio: f64,
    slow: f32,
    odd: bool,
    /// Where the shadow box was when shadows were last drawn.
    shaded: V3,
    counts: [u32; 2],
    moving: [Mesh; 2],
    shelf: (u32, u32, u32),
    /// Tests skip the drawing while they hurry the clock along.
    #[cfg(feature = "probe")]
    pub blind: bool,
}

impl Stage {
    pub fn new(card: Box<dyn Card>, canvas: HtmlCanvasElement, rich: bool, tiles: &[Grid], sprites: Sprites) -> Stage {
        let mut card = card;
        card.texture(TILES, Kind::Art { layers: tiles::LAYERS as u32, mips: 7 }, 64, 64);
        for (layer, g) in tiles.iter().enumerate() {
            for (level, m) in tiles::mips(g).iter().enumerate() { let n = 64 >> level; card.paint(TILES, layer as u32, level as u32, 0, 0, n, n, m); }
        }
        card.texture(SPRITES, Kind::Art { layers: 1, mips: 1 }, SPRITES_W as u32, SPRITES_H as u32);
        card.texture(WORDS, Kind::Words, WORDS_W, WORDS_H);
        let shade = if rich { 2048 } else { 1024 };
        card.texture(SHADE, Kind::Shade, shade, shade);
        for (s, t) in [(Slot::Tiles, TILES), (Slot::Sprites, SPRITES), (Slot::Words, WORDS), (Slot::Shade, SHADE)] { card.bind(s, t); }
        let limit = if rich { 1.75 } else { 1.5 };
        let ratio = crate::page::window().device_pixel_ratio().min(limit);
        Stage { card, canvas, sprites, rich, size: (0, 0), ratio, slow: 0.0, odd: false, shaded: V3::default(), counts: [0; 2], moving: Default::default(), shelf: (0, 0, 0), #[cfg(feature = "probe")] blind: false }
    }
    pub fn aspect(&self) -> f32 { self.size.0.max(1) as f32 / self.size.1.max(1) as f32 }
    /// Portrait phones need a taller view to see the same width of town.
    pub fn fov(&self) -> f32 { let a = self.aspect(); if a < 0.8 { 50.0 } else if a < 1.2 { 44.0 } else { 38.0 } }

    pub fn fit(&mut self) {
        let (w, h) = (self.canvas.client_width().max(1), self.canvas.client_height().max(1));
        let size = ((w as f64 * self.ratio) as u32, (h as f64 * self.ratio) as u32);
        if size == self.size { return; }
        self.size = size;
        let (w, h) = (size.0.max(8), size.1.max(8));
        self.canvas.set_width(w);
        self.canvas.set_height(h);
        self.size = (w, h);
        let c = &mut self.card;
        if self.rich { c.texture(EDGES, Kind::Smooth, w, h); }
        c.texture(DEPTH, Kind::Depth, w, h);
        c.texture(PICTURE, Kind::Picture, w, h);
        // Blurred copies are as tall on every screen, so they look the same and cost the same.
        for (pair, tall) in [(SOFT, SOFT_H), (BLOOM, BLOOM_H)] { for t in pair { c.texture(t, Kind::Picture, tall * w / h, tall); } }
        if self.rich {
            c.texture(MIRROR[0], Kind::Smooth, w / 2, h / 2);
            c.texture(MIRROR[1], Kind::Depth, w / 2, h / 2);
            c.texture(MIRROR[2], Kind::Picture, w / 2, h / 2);
        }
    }
    /// Drop resolution before dropping frames.
    pub fn pace(&mut self, dt: f32) {
        self.slow = if dt > 1.0 / 34.0 { self.slow + 1.0 } else { (self.slow - 0.5).max(0.0) };
        if self.slow > 50.0 && self.ratio > 0.75 {
            self.ratio = (self.ratio * 0.8).max(0.75);
            self.slow = 0.0;
        }
    }
    /// Send a small canvas of lettering to its spot on the words sheet.
    pub fn letter(&self, c: &HtmlCanvasElement, x: u32, y: u32) { self.card.from_canvas(WORDS, c, x, y); }
    /// Find room on the words sheet. Rows from `floor` down can be cleared again with `wipe_words`.
    pub fn room(&mut self, w: u32, h: u32) -> (u32, u32) {
        let (mut x, mut y, mut tall) = self.shelf;
        if x + w > WORDS_W { (x, y, tall) = (0, y + tall, 0); }
        if y + h > WORDS_H { (x, y, tall) = (0, SIGN_ROWS, 0); }
        self.shelf = (x + w + 2, y, tall.max(h + 2));
        (x, y)
    }
    /// The top rows hold the town's own signs, and stay.
    pub fn wipe_words(&mut self) { self.shelf = (0, SIGN_ROWS, 0); }
    /// Carry on with another graphics card after losing one.
    pub fn restart(&mut self, card: Box<dyn Card>, canvas: HtmlCanvasElement) {
        let mut new = Stage::new(card, canvas, self.rich, &tiles::paint_all(), std::mem::take(&mut self.sprites));
        new.sprites.resend();
        *self = new;
    }

    pub fn draw(&mut self, s: &mut Scene, cam: &Camera, f: Finish, air: impl FnOnce(&mut Mesh, V3, V3)) {
        self.fit();
        #[cfg(feature = "probe")]
        if self.blind { return; }
        let (w, h) = self.size;
        let aspect = self.aspect();
        let (right, up, back) = axes(cam.eye, cam.target);
        let [mut solid, mut soft] = std::mem::take(&mut self.moving);
        solid.v.clear();
        soft.v.clear();
        s.moving(&mut self.sprites, right, up, &mut solid, &mut soft);
        shafts(&mut soft, &s.mood, cam.target, right, up, s.time);
        air(&mut soft, right, up);
        s.signs(right, up, &mut soft);

        let c = &mut self.card;
        self.sprites.send(|y, h, px| c.paint(SPRITES, 0, 0, 0, y, SPRITES_W as u32, h, px));
        if s.stale {
            s.stale = false;
            for (id, m) in STILL.into_iter().zip([&s.solid, &s.soft]) { c.buffer(id, false, bytes(&m.v)); }
            self.counts = [s.solid.v.len() as u32, s.soft.v.len() as u32];
            self.odd = false;
        }
        for (id, m) in MOVING.into_iter().zip([&solid, &soft]) { c.buffer(id, false, bytes(&m.v)); }

        // ---- numbers for the shaders
        let mut parts = Vec::with_capacity(MAX_PARTS * 16);
        for p in &s.parts {
            let k = if p.shown { 1.0 } else { 0.0 };
            let (x, y, z, t) = (p.at.x * k, p.at.y * k, p.at.z * k, p.tint.unwrap_or_default());
            parts.extend([x.x, y.x, z.x, p.at.at.x, x.y, y.y, z.y, p.at.at.y, x.z, y.z, z.z, p.at.at.z, t.x, t.y, t.z, p.tint.is_some() as u8 as f32]);
        }
        parts.resize(MAX_PARTS * 16, 0.0);
        c.buffer(PARTS, true, floats(&parts));
        let m = &s.mood;
        // The shadow box follows the viewer; snapping stops shadow edges crawling.
        let at = v3((m.focus.x * 2.0).round() / 2.0, m.focus.y, (m.focus.z * 2.0).round() / 2.0);
        // It is always evening here: a low sun, so shadows run long.
        let sun_at = v3(m.sun_at.x, m.sun_at.y * 0.62, m.sun_at.z).unit();
        let from = at + sun_at * 26.0;
        let (sx, sy, sz) = axes(from, at);
        let sun_view = M4::ortho(m.span.0, m.span.1, 1.0, 60.0).mul(&M4::view(from, sx, sy, sz));
        let tan = (cam.fov.to_radians() / 2.0).tan();
        let lens = M4::perspective(cam.fov, aspect, 0.5, 400.0);
        let lights = lights(s, cam.target, if self.rich { 8 } else { 4 });
        let mut globals = |id: usize, flip: bool| {
            // The reflection is the same view from under the water.
            let (eye, r, u, b) = if flip {
                let f = |v: V3| v3(v.x, -v.y, v.z);
                (v3(cam.eye.x, 2.0 * SEA_Y - cam.eye.y, cam.eye.z), f(right), f(up), f(back))
            } else { (cam.eye, right, up, back) };
            let mut g: Vec<f32> = Vec::with_capacity(108);
            g.extend(lens.mul(&M4::view(eye, r, u, b)).0);
            g.extend(sun_view.0);
            let mut v4 = |v: V3, w: f32| g.extend([v.x, v.y, v.z, w]);
            v4(eye, s.time);
            v4(r, m.lit);
            v4(u, flip as u8 as f32);
            v4(b, self.rich as u8 as f32);
            v4(v3(tan * aspect, tan, 1.12 / 0.6), 1.0);
            v4(m.sky, 0.0);
            v4(m.ground, 0.0);
            v4(sun_at, 0.0);
            v4(m.sun, 0.0);
            v4(m.fog, 0.0);
            v4(v3(m.near, m.far, lights.len() as f32), 0.0);
            for l in &lights { v4(l.at, l.reach); v4(l.color * l.power, 0.0); }
            g.resize(32 + 11 * 4 + 64, 0.0);
            c.buffer(id, true, floats(&g));
        };
        globals(GLOBALS[0], false);
        if self.rich { globals(GLOBALS[1], true); }

        // ---- shadows keep up fine at half the frame rate, unless the box moved: old shadows would land in the wrong place
        let world = |c: &mut Box<dyn Card>, p: Prog| {
            c.draw(p, Some(STILL[0]), self.counts[0]);
            c.draw(p, Some(MOVING[0]), solid.v.len() as u32);
        };
        c.bind(Slot::Globals, GLOBALS[0]);
        c.bind(Slot::Parts, PARTS);
        self.odd = !self.odd || self.shaded != at;
        if self.odd {
            self.shaded = at;
            let n = if self.rich { 2048 } else { 1024 };
            c.begin(Some(Target { color: None, resolve: None, depth: Some(SHADE) }), n, n);
            world(c, Prog::Shadow);
            c.end();
        }
        if self.rich {
            c.bind(Slot::Globals, GLOBALS[1]);
            c.begin(Some(Target { color: Some(MIRROR[0]), resolve: Some(MIRROR[2]), depth: Some(MIRROR[1]) }), w / 2, h / 2);
            world(c, Prog::World);
            c.draw(Prog::Sky, None, 3);
            c.end();
            c.bind(Slot::Globals, GLOBALS[0]);
            c.bind(Slot::PicA, MIRROR[2]);
        } else { c.bind(Slot::PicA, SOFT[0]); }
        c.begin(Some(if self.rich { Target { color: Some(EDGES), resolve: Some(PICTURE), depth: Some(DEPTH) } } else { Target { color: Some(PICTURE), resolve: None, depth: Some(DEPTH) } }), w, h);
        world(c, Prog::World);
        c.draw(Prog::Sea, None, 6);
        c.draw(Prog::Sky, None, 3);
        c.draw(Prog::Soft, Some(STILL[1]), self.counts[1]);
        c.draw(Prog::Soft, Some(MOVING[1]), soft.v.len() as u32);
        c.end();

        // ---- finishing
        let flip = if c.webgpu() { 1.0 } else { -1.0 };
        let px = |k: f32| (k / aspect / 720.0, k / 720.0);
        let ((sx, sy), (bx, by)) = (px(2.6), px(10.0));
        let (hw, hh, bw, bh) = (SOFT_H * w / h, SOFT_H, BLOOM_H * w / h, BLOOM_H);
        for (i, (from, to, step, keep, w, h)) in [(PICTURE, SOFT[0], (sx, 0.0), 0.0, hw, hh), (SOFT[0], SOFT[1], (0.0, sy), 0.0, hw, hh), (SOFT[0], BLOOM[0], (bx, 0.0), 1.0, bw, bh), (BLOOM[0], BLOOM[1], (0.0, by), 0.0, bw, bh)].into_iter().enumerate() {
            c.buffer(POST[i], true, floats(&[step.0, step.1, keep, 0.0, 0.0, 0.0, 0.0, 1.0]));
            c.bind(Slot::Post, POST[i]);
            c.bind(Slot::PicA, from);
            c.begin(Some(Target { color: Some(to), resolve: None, depth: None }), w, h);
            c.draw(Prog::Blur, None, 3);
            c.end();
        }
        c.buffer(POST[4], true, floats(&[f.lens, f.wipe, f.flash, aspect, 1.6, sun_at.x, 0.0, flip]));
        for (s, t) in [(Slot::Post, POST[4]), (Slot::PicA, PICTURE), (Slot::PicB, SOFT[1]), (Slot::PicC, BLOOM[1])] { c.bind(s, t); }
        c.begin(None, w, h);
        c.draw(Prog::Final, None, 3);
        c.end();
        c.show();
        self.moving = [solid, soft];
    }
}
/// Every soft glow also lights what stands around it, unless a lamp is already there.
/// The nearest few count; the last of them fades out before another takes its place.
fn lights(s: &Scene, near: V3, most: usize) -> Vec<Light> {
    let mut all: Vec<Light> = s.lights.iter().filter(|l| l.power > 0.0).copied().collect();
    for g in s.glows.iter().filter(|g| g.strength > 0.0 && g.size < 6.0) {
        if all.iter().all(|l| (l.at - g.at).len() > 1.6) { all.push(Light { at: g.at, color: linear(g.rgb), power: g.strength * 36.0, reach: 6.0 }); }
    }
    let away = |l: &Light| (l.at - near).len() - l.reach;
    all.sort_by(|a, b| away(a).total_cmp(&away(b)));
    if all.len() > most {
        let end = away(&all[most]);
        all.truncate(most);
        for l in &mut all { l.power *= ((end - away(l)) / 2.0).clamp(0.0, 1.0); }
    }
    all
}
/// Evening light coming down through the haze in slow sheaves. They stand still in the world, and fade in and out at the sides.
fn shafts(soft: &mut Mesh, m: &Mood, at: V3, right: V3, up: V3, t: f32) {
    for i in -2..=2 {
        let n = (at.x / 8.0).round() + i as f32;
        let foot = v3(n * 8.0 + (n * 12.9).sin() * 2.0, 0.0, at.z - 2.0 + (n * 7.3).sin() * 2.5);
        let near = (2.0 - (foot.x - at.x).abs() / 9.0).clamp(0.0, 1.0);
        let a = near * m.sun.x.min(1.0) * ((t * 0.1 + n * 2.1).sin() * 0.12 + 0.34); // no sun, no beams
        let (top, w) = (foot + v3(m.sun_at.x * 9.0, 15.0, -2.0), right * 3.2);
        soft.corners([foot - w, foot + w, top + w * 0.7, top - w * 0.7], [0.0, 0.0, 1.0, 1.0], [255, 184, 112, (a * 255.0) as u8], [7, 0, n as i32 as u8, 0], up);
    }
}
fn floats(v: &[f32]) -> &[u8] {
    // Safe: any bytes are valid u8s.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) }
}
