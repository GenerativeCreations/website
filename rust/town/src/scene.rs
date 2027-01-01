//! What there is to see: one solid mesh with moving parts, painted people, lights and soft glows.
use crate::cast::{self, FRAME_H, FRAME_W, Facing, Pose, Who};
use crate::math::*;
use crate::mesh::*;
use crate::pixels::{Grid, hex};
use crate::tiles;
use std::collections::HashMap;
use std::f32::consts::PI;

/// One painted pixel, in world units.
pub const PX: f32 = 0.05;
pub const MAX_PARTS: usize = 128;
pub const SPRITES_W: i32 = 2048;
pub const SPRITES_H: i32 = 1024;

pub fn linear(rgb: u32) -> V3 {
    let [r, g, b] = hex(rgb).map(|c| (c as f32 / 255.0).powf(2.2));
    v3(r, g, b)
}

/// People fill the sheet above this row, and everything else below it.
const OTHERS: i32 = 704;

/// Every painted card on one big sheet. People are added the first time they're needed.
pub struct Sprites {
    /// The people's part and everything else's. Each grows as it fills: the whole sheet is 8 MB, and opening the town needs 1.5.
    parts: [Grid; 2],
    /// Where the next person goes, and the next of anything else: across, down, and how tall that row is.
    shelves: [(i32, i32, i32); 2],
    people: HashMap<(Who, Facing, Pose), (i32, i32)>,
    others: HashMap<&'static str, [f32; 4]>,
    /// Rows of each part changed since the last upload.
    fresh: [Option<(i32, i32)>; 2],
}
impl Default for Sprites {
    fn default() -> Self { Self { parts: [Grid::new(SPRITES_W, 0), Grid::new(SPRITES_W, 0)], shelves: [(0, 0, 0); 2], people: HashMap::new(), others: HashMap::new(), fresh: [None; 2] } }
}
impl Sprites {
    fn add(&mut self, g: &Grid, shelf: usize) -> (i32, i32) {
        let (mut x, mut y, mut h) = self.shelves[shelf];
        let (part, room) = (&mut self.parts[shelf], [OTHERS, SPRITES_H - OTHERS][shelf]);
        if x + g.w > SPRITES_W { (x, y, h) = (0, y + h, 0); }
        if shelf == 0 && y + g.h > room {
            // no room for anyone else: wipe the people and paint them again as they turn up
            self.people.clear();
            part.data.fill(0);
            self.fresh[0] = Some((0, part.h));
            (x, y, h) = (0, 0, 0);
        }
        let end = (y + g.h).min(room);
        if end > part.h { part.data.append(&mut vec![0; (SPRITES_W * (end - part.h) * 4) as usize]); part.h = end; } // `resize` goes byte by byte
        part.blit(g, x, y);
        self.shelves[shelf] = (x + g.w + 1, y, h.max(g.h + 1)); // a gap, so neighbours never bleed in
        let (a, b) = self.fresh[shelf].unwrap_or((y, end));
        self.fresh[shelf] = Some((a.min(y), b.max(end)));
        (x, y + shelf as i32 * OTHERS)
    }
    /// Hands over the rows that changed since last time: where they go, how many, and their pixels.
    pub fn send(&mut self, mut to: impl FnMut(u32, u32, &[u8])) {
        for (i, f) in self.fresh.iter_mut().enumerate() {
            let Some((a, b)) = f.take() else { continue };
            to((a + i as i32 * OTHERS) as u32, (b - a) as u32, &self.parts[i].data[(a * SPRITES_W * 4) as usize..(b * SPRITES_W * 4) as usize]);
        }
    }
    /// A new graphics card starts with a clear sheet: send everything there is.
    pub fn resend(&mut self) { self.fresh = [0, 1].map(|i| Some((0, self.parts[i].h)).filter(|f| f.1 > 0)); }
    /// Where someone is on the sheet, looking this way in this pose.
    pub fn person(&mut self, who: Who, f: Facing, pose: Pose) -> (i32, i32) {
        if let Some(p) = self.people.get(&(who, f, pose)) { return *p; }
        let p = self.add(&cast::frame(who, f, pose), 0);
        self.people.insert((who, f, pose), p);
        p
    }
    pub fn other(&mut self, name: &'static str, draw: impl FnOnce() -> Grid) -> [f32; 4] {
        if let Some(uv) = self.others.get(name) { return *uv; }
        let g = draw();
        let (x, y) = self.add(&g, 1);
        let uv = uv_of(x, y, g.w, g.h);
        self.others.insert(name, uv);
        uv
    }
}
fn uv_of(x: i32, y: i32, w: i32, h: i32) -> [f32; 4] {
    let (sw, sh) = (SPRITES_W as f32, SPRITES_H as f32);
    [x as f32 / sw, y as f32 / sh, (x + w) as f32 / sw, (y + h) as f32 / sh]
}

/// Cards catch lamplight from above as well as in front.
const CARD: V3 = v3(0.0, 0.55, 0.835);

#[derive(Clone)]
pub struct Actor {
    pub who: Who,
    pub at: V3,
    pub facing: Facing,
    pub pose: Pose,
    /** How far off the ground. */ pub lift: f32,
    /// Speed upwards. Anything but 0 and they are in the air, until the ground stops them.
    pub rise: f32,
    /// How hard the ground pulls while they are.
    pub pull: f32,
    pub scale: f32,
    pub shown: bool,
    /// Tips them over, for the fallen.
    pub tilt: f32,
    /// Colour and brightness of a flash over the whole figure.
    pub flash: Option<(u32, f32)>,
    /// Being walked somewhere by a script.
    pub going: bool,
    /// Top of the body pushed sideways, as a share of their height: into a start, away from a stop.
    pub lean: f32,
    /// Squashed below 0, stretched above. A spring: nudge its speed with `nudge` and it rings once and settles.
    squash: f32, nudged: f32,
    /// Seconds left of a crouch, a skid and a wave.
    pub crouch: f32, pub skid: f32, pub wave: f32,
    /// How far through a full stride, 0 to 1, and how fast they really travel.
    stride: f32, pace: f32, was: V3,
    /// For whoever makes the noise and the dust: a foot has come down, or they have landed this fast.
    pub step: bool, pub landed: f32,
    clock: f32,
}
impl Actor {
    pub fn new(who: Who, at: V3, facing: Facing) -> Self {
        let clock = (who as u8 as f32 * 1.37) % 3.0;
        Self { who, at, facing, pose: Pose::Stand, scale: 1.0, shown: true, tilt: 0.0, lift: 0.0, rise: 0.0, pull: 26.0, flash: None, going: false, lean: 0.0, squash: 0.0, nudged: 0.0, crouch: 0.0, skid: 0.0, wave: 0.0, stride: 0.0, pace: 0.0, was: at, step: false, landed: 0.0, clock }
    }
    pub fn nudge(&mut self, by: f32) { self.nudged += by; }
    pub fn hop(&mut self, speed: f32) { if self.rise == 0.0 { self.rise = speed; self.nudge(speed * 0.7); } }
    /// Moves the body on: springs, falls, strides, and picks the pose to match.
    pub fn update(&mut self, dt: f32, moving: bool) {
        self.clock += dt;
        let went = (self.at.x - self.was.x).hypot(self.at.z - self.was.z).min(0.5);
        self.was = self.at;
        self.nudged -= (self.squash * 420.0 + self.nudged * 19.0) * dt;
        self.squash += self.nudged * dt;
        for t in [&mut self.crouch, &mut self.skid, &mut self.wave] { *t = (*t - dt).max(0.0); }
        if self.rise != 0.0 {
            self.lift += self.rise * dt;
            self.rise -= self.pull * dt;
            if self.lift <= 0.0 && self.rise < 0.0 {
                self.landed = -self.rise;
                (self.lift, self.rise) = (0.0, 0.0);
                self.crouch = if moving { 0.05 } else { 0.05 + self.landed * 0.007 };
                self.nudge(-self.landed * 0.75);
            }
        }
        if dt > 0.0 { self.pace = lerp(self.pace, went / dt, (dt * 14.0).min(1.0)); }
        let (running, beat) = (self.pace > 5.3, |s: f32| (s * 8.0) as u8 % 8);
        let was = beat(self.stride);
        // feet keep up with the ground: a stride is a length, not a time
        self.stride = if moving { (self.stride + went / if running { 2.5 } else { 1.7 }).fract() } else { 0.1 };
        let n = beat(self.stride);
        self.step |= moving && self.rise == 0.0 && (was ^ n) & 4 != 0;
        self.pose = if self.rise > 1.0 { Pose::Rise } else if self.rise != 0.0 { Pose::Fall }
            else if self.skid > 0.0 { Pose::Skid }
            else if self.crouch > 0.0 { Pose::Crouch }
            else if moving { if running { Pose::Run(n) } else { Pose::Walk(n) } }
            else if !self.pose.passing() { self.pose }
            else if self.wave > 0.0 { Pose::Wave((self.wave * 7.0) as u8 % 2) }
            else if self.clock % 3.7 < 0.13 { Pose::Blink } else { Pose::Stand };
    }
    pub fn look(&mut self, dx: f32, dz: f32) {
        if dx.abs() > dz.abs() * 1.05 { self.facing = if dx < 0.0 { Facing::Left } else { Facing::Right }; }
        else if dx != 0.0 || dz != 0.0 { self.facing = if dz < 0.0 { Facing::Up } else { Facing::Down }; }
    }
    /// Times their usual height: speed stretches them, landing squashes them, and standing still they breathe.
    pub fn height(&self) -> f32 { 1.0 + self.squash + self.rise.abs() * 0.011 + if self.pose == Pose::Stand { (self.clock * 2.6).sin() * 0.014 } else { 0.0 } }
    fn draw(&self, sprites: &mut Sprites, solid: &mut Mesh, soft: &mut Mesh) {
        if !self.shown { return; }
        let f = if self.facing == Facing::Right { Facing::Left } else { self.facing };
        let (x, y) = sprites.person(self.who, f, self.pose);
        let mut uv = uv_of(x, y, FRAME_W, FRAME_H);
        if self.facing == Facing::Right { uv.swap(0, 2); }
        let s = self.scale * PX;
        let tall = self.height();
        card(solid, self.at + v3(0.0, self.lift - 0.06, 0.0), FRAME_W as f32 * s * (1.7 - tall * 0.7), FRAME_H as f32 * s * tall, uv, 0.3, self.flash, self.tilt, self.lean);
        shadow(soft, self.at, 0.55 * self.scale / (1.0 + self.lift * 0.45));
    }
}
#[allow(clippy::too_many_arguments)]
fn card(m: &mut Mesh, at: V3, w: f32, h: f32, uv: [f32; 4], own: f32, flash: Option<(u32, f32)>, tilt: f32, lean: f32) {
    let c = flash.map_or([255, 255, 255, 0], |(rgb, k)| { let c = hex(rgb); [c[0], c[1], c[2], (k * 64.0).clamp(0.0, 255.0) as u8] });
    let f = Pose3 { at, ..Pose3::rot_z(tilt) };
    let p = [v3(-w / 2.0, 0.0, 0.0), v3(w / 2.0, 0.0, 0.0), v3(w / 2.0 + lean * h, h, 0.0), v3(-w / 2.0 + lean * h, h, 0.0)].map(|q| f.point(q));
    m.corners(p, uv, c, [SPRITE, 0, (own * 255.0) as u8, 0], CARD);
}
pub fn shadow(soft: &mut Mesh, at: V3, r: f32) {
    let (y, d) = (at.y + 0.025, r * 0.55);
    let p = [v3(at.x - r, y, at.z + d), v3(at.x + r, y, at.z + d), v3(at.x + r, y, at.z - d), v3(at.x - r, y, at.z - d)];
    soft.corners(p, [0.0, 0.0, 1.0, 1.0], [30, 46, 62, 120], [1, 0, 0, 0], v3(0.0, 1.0, 0.0));
}

/// A flip-book card.
#[derive(Clone)]
pub struct Monster { pub at: V3, pub scale: f32, pub shown: bool, pub flash: Option<(u32, f32)>, pub tilt: f32, pub rate: f32, /** Width and height, for squashing. */ pub stretch: (f32, f32), frames: [[f32; 4]; 2], size: (f32, f32), clock: f32 }
impl Monster {
    pub fn creep(s: &mut Sprites, at: V3, scale: f32) -> Self {
        Self::new([s.other("creep0", || cast::scope_creep(0)), s.other("creep1", || cast::scope_creep(1))], (112.0, 96.0), at, scale)
    }
    pub fn bug(s: &mut Sprites, at: V3, scale: f32) -> Self {
        Self::new([s.other("bug0", || cast::bug(0)), s.other("bug1", || cast::bug(1))], (56.0, 36.0), at, scale)
    }
    fn new(frames: [[f32; 4]; 2], size: (f32, f32), at: V3, scale: f32) -> Self {
        Self { at, scale, shown: true, flash: None, tilt: 0.0, rate: 1.6, stretch: (1.0, 1.0), frames, size, clock: 0.0 }
    }
    pub fn update(&mut self, dt: f32) { self.clock += dt * self.rate; }
    fn draw(&self, solid: &mut Mesh, soft: &mut Mesh) {
        if !self.shown { return; }
        let k = self.scale * PX;
        card(solid, self.at, self.size.0 * k * self.stretch.0, self.size.1 * k * self.stretch.1, self.frames[self.clock as usize % 2], 0.42, self.flash, self.tilt, 0.0);
        shadow(soft, self.at, self.size.0 * k * 0.42);
    }
}

/// A piece that moves by itself. Shapes built with its number follow it.
#[derive(Clone, Copy)]
pub struct Part {
    pub at: Pose3,
    pub shown: bool,
    /// Glow in this colour, whatever it was painted: linear colour times brightness.
    pub tint: Option<V3>,
}
#[derive(Clone, Copy)]
pub struct Light { pub at: V3, pub color: V3, pub power: f32, pub reach: f32 }
#[derive(Clone, Copy)]
pub struct Glow { pub at: V3, pub size: f32, pub rgb: u32, pub strength: f32 }
#[derive(Clone, Copy)]
pub enum Axis { X, Y, Z }
#[derive(Clone, Copy)]
pub struct Spin { pub part: u8, pub axis: Axis, pub speed: f32 }

#[derive(Clone, Copy)]
pub struct Mood { pub sky: V3, pub ground: V3, pub sun: V3, pub fog: V3, pub near: f32, pub far: f32, pub sun_at: V3, pub focus: V3, pub span: (f32, f32), pub lit: f32 }

/// A card of lettering from the words sheet.
#[derive(Clone, Copy)]
pub struct Word {
    pub at: V3, pub size: (f32, f32), pub uv: [f32; 4], pub shown: bool, pub scale: f32, pub turn: f32,
    /// Turns to the viewer and is never hidden, like the signs over the stalls.
    pub sign: bool,
}

/// A puff of dust, or a ring spreading on water, for as long as `life`.
#[derive(Clone, Copy)]
struct Puff { at: V3, v: V3, t: f32, life: f32, size: f32, rgb: u32, ring: bool }

/// A gull with a place of its own. Startled, it flies a wide loop and comes back.
pub struct Bird { home: V3, at: V3, clock: f32, /** Seconds into a flight; below 0 it has yet to react. */ away: Option<f32>, /** -1 to the left, 1 to the right. */ way: f32, left: bool }
impl Bird {
    pub fn new(x: f32, y: f32, z: f32) -> Bird { Bird { home: v3(x, y, z), at: v3(x, y, z), clock: (x * 3.1 + z).abs(), away: None, way: 0.0, left: x > 0.0 } }
    pub fn startle(&mut self, from: V3, near: f32) {
        let (d, wait) = (self.at - from, (self.clock * 7.0).fract() * 0.16);
        if self.away.is_none() && d.x.hypot(d.z) < near { self.away = Some(-wait); self.way = if d.x < 0.0 { -1.0 } else { 1.0 }; }
    }
    fn update(&mut self, dt: f32) {
        self.clock += dt;
        let Some(t) = self.away else { return };
        let t = t + dt;
        let u = t / 9.0;
        if u >= 1.0 { (self.away, self.at) = (None, self.home); return; }
        self.away = Some(t);
        if u <= 0.0 { return; }
        // off to the side and away over the roofs, then round and back
        let ((side, deep), out) = ((0.35 + u * 2.8).sin_cos(), (u * PI).sin());
        let at = self.home + v3(deep * self.way * 15.0 * out, out.powf(0.75) * 8.0, side * -14.0 * out);
        self.left = at.x < self.at.x;
        self.at = at;
    }
    fn draw(&self, sprites: &mut Sprites, solid: &mut Mesh, soft: &mut Mesh) {
        const FRAMES: [&str; 5] = ["gull0", "gull1", "gull2", "gull3", "gull4"];
        let n = match self.away {
            Some(t) if t > 0.0 => if (1.8..7.0).contains(&t) && self.clock % 2.0 > 0.7 { 3 } else { [2, 3, 4, 3][(self.clock * 15.0) as usize % 4] },
            _ => (self.clock % 2.3 > 1.8 && self.clock * 9.0 % 2.0 > 0.7) as usize,
        };
        let mut uv = sprites.other(FRAMES[n], || cast::gull(n));
        if !self.left { uv.swap(0, 2); }
        card(solid, self.at - v3(0.0, 0.05, 0.0), 20.0 * PX * 0.8, 16.0 * PX * 0.8, uv, 0.3, None, 0.0, 0.0);
        if self.away.is_none() { shadow(soft, self.at, 0.26); }
    }
}

/// A spark of lamplight hanging where only a jump can reach.
pub struct Mote { pub at: V3, /** Seconds until it's back. */ pub gone: f32 }

/// A small square of light in flight.
#[derive(Clone, Copy)]
struct Spark { p: V3, v: V3, t: f32, life: f32, size: f32, fall: f32, floor: f32, rgb: u32 }

pub struct Scene {
    pub solid: Mesh,
    pub soft: Mesh,
    /// The meshes have changed and need sending to the graphics card.
    pub stale: bool,
    pub parts: Vec<Part>,
    pub spins: Vec<Spin>,
    pub actors: Vec<Actor>,
    pub monsters: Vec<Monster>,
    pub lights: Vec<Light>,
    pub glows: Vec<Glow>,
    pub words: Vec<Word>,
    /// The visitor, who moves from scene to scene.
    pub guest: Option<Actor>,
    pub mood: Mood,
    pub time: f32,
    pub birds: Vec<Bird>,
    pub motes: Vec<Mote>,
    puffs: Vec<Puff>,
    sparks: Vec<Spark>,
    dice: crate::pixels::Rng,
}
impl Scene {
    pub fn new(mood: Mood) -> Self {
        let still = Part { at: Pose3::ID, shown: true, tint: None };
        Self { solid: Mesh::default(), soft: Mesh::default(), stale: true, parts: vec![still], spins: vec![], actors: vec![], monsters: vec![], lights: vec![], glows: vec![], words: vec![], guest: None, mood, time: 0.0, birds: vec![], motes: vec![], puffs: vec![], sparks: vec![], dice: crate::pixels::Rng(5) }
    }
    /// Shapes that move together, around their own origin.
    pub fn part(&mut self, at: Pose3, build: impl FnOnce(&mut Mesh)) -> usize {
        assert!(self.parts.len() < MAX_PARTS);
        self.parts.push(Part { at, shown: true, tint: None });
        let n = self.parts.len() - 1;
        self.solid.part = n as u8;
        build(&mut self.solid);
        self.solid.part = 0;
        n
    }
    /// Call once everything that stays is built.
    pub fn near_first(&mut self) { self.solid.near_first(|i| self.parts[i].at); }
    pub fn actor(&mut self, a: Actor) -> usize { self.actors.push(a); self.actors.len() - 1 }
    pub fn burst(&mut self, at: V3, colors: &[u32], n: usize, speed: f32, fall: f32, size: f32, floor: f32) {
        let r = &mut self.dice;
        for i in 0..n.min(260) {
            let v = v3(r.both(), r.next() * 1.6 - 0.4, r.both()).unit() * (speed * (0.35 + r.next() * 0.65));
            self.sparks.push(Spark { p: at, v, t: 0.0, life: 0.45 + r.next() * 0.5, size: size * (0.5 + r.next()), fall, floor, rgb: colors[i % colors.len()] });
        }
    }
    /// Dust kicked up at someone's feet, drifting off as `v` and a little every which way.
    pub fn puff(&mut self, at: V3, v: V3, size: f32, rgb: u32) {
        let r = &mut self.dice;
        let v = v + v3(r.both() * 0.3, 0.25 + r.next() * 0.35, r.both() * 0.2);
        self.puffs.push(Puff { at, v, t: 0.0, life: 0.34 + r.next() * 0.2, size: size * (0.8 + r.next() * 0.4), rgb, ring: false });
    }
    pub fn ripple(&mut self, at: V3, size: f32) { self.puffs.push(Puff { at, v: V3::default(), t: 0.0, life: 0.8, size, rgb: 0xc8fff4, ring: true }); }
    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        for b in &mut self.birds { b.update(dt); }
        for m in &mut self.motes { m.gone -= dt; }
        self.puffs.retain_mut(|p| {
            p.t += dt;
            p.at = p.at + p.v * dt;
            p.v = p.v * (1.0 - dt * 5.0).max(0.0);
            p.t < p.life
        });
        for s in &self.spins {
            let p = &mut self.parts[s.part as usize].at;
            let a = s.speed * dt;
            let turn = match s.axis { Axis::X => Pose3::rot_x(a), Axis::Y => Pose3::rot_y(a), Axis::Z => Pose3::rot_z(a) };
            *p = p.then(turn);
        }
        for m in &mut self.monsters { m.update(dt); }
        self.sparks.retain_mut(|b| {
            b.t += dt;
            b.v.y -= b.fall * dt;
            b.p = b.p + b.v * dt;
            if b.p.y < b.floor + 0.05 && b.fall > 0.0 { b.p.y = b.floor + 0.05; b.v.y *= -0.35; }
            b.t < b.life
        });
    }
    /// Everything that changes from frame to frame. `right` and `up` are the camera's.
    pub fn moving(&self, sprites: &mut Sprites, right: V3, up: V3, solid: &mut Mesh, soft: &mut Mesh) {
        for w in self.words.iter().filter(|w| w.shown && !w.sign) {
            let (sin, cos) = w.turn.sin_cos();
            word(soft, w, v3(cos, 0.0, -sin), v3(0.0, 1.0, 0.0));
        }
        for a in self.actors.iter().chain(&self.guest) { a.draw(sprites, solid, soft); }
        for m in &self.monsters { m.draw(solid, soft); }
        for b in &self.birds { b.draw(sprites, solid, soft); }
        for m in self.motes.iter().filter(|m| m.gone < 0.0) {
            let (grown, t) = (smooth(-m.gone * 2.0), self.time + m.at.x);
            let at = m.at + v3(0.0, (t * 2.1).sin() * 0.07, 0.0);
            for (size, c) in [(0.14, [255, 186, 84, 105]), (0.07, [255, 240, 200, 130])] {
                let (r, u) = (right * (size * grown * (0.35 + 0.65 * (t * 1.7).cos().abs())), up * (size * 1.5 * grown));
                solid.corners([at - u, at + r, at + u, at - r], [0.0; 4], c, [PLAIN, 0, 0, 0], up);
            }
            billboard(soft, at, right, up, 1.1, 1.1, 0xffa94a, 1.0, 0.3 * grown, 0);
        }
        for p in &self.puffs {
            let k = p.t / p.life;
            if p.ring {
                let (uv, r, c) = (sprites.other("ripple", cast::ripple), p.size * (0.25 + k * 0.75), hex(p.rgb));
                solid.corners([(-r, r), (r, r), (r, -r), (-r, -r)].map(|(x, z)| p.at + v3(x, 0.0, z * 0.8)), uv, [c[0], c[1], c[2], 0], [SPRITE, 0, (220.0 * (1.0 - k)) as u8, 0], v3(0.0, 1.0, 0.0));
                continue;
            }
            let n = (k * 4.0) as usize;
            let uv = sprites.other(["puff0", "puff1", "puff2", "puff3"][n.min(3)], || cast::puff(n));
            solid.card(p.at, p.size, p.size * 0.875, uv, hex(p.rgb), 60, CARD, 0);
        }
        for g in &self.glows { billboard(soft, g.at, right, up, g.size, g.size, g.rgb, 1.0, g.strength, 0); }
        for b in &self.sparks {
            let s = b.size * (1.0 - (b.t / b.life).powi(2)) * 0.5;
            let (r, u, c) = (right * s, up * s, hex(b.rgb));
            solid.corners([b.p - r - u, b.p + r - u, b.p + r + u, b.p - r + u], [0.0; 4], [c[0], c[1], c[2], 122], [PLAIN, 0, 0, 0], up);
        }
    }
    /// Signs go over everything else.
    pub fn signs(&self, right: V3, up: V3, soft: &mut Mesh) {
        for w in self.words.iter().filter(|w| w.shown && w.sign) { word(soft, w, right, up); }
    }
}
fn word(soft: &mut Mesh, w: &Word, right: V3, up: V3) {
    let (r, u) = (right * (w.size.0 * w.scale / 2.0), up * (w.size.1 * w.scale / 2.0));
    soft.corners([w.at - r - u, w.at + r - u, w.at + r + u, w.at - r + u], w.uv, [255; 4], [2, 0, 0, w.sign as u8], up);
}
/// A soft square facing the viewer. Kinds are listed in `soft_fs`.
#[allow(clippy::too_many_arguments)]
pub fn billboard(soft: &mut Mesh, at: V3, right: V3, up: V3, w: f32, h: f32, rgb: u32, alpha: f32, power: f32, kind: u8) {
    let (r, u, c) = (right * (w / 2.0), up * (h / 2.0), hex(rgb));
    soft.corners([at - r - u, at + r - u, at + r + u, at - r + u], [0.0, 0.0, 1.0, 1.0], [c[0], c[1], c[2], (alpha * 255.0) as u8], [kind, 0, (power * 64.0).min(255.0) as u8, 0], up);
}

/// Painted clumps of leaves in a round crown, `low` coloured underneath and `high` where the light lands.
pub struct Crown { pub at: V3, pub r: f32, pub n: usize, pub low: u32, pub high: u32, pub scale: f32 }
pub fn leaves(m: &mut Mesh, s: &mut Sprites, r: &mut crate::pixels::Rng, crowns: &[Crown]) {
    let uv = s.other("leaf", tiles::leaf_clump);
    let mut clumps = vec![];
    for c in crowns {
        for _ in 0..c.n {
            let v = v3(r.both(), r.both(), r.both()).unit() * (c.r * (0.55 + r.next() * 0.45));
            let at = c.at + v3(v.x * 1.25, v.y * 0.72, v.z * 0.8);
            let size = (1.5 + r.next() * 0.9) * c.scale;
            let high = ((v.y / c.r) * 0.6 + 0.45 + (r.next() - 0.5) * 0.3).clamp(0.0, 1.0);
            clumps.push((at, size, crate::pixels::mix(hex(c.low), hex(c.high), high), 1 + (r.next() * 200.0) as u8));
        }
    }
    clumps.sort_by(|a, b| b.0.z.total_cmp(&a.0.z));
    for (at, size, rgb, sway) in clumps { m.card(at - v3(0.0, size / 2.0, 0.0), size, size, uv, rgb, 0, v3(0.0, 0.75, 0.66), sway); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Where two surfaces lie in one plane, the later one shows. Looks at the whole town from in front and above,
    /// before and after it is put in order: nothing may be lost, and no patch may show another paint.
    #[test]
    fn near_first_loses_nothing_and_swaps_no_paint() {
        let mut sc = crate::town::Town::build(&mut Sprites::default(), true).scene;
        let was = sc.solid.v.clone();
        for (i, v) in sc.solid.v.iter_mut().enumerate() { v.color = (i as u32).to_le_bytes(); } // remember who is who
        sc.near_first();
        let order: Vec<usize> = sc.solid.v.chunks(3).map(|t| {
            let [a, b, c] = [0, 1, 2].map(|k| u32::from_le_bytes(t[k].color) as usize);
            assert!(a % 3 == 0 && b == a + 1 && c == a + 2);
            a / 3
        }).collect();
        let mut all = order.clone();
        all.sort();
        assert!(all.into_iter().eq(0..was.len() / 3));

        const W: usize = 1800;
        const H: usize = 700;
        // across, up and toward the viewer, in pixels. Painted cards have holes, so they are left out.
        let seen = |v: &crate::mesh::Vertex| v3(v.at[0] * 25.0 + 900.3, v.at[1] * 22.0 - v.at[2] * 11.0 + 130.3, v.at[2] + v.at[1] * 0.5);
        let each = |t: usize, f: &mut dyn FnMut(usize, f32)| {
            let c = &was[t * 3..t * 3 + 3];
            if c[0].extra[0] == crate::mesh::SPRITE || c[0].extra[1] > 0 { return; }
            let [a, b, c] = [seen(&c[0]), seen(&c[1]), seen(&c[2])];
            let side = |p: V3, q: V3, x: f32, y: f32| (q.x - p.x) * (y - p.y) - (q.y - p.y) * (x - p.x);
            let area = side(a, b, c.x, c.y);
            if area.abs() < 1e-3 { return; }
            let span = |k: [f32; 3], most: usize| (k[0].min(k[1]).min(k[2]).max(0.0) as usize)..(k[0].max(k[1]).max(k[2]).max(0.0) as usize + 1).min(most);
            for y in span([a.y, b.y, c.y], H) { for x in span([a.x, b.x, c.x], W) {
                let (px, py) = (x as f32, y as f32);
                let (i, j, k) = (side(b, c, px, py) / area, side(c, a, px, py) / area, side(a, b, px, py) / area);
                if i >= 0.0 && j >= 0.0 && k >= 0.0 { f(y * W + x, a.z * i + b.z * j + c.z * k); }
            } }
        };
        let mut front = vec![f32::MIN; W * H];
        for t in 0..order.len() { each(t, &mut |at, z| front[at] = front[at].max(z)); }
        let show = |order: &mut dyn Iterator<Item = usize>| {
            let mut top = vec![usize::MAX; W * H];
            for t in order { each(t, &mut |at, z| if z > front[at] - 1e-3 { top[at] = t; }); }
            top
        };
        let (a, b) = (show(&mut (0..order.len())), show(&mut order.iter().copied()));
        assert!(a.iter().filter(|t| **t != usize::MAX).count() > W * H / 3);
        let new = |at: usize| a[at] != b[at] && {
            let (s, t) = (&was[a[at] * 3], &was[b[at] * 3]);
            s.normal == t.normal && (s.extra, s.color) != (t.extra, t.color)
        };
        // a patch, not the hairline where two walls meet
        for at in W..W * H - W {
            assert!(![at, at - 1, at + 1, at - W, at + W].into_iter().all(new), "two paints share a plane near {:?} and now the other one shows. Lift one by a hair.", was[a[at] * 3].at);
        }
    }
    #[test]
    fn the_sheet_never_runs_out_of_room() {
        let mut s = Sprites::default();
        crate::town::Town::build(&mut s, true);
        for i in 0..2 { s.other(["bug0", "bug1"][i], || cast::bug(i)); }
        for i in 0..5 { s.other(["gull0", "gull1", "gull2", "gull3", "gull4"][i], || cast::gull(i)); }
        for i in 0..4 { s.other(["puff0", "puff1", "puff2", "puff3"][i], || cast::puff(i)); }
        s.other("ripple", cast::ripple);
        assert!(OTHERS + s.shelves[1].1 + s.shelves[1].2 <= SPRITES_H, "{:?}", s.shelves);
        for who in Who::ALL { for f in [Facing::Down, Facing::Up, Facing::Left] { for n in 0..8 { for p in [Pose::Walk(n), Pose::Run(n)] {
            let (x, y) = s.person(who, f, p);
            assert!(x + FRAME_W <= SPRITES_W && y + FRAME_H <= OTHERS);
        } } } }
    }
    /// Send as the game does, a few people at a time, through more than one clear-out. The graphics card must
    /// end up holding what a new one would be given after the first is lost.
    #[test]
    fn a_new_card_gets_what_the_old_one_had() {
        let paint = |s: &mut Sprites, card: &mut Vec<u8>| s.send(|y, h, px| {
            let at = (y * SPRITES_W as u32 * 4) as usize;
            assert_eq!(px.len(), (h * SPRITES_W as u32 * 4) as usize);
            card[at..at + px.len()].copy_from_slice(px);
        });
        let blank = || vec![0; (SPRITES_W * SPRITES_H * 4) as usize];
        let (mut s, mut old, mut wiped) = (Sprites::default(), blank(), 0);
        crate::town::Town::build(&mut s, true);
        for who in Who::ALL { for f in [Facing::Down, Facing::Up, Facing::Left] { for n in 0..16 {
            let pose = if n < 8 { Pose::Run(n) } else { Pose::Walk(n - 8) };
            let had = s.people.len();
            let (x, y) = s.person(who, f, pose);
            wiped += (s.people.len() < had) as usize;
            if n % 3 == 0 {
                paint(&mut s, &mut old);
                let (g, x, y) = (cast::frame(who, f, pose), x as usize, y as usize);
                for row in 0..g.h as usize { let (at, w) = (((y + row) * SPRITES_W as usize + x) * 4, g.w as usize * 4); assert!(old[at..at + w] == g.data[row * w..(row + 1) * w]); }
            }
        } } }
        assert!(wiped > 0);
        paint(&mut s, &mut old);
        let mut new = blank();
        s.resend();
        paint(&mut s, &mut new);
        assert!(old == new);
    }
}
