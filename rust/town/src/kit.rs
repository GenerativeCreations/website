//! Everything needed to build one project's place: floor, props, people, light and things to do.
//! `build` runs once with `&mut Kit`; what happens afterwards goes through the functions at the end.
use crate::cast::{Facing, Who};
use crate::content::{Project, project};
use crate::game::{self, Spot, g, here};
use crate::map::*;
use crate::math::*;
use crate::mesh::*;
use crate::pixels::Rng;
use crate::places::Place;
use crate::run::{Task, tween};
use crate::scene::*;
use crate::signs::{self, Line};
use crate::sound::Sfx;
use crate::town::{island, lamp_post};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

pub struct Feel { pub sky: u32, pub ground: u32, pub ambient: f32, pub key: u32, pub power: f32, pub fog: u32 }
pub const FEEL: Feel = Feel { sky: 0xa9bcd8, ground: 0x5a4650, ambient: 1.5, key: 0xffcf9e, power: 1.5, fog: 0x6d6a80 };

struct Step { x: f32, z: f32, r: f32, on: bool, then: Rc<dyn Fn()> }
type Tick = Box<dyn FnMut(f32)>;

pub struct Kit {
    pub scene: RefCell<Scene>, pub ground: Ground, pub spots: RefCell<Vec<Rc<Spot>>>, pub goal: RefCell<String>,
    pub project: &'static Project, pub start: f32,
    ticks: RefCell<Vec<Tick>>, steps: RefCell<Vec<Step>>, lamps: usize, crowns: Vec<Crown>,
}

pub fn task(f: impl Future<Output = ()> + 'static) -> Task { Box::pin(f) }

impl Kit {
    pub fn build(p: &'static Place) -> Kit {
        let f = &p.feel;
        let mut sc = Scene::new(Mood {
            sky: linear(f.sky) * f.ambient, ground: linear(f.ground) * f.ambient, sun: linear(f.key) * f.power, fog: linear(f.fog),
            near: 26.0, far: 150.0, sun_at: v3(9.0, 16.0, 10.0).unit(), focus: V3::default(), span: (11.0, 10.0), lit: 0.0,
        });
        let mut r = Rng(p.slug.len() as u32 * 97 + p.slug.as_bytes()[0] as u32);
        for i in 0..3 {
            let (x, y, z, s) = (-60.0 + i as f32 * 55.0 + r.next() * 25.0, 6.0 + r.next() * 8.0, -90.0 - r.next() * 25.0, 5.0 + r.next() * 4.0);
            island(&mut sc.solid, &mut r, x, y, z, s);
        }
        let mut k = Kit { scene: RefCell::new(sc), ground: Ground::default(), spots: RefCell::default(), goal: RefCell::default(), project: project(p.slug), start: 5.6, ticks: RefCell::default(), steps: RefCell::default(), lamps: 0, crowns: vec![] };
        (p.build)(&mut k);
        let sc = k.scene.get_mut();
        leaves(&mut sc.solid, &mut g().stage.borrow_mut().sprites, &mut Rng(19), &k.crowns);
        k
    }
    pub fn sc(&mut self) -> &mut Scene { self.scene.get_mut() }
    pub fn m(&mut self) -> &mut Mesh { &mut self.scene.get_mut().solid }
    pub fn cube(&mut self, s: Surf, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) { self.m().cube(s, x, y, z, w, h, d) }
    pub fn boxy(&mut self, s: Surf, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, turn: f32) { self.m().boxy(s, x, y, z, w, h, d, turn) }
    pub fn cyl(&mut self, s: Surf, x: f32, y: f32, z: f32, r0: f32, r1: f32, h: f32, sides: usize) { self.m().cyl(s, x, y, z, r0, r1, h, sides) }
    pub fn canopy(&mut self, x: f32, y: f32, z: f32, r: f32, n: usize, low: u32, high: u32, scale: f32) { self.crowns.push(Crown { at: v3(x, y, z), r, n, low, high, scale }) }

    /// Solid floor you can walk on, level at `y` or rising to `to`.
    pub fn floor(&mut self, s: Surf, on: Rect, y: f32, thick: f32) { self.ramp(s, Floor::flat(on, y), thick) }
    pub fn ramp(&mut self, s: Surf, f: Floor, thick: f32) {
        self.ground.floors.push(f);
        let r = f.on;
        let c = |i: usize| { let (x, z) = (if i & 1 == 0 { r.x0 } else { r.x1 }, if i & 4 == 0 { r.z0 } else { r.z1 }); v3(x, f.height(x, z) - if i & 2 == 0 { thick } else { 0.0 }, z) };
        for q in [[4, 5, 7, 6], [1, 0, 2, 3], [5, 1, 3, 7], [0, 4, 6, 2], [6, 7, 3, 2], [0, 1, 5, 4]] { self.m().quad(s, q.map(c)); }
    }
    /// A stone deck with a pale trim, and the gangway you arrive on.
    pub fn platform(&mut self, s: Surf, x: f32, z0: f32, z1: f32) {
        self.floor(s, rect(-x, x, z0, z1), 0.0, 0.4);
        let (mid, d) = ((z0 + z1) / 2.0, z1 - z0);
        self.cube(ASHLAR, 0.0, -3.4, mid, x * 2.0 - 0.5, 3.02, d - 0.5);
        self.cube(PALE, 0.0, -0.3, z0 + 0.1, x * 2.0, 0.34, 0.36);
        for s in [-1.0, 1.0] {
            self.cube(PALE, s * (x - 0.1), -0.3, mid, 0.36, 0.34, d + 0.2);
            self.cube(PALE, s * (x + 1.0) / 2.0, -0.3, z1 - 0.1, x - 1.0, 0.34, 0.36);
        }
        self.gangway(z1, x - 1.5);
    }
    pub fn gangway(&mut self, z: f32, x: f32) {
        self.floor(PLANK, rect(-1.0, 1.0, z - 0.05, z + 3.0), 0.0, 0.16);
        for s in [-1.0, 1.0] { for d in [1.0, 2.8] { self.cyl(DARKWOOD, s * 1.02, -3.0, z + d, 0.12, 0.12, 3.5, 6); } }
        self.start = z + 1.3;
        self.spot("exit", 0.0, z + 2.7, 0.8, "Back to town", None, || task(async {}));
        // the project's own sign, off to one side so it hides nothing
        self.cube(DARKWOOD, x, 0.0, z - 0.45, 0.14, 0.8, 0.14);
        self.round(x, z - 0.45, 0.12);
        let p = self.project;
        self.label(p.name, x, 0.95, z - 0.36, 24.0);
        self.spot("sign", x, z - 0.45, 1.1, &format!("Read about {}", p.name), None, move || task(async move { g().ui.menu("roster", p.slug).await }));
    }
    pub fn block(&mut self, x0: f32, x1: f32, z0: f32, z1: f32) { self.ground.blocks.push(rect(x0, x1, z0, z1)); }
    pub fn round(&mut self, x: f32, z: f32, r: f32) { self.ground.rounds.push(Solid { x, z, r }); }

    /// A movable thing with its own origin.
    pub fn prop(&mut self, x: f32, y: f32, z: f32, build: impl FnOnce(&mut Mesh)) -> usize { self.sc().part(Pose3::at(x, y, z), build) }
    pub fn person(&mut self, who: Who, x: f32, z: f32, f: Facing) -> usize { self.small(who, x, z, f, 1.0) }
    pub fn small(&mut self, who: Who, x: f32, z: f32, f: Facing, scale: f32) -> usize {
        let y = self.ground.height(x, z);
        let mut a = Actor::new(who, v3(x, y, z), f);
        a.scale = scale;
        self.sc().actor(a)
    }
    /// Someone you can talk to.
    pub fn meet(&mut self, who: usize, label: &str, reach: f32, hidden: Option<Box<dyn Fn() -> bool>>, run: impl Fn() -> Task + 'static) {
        self.spots.get_mut().push(Rc::new(Spot { who: Some(who), hidden, ..Spot::new("person", 0.0, 0.0, reach, label, run) }));
    }
    pub fn spot(&mut self, id: &'static str, x: f32, z: f32, reach: f32, label: &str, hidden: Option<Box<dyn Fn() -> bool>>, run: impl Fn() -> Task + 'static) {
        self.spots.get_mut().push(Rc::new(Spot { hidden, ..Spot::new(id, x, z, reach, label, run) }));
    }
    /// Runs once each time the visitor walks onto it. Returns its number, for `move_step`.
    pub fn step(&mut self, x: f32, z: f32, r: f32, then: impl Fn() + 'static) -> usize { self.steps.get_mut().push(Step { x, z, r, on: false, then: Rc::new(then) }); self.steps.get_mut().len() - 1 }
    pub fn tick(&mut self, f: impl FnMut(f32) + 'static) { self.ticks.get_mut().push(Box::new(f)); }

    /// A street lamp like the ones in town.
    pub fn post(&mut self, x: f32, z: f32) { lamp_post(self.m(), x, z); self.round(x, z, 0.2); self.lantern(x, 3.0, z + 0.3, 0xffa04d, 14.0, 9.0); }
    pub fn glow(&mut self, x: f32, y: f32, z: f32, rgb: u32, size: f32, strength: f32) -> usize { let s = self.sc(); s.glows.push(Glow { at: v3(x, y, z), size, rgb, strength }); s.glows.len() - 1 }
    /// A real light. They cost every pixel, so phones get two and larger screens four.
    pub fn lamp(&mut self, x: f32, y: f32, z: f32, rgb: u32, power: f32, reach: f32) -> Option<usize> {
        self.lamps += 1;
        if self.lamps > if g().touch { 2 } else { 4 } { return None; }
        let s = self.sc();
        s.lights.push(Light { at: v3(x, y, z), color: linear(rgb), power, reach });
        Some(s.lights.len() - 1)
    }
    /// A light with its own soft glow around it.
    pub fn lantern(&mut self, x: f32, y: f32, z: f32, rgb: u32, power: f32, reach: f32) { self.glow(x, y, z, rgb, 2.6, 0.4); self.lamp(x, y, z, rgb, power, reach); }
    /// What the corner says when you arrive.
    pub fn aim(&mut self, t: impl Into<String>) { *self.goal.get_mut() = t.into(); }
    /// Words on paper.
    pub fn label(&mut self, t: &str, x: f32, y: f32, z: f32, size: f32) -> usize { let w = signs::label(&mut g().stage.borrow_mut(), t, v3(x, y, z), size, None); self.word(w) }
    /// Words by themselves.
    pub fn bare(&mut self, t: &str, x: f32, y: f32, z: f32, size: f32, ink: &str) -> usize { let w = signs::label(&mut g().stage.borrow_mut(), t, v3(x, y, z), size, Some(ink)); self.word(w) }
    fn word(&mut self, w: Word) -> usize { let s = self.sc(); s.words.push(w); s.words.len() - 1 }
    /// A surface you can keep redrawing, in world units.
    pub fn screen(&mut self, x: f32, y: f32, z: f32, size: (f32, f32), paper: &str, lines: &[Line]) -> usize { self.screen_with(x, y, z, size, paper, lines, None) }
    #[allow(clippy::too_many_arguments)]
    pub fn screen_with(&mut self, x: f32, y: f32, z: f32, size: (f32, f32), paper: &str, lines: &[Line], bar: Option<(f32, &str)>) -> usize {
        let uv = signs::screen(&mut g().stage.borrow_mut(), size, None, paper, lines, bar);
        self.word(signs::screen_word(v3(x, y, z), size, uv))
    }
    /// A cable or strip on the floor that lights up. See `light_strip`.
    pub fn strip(&mut self, x0: f32, z0: f32, x1: f32, z1: f32) -> usize {
        let p = self.prop((x0 + x1) / 2.0, 0.01, (z0 + z1) / 2.0, |m| m.cube(paint(0xffffff), 0.0, 0.0, 0.0, (x1 - x0).abs() + 0.14, 0.06, (z1 - z0).abs() + 0.14));
        self.sc().parts[p].tint = Some(linear(0x22323d));
        p
    }

    // ---------------------------------------------------------------- while visiting
    pub fn update(&self, dt: f32, walking: bool) {
        let p = game::hero(|h| h.at);
        {
            let mut s = self.scene.borrow_mut();
            s.update(dt);
            for a in &mut s.actors { let going = a.going; a.update(dt, going); }
            s.mood.focus = v3(p.x * 0.5, p.y, p.z * 0.5);
        }
        let mut ticks = self.ticks.take();
        for t in &mut ticks { t(dt); }
        ticks.append(&mut self.ticks.borrow_mut());
        *self.ticks.borrow_mut() = ticks;
        if !walking { return; }
        let due: Vec<_> = self.steps.borrow_mut().iter_mut().filter_map(|s| { let was = s.on; s.on = (s.x - p.x).hypot(s.z - p.z) < s.r; (s.on && !was).then(|| s.then.clone()) }).collect();
        for f in due { f(); }
    }
    pub fn move_step(&self, i: usize, x: f32, z: f32) { let s = &mut self.steps.borrow_mut()[i]; (s.x, s.z) = (x, z); }
    /// Start something that keeps going.
    pub fn keep(&self, f: impl FnMut(f32) + 'static) { self.ticks.borrow_mut().push(Box::new(f)); }
}

// ---------------------------------------------------------------- what the scripts use
/// The place being visited. Scripts here stop when the visitor leaves, so there always is one.
pub fn k() -> Rc<Kit> { here().expect("in a place") }
/// The visitor, wherever a person's number is asked for.
pub const HERO: usize = usize::MAX;
pub fn who<R>(i: usize, f: impl FnOnce(&mut Actor) -> R) -> R { if i == HERO { game::hero(f) } else { f(&mut k().scene.borrow_mut().actors[i]) } }
pub fn part<R>(i: usize, f: impl FnOnce(&mut Part) -> R) -> R { f(&mut k().scene.borrow_mut().parts[i]) }
pub fn word<R>(i: usize, f: impl FnOnce(&mut Word) -> R) -> R { f(&mut k().scene.borrow_mut().words[i]) }
pub fn shine(i: usize, v: f32) { k().scene.borrow_mut().glows[i].strength = v; }
pub fn light(i: Option<usize>, v: f32) { if let Some(i) = i { k().scene.borrow_mut().lights[i].power = v; } }
pub fn light_strip(i: usize, rgb: u32, on: f32) { part(i, |p| p.tint = Some(linear(0x22323d).lerp(linear(rgb) * 1.7, on))); }
pub fn sfx(s: Sfx) { g().sound.sfx(s) }
pub fn chime(n: usize) { g().sound.chime(n) }
/// Change what the corner says.
pub fn aim(t: impl Into<String>) { *k().goal.borrow_mut() = t.into(); game::refresh_goal(); }
pub fn cheer(x: f32, y: f32, z: f32, colors: &[u32], n: usize) {
    let n = if g().ui.still.get() { n.min(8) } else { n };
    let k = k();
    let floor = k.ground.height(x, z);
    k.scene.borrow_mut().burst(v3(x, y, z), colors, n, 4.0, 5.0, 0.13, floor);
}
pub const GOLD: [u32; 3] = [0xffcb6b, 0xfff1c4, 0x6fe0cf];
pub fn draw_screen(i: usize, paper: &str, lines: &[Line], bar: Option<(f32, &str)>) {
    let (size, uv) = word(i, |w| (w.size, w.uv));
    signs::screen(&mut g().stage.borrow_mut(), size, Some(uv), paper, lines, bar);
}
/// Put different words on a label.
pub fn relabel(i: usize, t: &str, size: f32) {
    let new = signs::label(&mut g().stage.borrow_mut(), t, word(i, |w| w.at), size, None);
    word(i, |w| *w = new);
}
/// A label that wasn't there from the start.
pub fn add_label(t: &str, at: V3, size: f32) -> usize {
    let w = signs::label(&mut g().stage.borrow_mut(), t, at, size, None);
    let k = k();
    let s = &mut *k.scene.borrow_mut();
    s.words.push(w);
    s.words.len() - 1
}
/// A colour that shines by itself.
pub fn glow_paint(rgb: u32, power: f32) -> Surf { crate::mesh::glow(rgb, (power * 64.0) as u8) }
pub fn dice() -> f32 { js_sys::Math::random() as f32 }

/// Who is speaking, and at what pitch.
#[derive(Clone, Copy)]
pub struct Voice(pub Option<Who>, pub &'static str, pub f32);
pub async fn say(v: Voice, text: &str, choices: &[&str]) -> usize {
    g().ui.voice.set(v.2);
    let r = game::talk(v.0, v.1, text, choices).await;
    g().ui.voice.set(780.0);
    r
}
/// Last word: mark the place finished and offer the real thing.
pub async fn wrap(v: Voice, line: &str) {
    let p = k().project;
    game::finish(p.slug);
    aim("");
    if say(v, line, &[&format!("Read about {}", p.name), "Look around"]).await == 0 { g().ui.menu("roster", p.slug).await; }
}
pub fn place(i: usize, x: f32, z: f32) { let y = k().ground.height(x, z); who(i, |a| a.at = v3(x, y, z)); }
pub fn at(i: usize) -> (f32, f32) { who(i, |a| (a.at.x, a.at.z)) }
/// Walk someone over there, at their own pace, while other things go on.
pub async fn go(i: usize, x: f32, z: f32, speed: f32) {
    let (x0, z0) = at(i);
    let d = (x - x0).hypot(z - z0);
    if d < 0.05 { return; }
    who(i, |a| { a.look(x - x0, z - z0); a.going = true; });
    tween(d / speed, |t| place(i, lerp(x0, x, t), lerp(z0, z, t))).await;
    who(i, |a| { a.going = false; a.update(0.0, false); });
}
/// Walk there by a path that goes around things.
pub async fn travel(i: usize, x: f32, z: f32, speed: f32) {
    let (x0, z0) = at(i);
    let mut path: VecDeque<_> = k().ground.route(x0, z0, x, z, &[]).into();
    while let Some((px, pz)) = path.pop_front() { go(i, px, pz, speed).await; }
}

/// A view of `at` from `dist` away, `up` above and `side` along. `wide` steps back until that much fits.
#[derive(Clone, Copy)]
pub struct Look { pub at: V3, pub dist: f32, pub up: f32, pub secs: f32, pub wide: f32 }
pub const LOOK: Look = Look { at: v3(0.0, 0.0, 0.0), dist: 8.0, up: 2.0, secs: 0.8, wide: 0.0 };
/// Ease the camera there.
pub async fn frame(l: Look) {
    let from = game::view();
    let t = Rc::new(Cell::new(0.0f32));
    let seen = t.clone();
    game::aim_camera(Some(Box::new(move |aspect, fov| {
        // Portrait screens stand further back and look lower, so the words don't cover the scene.
        let tall = aspect < 0.8;
        let back = if l.wide > 0.0 { (l.wide / 2.0 / ((fov.to_radians() / 2.0).tan() * aspect) / l.dist).max(1.0) } else if tall { 1.35 } else { 1.0 };
        let (mut eye, mut at) = (l.at + v3(0.0, l.up, l.dist) * back, l.at);
        if tall { at.y -= l.dist * 0.16; eye.y -= l.dist * 0.06; }
        let e = smooth(seen.get());
        (from.0.lerp(eye, e), from.1.lerp(at, e))
    })));
    tween(l.secs, move |v| t.set(v)).await;
}
pub fn unframe() { game::aim_camera(None); }
/// Cut every light for a moment. `lights_back` undoes it.
pub fn blackout() -> (Vec<Light>, Mood) {
    let k = k();
    let s = &mut *k.scene.borrow_mut();
    let was = (s.lights.clone(), s.mood);
    for l in &mut s.lights { l.power *= 0.06; }
    let m = &mut s.mood;
    (m.sky, m.ground, m.sun) = (m.sky * 0.06, m.ground * 0.06, m.sun * 0.06);
    was
}
pub fn lights_back((lights, mood): (Vec<Light>, Mood)) { let k = k(); let s = &mut *k.scene.borrow_mut(); s.lights = lights; s.mood = Mood { focus: s.mood.focus, ..mood }; }
