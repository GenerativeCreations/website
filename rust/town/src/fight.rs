//! Plays out what the battle rules decide, at the top of the lamp stair, seen side-on like a stage.
mod fx;
use crate::battle::*;
use crate::cast::{self, Facing, Pose, Who};
use crate::game::g;
use crate::kit::dice;
use crate::math::*;
use crate::mesh::*;
use crate::pixels::Rng;
use crate::run::{Task, all, next, spawn_here, wait};
use crate::scene::*;
use crate::sound::{Sfx, Song};
use crate::stage::Stage;
use crate::town::island;
use crate::ui::Hud;
use fx::*;
use std::cell::RefMut;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// Where everyone stands, in the order of `Id`, on wide screens and on tall ones.
const HOME: [[(f32, f32); 6]; 2] = [
    [(1.7, -0.5), (3.35, 0.5), (4.95, 1.5), (-3.5, -0.2), (-0.9, 1.9), (-4.7, 2.4)],
    [(0.85, -1.0), (2.6, 0.2), (1.1, 2.4), (-1.75, -2.2), (-0.9, 1.0), (-2.5, 2.5)],
];
const CREEP: f32 = 0.82;
const GOLD: u32 = 0xffc040;
const FIRE: u32 = 0xff7a1c;
const TEAL: u32 = 0x2fe6c8;
const BLUE: u32 = 0x4a86ff;
const LEAF: u32 = 0x9be04a;
const ROSE: u32 = 0xff5a9c;
const MEND: u32 = 0x7dff9a;
const INK: u32 = 0x8a44ff;
const RED: u32 = 0xff2f3c;
const OOZE: u32 = 0xa8f02c;
const NOTES: [u32; 5] = [0xffd95a, 0xff9d7a, 0x8fe0d0, 0xf7f0d8, 0xa9d2ff];

/// Scope Creep, who is painted here so its shadow can stay on the floor when it leaps.
struct Boss { at: V3, lift: f32, tilt: f32, stretch: (f32, f32), flash: Option<(u32, f32)>, shown: bool, /** How much scope it shows, and is growing into. */ scope: f32, want: u32, art: [[f32; 4]; 2] }
impl Boss {
    fn size(&self, tall: bool) -> f32 { CREEP * PX * (1.0 + self.scope * 0.09) * if tall { 0.84 } else { 1.0 } }
}

pub struct Fight {
    pub scene: Scene, pub battle: Battle, pub hud: Rc<Hud>,
    boss: Boss,
    /// The five extra features: where each is painted, and how far it has popped up.
    perks: [([f32; 4], f32); PERKS],
    acorn: [f32; 4], duck: [f32; 4], agent: [[f32; 4]; 2],
    /// The big NO, a moving part of the scene.
    no: usize,
    fx: Vec<Fx>,
    /// How much of the scene's mesh is the arena itself. Everything after that is this frame's.
    arena: usize,
    mood: Mood,
    /// How far down the house lights are, and are going, and what colour the night behind turns.
    dim: (f32, f32), hue: u32,
    /// Which way the camera leans and how close it is, now and soon, and how fast it gets there.
    cam: (V3, f32), goal: (V3, f32), pace: f32,
    shake: f32, punch: f32,
    /// A beat of stillness when something lands, and slow motion for the last blow.
    hold: f32, slow: f32,
    turn: Option<Id>,
    /// On tall screens the commands fill the lower half, so the camera lifts the stage clear of them: 0 to 1.
    tall: bool, clear: f32,
}
const MIDDLE: V3 = v3(0.0, 1.2, 0.0);

impl Fight {
    pub fn new(stage: &mut Stage) -> Fight {
        let mood = Mood {
            sky: linear(0x9ab4d8) * 1.15, ground: linear(0x4c3f50) * 1.4, sun: linear(0xffc894) * 1.5, fog: linear(0x5d6880),
            near: 24.0, far: 130.0, sun_at: v3(7.0, 13.0, 9.0).unit(), focus: V3::default(), span: (10.0, 8.0), lit: 0.0,
        };
        let mut sc = Scene::new(mood);
        let no = sc.part(Pose3::ID, big_no);
        sc.parts[no].shown = false;
        let (m, mut r) = (&mut sc.solid, Rng(31));
        m.cube(ASHLAR, 0.0, -4.0, 2.0, 19.0, 3.8, 13.0);
        m.cube(PALE, 0.0, -0.2, 2.0, 18.6, 0.2, 12.6);
        m.ring(BRICK, 0.0, 0.012, 0.4, 3.2, 3.6, 36);
        m.ring(BRICK, 0.0, 0.012, 0.4, 1.1, 1.25, 28);
        for i in 0..13 { m.cube(ASHLAR, i as f32 * 1.5 - 9.0, 0.0, -4.1, 0.34, 0.75, 0.34); }
        m.cube(PALE, 0.0, 0.75, -4.1, 18.6, 0.18, 0.55);
        for x in [-6.4, 6.4] {
            m.cube(ASHLAR, x, 0.0, -3.6, 0.9, 3.6, 0.9);
            m.cube(PALE, x, 3.6, -3.6, 1.2, 0.25, 1.2);
            m.cube(GLOW_WARM, x, 3.85, -3.6, 0.5, 0.6, 0.5);
            m.cube(DARKWOOD, x, 4.45, -3.6, 0.8, 0.14, 0.8);
        }
        // the dead lamp looming behind
        m.cyl(PALE, 0.0, -1.0, -11.0, 2.4, 1.6, 9.5, 8);
        m.cyl(ROOF_BLUE, 0.0, 2.6, -11.0, 2.08, 2.0, 0.5, 8);
        m.cyl(ROOF_BLUE, 0.0, 5.4, -11.0, 1.86, 1.8, 0.5, 8);
        for s in [-1.0, 1.0] { for i in 0..5 { // ruins
            let (x, z, h) = (s * (7.0 + i as f32 * 1.4 + r.next()), -5.4 - r.next() * 1.5, 0.6 + r.next() * 2.4);
            m.boxy(ASHLAR, x, 0.0, z, 0.9, h, 0.9, r.next());
        } }
        for (x, y, z, s) in [(-40.0, 7.0, -84.0, 6.0), (34.0, 10.0, -96.0, 7.0), (70.0, 5.0, -90.0, 5.0)] { island(m, &mut r, x, y, z, s); }
        for (x, c) in [(-6.4, 0x8c2f3a), (6.4, 0x1f6a72)] { // banners for a better evening than this one
            m.cube(DARKWOOD, x, 3.1, -3.08, 1.0, 0.1, 0.1);
            m.cube(paint(c), x, 1.3, -3.1, 0.76, 1.85, 0.05);
            m.cube(paint(0xe0a63f), x, 1.3, -3.09, 0.76, 0.12, 0.05);
            m.with(Pose3::at(x, 2.3, -3.06).then(Pose3::rot_z(PI / 4.0)), |m| m.cube(paint(0xf0d08a), 0.0, -0.16, 0.0, 0.32, 0.32, 0.04));
        }
        for i in 0..24 { // what it has dropped so far
            let (a, d) = (r.next() * TAU, 1.0 + r.next() * 3.4);
            let (x, z) = ((a.cos() * d - 3.2).max(-8.0), (a.sin() * d * 0.7 + 0.4).clamp(-3.4, 3.9));
            m.boxy(paint(NOTES[i % 5]), x, 0.004, z, 0.36, 0.02, 0.32, r.next() * 3.0);
        }
        for s in [-1.0, 1.0] { leaves(m, &mut stage.sprites, &mut r, &[Crown { at: v3(s * 3.8, -0.4, 7.0), r: 1.1, n: 16, low: 0x24484c, high: 0x6c9a58, scale: 0.7 }, Crown { at: v3(s * 5.4, 0.0, 5.8), r: 1.3, n: 16, low: 0x284c50, high: 0x78a862, scale: 0.8 }]); }
        let arena = m.v.len();
        for x in [-6.4, 6.4] { sc.glows.push(Glow { at: v3(x, 4.1, -3.4), size: 4.0, rgb: 0xff9d45, strength: 0.5 }); }
        for _ in 0..2 { sc.lights.push(Light { at: V3::default(), color: V3::default(), power: 0.0, reach: 15.0 }); }
        for x in [-6.2, 6.2] { sc.lights.push(Light { at: v3(x, 3.9, -2.9), color: linear(0xff9d45), power: 20.0, reach: 9.0 }); }
        for w in [Who::Wayfarer, Who::Grant, Who::Pip] { let mut a = Actor::new(w, V3::default(), Facing::Left); a.pose = Pose::Ready; sc.actor(a); }
        let s = &mut stage.sprites;
        sc.monsters = vec![Monster::bug(s, V3::default(), 0.95), Monster::bug(s, V3::default(), 0.95)];
        for m in &mut sc.monsters { m.rate = 2.0; m.shown = false; }
        let art = [s.other("creep0", || cast::scope_creep(0)), s.other("creep1", || cast::scope_creep(1))];
        let names = ["perk0", "perk1", "perk2", "perk3", "perk4"];
        let perks = std::array::from_fn(|i| (s.other(names[i], || perk(i)), 0.0));
        let (acorn, duck) = (s.other("acorn", acorn), s.other("duck", duck));
        let agent = [Pose::Step1, Pose::Step2].map(|p| frame_uv(s.person(Who::Agent, Facing::Left, p)));
        let battle = Battle::new((dice() * 4e9) as u32);
        let hud = Rc::new(Hud::new(&battle));
        let boss = Boss { at: V3::default(), lift: 0.0, tilt: 0.0, stretch: (1.0, 1.0), flash: None, shown: true, scope: 0.0, want: 0, art };
        let mut f = Fight {
            scene: sc, battle, hud, boss, perks, acorn, duck, agent, no, fx: vec![], arena, mood, dim: (0.0, 0.0), hue: 0,
            cam: (V3::default(), 0.0), goal: (V3::default(), 0.0), pace: 5.0, shake: 0.0, punch: 0.0, hold: 0.0, slow: 1.0, turn: None, tall: stage.aspect() < 0.9, clear: 0.0,
        };
        f.layout();
        f
    }
    fn layout(&mut self) { for id in Id::ALL { *self.at(id) = self.home(id); } }
    fn home(&self, id: Id) -> V3 { let (x, z) = HOME[self.tall as usize][id as usize]; v3(x, 0.0, z) }
    fn at(&mut self, id: Id) -> &mut V3 {
        match id { Id::Creep => &mut self.boss.at, Id::Bug1 | Id::Bug2 => &mut self.scene.monsters[id as usize - 4].at, _ => &mut self.scene.actors[id as usize].at }
    }
    fn tint(&mut self, id: Id, c: Option<(u32, f32)>) {
        match id { Id::Creep => self.boss.flash = c, Id::Bug1 | Id::Bug2 => self.scene.monsters[id as usize - 4].flash = c, _ => self.scene.actors[id as usize].flash = c }
    }
    /// How far up someone is, from their feet: where hits land, and where numbers rise from.
    fn up(&mut self, id: Id, person: f32, creep: f32, bug: f32) -> V3 {
        let k = self.boss.size(self.tall) / (CREEP * PX);
        *self.at(id) + v3(0.0, match id { Id::Creep => creep * k, Id::Bug1 | Id::Bug2 => bug, _ => person }, 0.0)
    }
    fn chest(&mut self, id: Id) -> V3 { self.up(id, 1.0, 1.8, 0.6) + v3(0.0, 0.0, 0.5) }
    fn light(&mut self, i: usize, at: V3, rgb: u32, power: f32) { self.scene.lights[i] = Light { at: at + v3(0.0, 0.7, 2.3), color: linear(rgb), power: power * gain(), reach: 15.0 }; }
    fn paint(&self) { self.hud.paint(&self.battle, self.boss.want, self.turn); }
    fn watch(&mut self, at: V3, near: f32, pace: f32) {
        let near = near * if g().ui.still.get() { 0.35 } else if self.tall { 1.25 } else { 1.0 };
        (self.goal, self.pace) = (((at - MIDDLE) * (near * 1.1).min(0.9), near), pace);
    }
    fn calm(&mut self) { (self.goal, self.pace, self.dim.1, self.turn) = ((V3::default(), 0.0), 5.0, 0.0, None); }
    /// From a pixel on the painting of Scope Creep to a place in the world.
    fn on_boss(&self, x: f32, y: f32, z: f32) -> V3 {
        let (b, k) = (&self.boss, self.boss.size(self.tall));
        Pose3 { at: b.at + v3(0.0, b.lift, z), ..Pose3::rot_z(b.tilt) }.point(v3((x - 56.0) * k * b.stretch.0, (96.0 - y) * k * b.stretch.1, 0.0))
    }
    /// Moves everything on and says where the camera is.
    pub fn update(&mut self, raw: f32, aspect: f32) -> (V3, V3) {
        let still = g().ui.still.get();
        self.hold = (self.hold - raw).max(0.0);
        let dt = raw * if self.hold > 0.0 { 0.04 } else { self.slow };
        self.scene.update(dt);
        for a in &mut self.scene.actors { a.update(dt, a.going); }
        for l in &mut self.scene.lights[..2] { l.power *= (-dt * 4.0).exp(); }
        self.fx.retain_mut(|f| { f.t += dt; f.t < f.life });
        self.hud.fly(raw);
        self.shake *= (-raw * 7.0).exp();
        self.punch *= (-raw * 6.0).exp();
        let near = |rate: f32| (raw * rate).min(1.0);
        self.dim.0 = lerp(self.dim.0, self.dim.1, near(9.0));
        self.cam = (self.cam.0.lerp(self.goal.0, near(self.pace)), lerp(self.cam.1, self.goal.1, near(self.pace)));
        self.boss.scope = lerp(self.boss.scope, self.boss.want as f32, near(7.0));
        for (i, p) in self.perks.iter_mut().enumerate() { p.1 = if (i as u32) < self.boss.want { (p.1 + dt * 3.5).min(1.0) } else { 0.0 }; }
        if self.tall != (aspect < 0.9) { self.tall = !self.tall; self.layout(); }
        let d = self.dim.0;
        let m = &mut self.scene.mood;
        let spill = linear(self.hue) * (d * 1.6);
        (m.sun, m.sky, m.ground) = (self.mood.sun * (1.0 - d * 0.9), self.mood.sky * (1.0 - d * 0.75) + spill, self.mood.ground * (1.0 - d * 0.7) + spill);

        // the camera backs away as the boss fills the stage
        let (t, s) = (self.scene.time, self.boss.scope / 5.0);
        self.clear = lerp(self.clear, self.turn.is_some() as u32 as f32, near(5.0));
        let (eye, at) = if self.tall { let c = v3(0.0, s * 0.4 - self.clear * 3.4, self.clear * 1.4); (v3(0.0, 7.3 + s * 0.5, 12.9 + s * 1.2) + c, v3(0.0, 1.2, 0.4) + c) } else { (v3(0.0, 3.1 + s * 0.2, 12.5 + s * 1.9), v3(0.0, 1.2 + s * 0.45, 0.0)) };
        let (shake, punch, drift) = if still { (0.0, 0.0, 0.0) } else { (self.shake, self.punch, (t * 0.4).sin() * 0.25) };
        let rock = v3((t * 71.0).sin() * shake, (t * 59.0).cos() * shake, 0.0);
        let (zoom, to) = (1.0 - self.cam.1 * 0.48 - punch, MIDDLE + self.cam.0 + rock);
        let (eye, at) = (to + (eye - MIDDLE) * zoom + v3(drift - self.cam.0.x * 0.25, 0.0, 0.0), to + (at - MIDDLE) * zoom);
        self.draw(eye, at);
        (eye, at)
    }
    /// Everything that isn't a person or a stone.
    fn draw(&mut self, eye: V3, at: V3) {
        let t = self.scene.time;
        let (right, up, _) = axes(eye, at);
        let (mut solid, mut soft) = (std::mem::take(&mut self.scene.solid), std::mem::take(&mut self.scene.soft));
        solid.v.truncate(self.arena);
        soft.v.clear();
        let b = &mut Brush { solid: &mut solid, soft: &mut soft, right, up, gain: gain() };
        if self.dim.0 > 0.01 { b.night(self.hue, self.dim.0 * 0.94); }
        if self.boss.shown { self.draw_boss(b, t); }
        for id in [Id::Wayfarer, Id::Grant, Id::Pip] {
            let (u, p) = (self.battle.get(id).clone(), *self.at(id));
            if u.hp <= 0 { continue; }
            if self.turn == Some(id) {
                b.pool(p, 2.6, GOLD, 0.7);
                b.ring(p + v3(0.0, 0.05, 0.0), 0.95 + (t * 4.0).sin() * 0.06, 0.13, GOLD, 0.85, true);
            }
            if u.guard { b.slash(p + v3(0.25, 1.0, 0.3), 1.25, PI * 0.72, PI * 0.56, 0.22, 0x8fd0ff, 0.6 + (t * 3.0).sin() * 0.15); }
            if u.haste > 0 { for i in 0..2 { let k = (t * 1.1 + i as f32 * 0.5).fract(); b.ring(p + v3(0.0, k * 1.9, 0.0), 0.62, 0.07, BLUE, (1.0 - k) * 0.7, true); } }
        }
        for f in &self.fx { (f.draw)(b, f.t / f.life); }
        (self.scene.solid, self.scene.soft, self.scene.stale) = (solid, soft, true);
    }
    fn draw_boss(&self, b: &mut Brush, t: f32) {
        let (me, k) = (&self.boss, self.boss.size(self.tall));
        let (high, air) = (me.scope / 5.0, (1.0 - me.lift * 0.14).max(0.3));
        b.spill(me.at, (2.3 + me.scope * 0.28) * air * if self.tall { 0.84 } else { 1.0 }, 0x150c2c, 0.62);
        if high > 0.3 { // too much of a good thing
            b.glow(self.on_boss(56.0, 40.0, -0.5), 13.0 * high + 3.0, INK, high * 0.55);
            for i in 0..7 { let x = i as f32 * 17.0 + 5.0; b.flame(self.on_boss(x, 92.0, -0.35), 1.1, (2.6 + (i % 3) as f32 * 0.9) * high * 1.6, t * 0.6 + i as f32, [INK, 0x3010a0], high * 0.7); }
        }
        let breathe = (t * 2.2).sin() * 0.014;
        b.sprite(me.art[(t * 2.0) as usize % 2], self.on_boss(56.0, 48.0, 0.0), 112.0 * k * (me.stretch.0 - breathe), 96.0 * k * (me.stretch.1 + breathe), me.tilt, 0.42, me.flash);
        // it swallowed the lamp's light, and the more it's hurt the more of that shows
        let u = self.battle.get(Id::Creep);
        let leak = (0.7 - u.hp as f32 / u.max_hp as f32).max(0.0) * (0.85 + (t * 7.0).sin() * 0.15) * 1.5;
        if leak > 0.0 {
            let m = self.on_boss(57.0, 63.0, 0.25);
            b.glow(m, 2.0 + leak * 4.0, GOLD, leak * 1.5);
            for i in 0..7 { let (s, c) = (i as f32 * 0.9 + (t * 0.3 + i as f32).sin() * 0.4).sin_cos(); let d = v3(c, s, 0.0); b.ray(m + d * 0.3, m + d * (1.0 + leak * (2.0 + (i % 3) as f32)), 0.12 * leak, GOLD, leak); }
        }
        for (i, (uv, p)) in self.perks.iter().enumerate().filter(|(_, p)| p.1 > 0.0) {
            let (x, y) = PERK_AT[i];
            let s = p * (1.0 + arch(*p) * 0.7) * k * if i == 4 { 1.5 } else { 1.15 };
            let sway = (t * 2.6 + i as f32 * 1.3).sin() * 0.05;
            let at = self.on_boss(x, y, if i % 2 == 1 { -0.12 } else { 0.12 });
            match i {
                0 => b.solid.with(Pose3 { at: at + v3(0.0, s * 7.5, 0.0), ..Pose3::rot_y(t * 19.0) }, |m| m.cube(paint(0xeef2f4), 0.0, 0.0, 0.0, s * 34.0, s * 1.6, s * 5.0)),
                1 => b.glow(at + v3(s * -11.5, s * 11.5, 0.1), 1.3, RED, 1.4 * ((t * 5.0).sin() * 0.5 + 0.5)),
                3 => b.flame(at - v3(0.0, s * 12.0, 0.0), s * 7.0, s * -34.0, t, [0xffe890, 0xff5a14], 1.0),
                _ => {}
            }
            b.sprite(*uv, at, s * 30.0, s * 30.0, me.tilt + sway, 0.5, me.flash);
        }
    }
}

// ---------------------------------------------------------------- cues
fn sfx(s: Sfx) { g().sound.sfx(s) }
fn gain() -> f32 { if g().ui.still.get() { 0.45 } else { 1.0 } }
fn flash(v: f32) { if !g().ui.still.get() { g().flash.set(v); } }
/// Play a shape of light for `life` seconds.
fn stage() -> RefMut<'static, Fight> { RefMut::map(g().fight.borrow_mut(), |f| f.as_mut().expect("a fight is on")) }
fn fight<R>(f: impl FnOnce(&mut Fight) -> R) -> R { f(&mut stage()) }
/// Like `run::tween`, with the fight at hand. One copy of the code serves every move, which keeps the game small.
async fn tween(secs: f32, step: &mut dyn FnMut(&mut Fight, f32)) {
    let mut t = 0.0;
    while t < secs { next().await; t += crate::run::dt(); step(&mut stage(), (t / secs).min(1.0)); }
}
fn drift(secs: f32, mut step: impl FnMut(&mut Fight, f32) + 'static) { spawn_here(async move { tween(secs, &mut step).await }); }
fn show(life: f32, draw: impl Fn(&mut Brush, f32) + 'static) { play(life, Box::new(draw)) }
fn play(life: f32, draw: Box<dyn Fn(&mut Brush, f32)>) { stage().fx.push(Fx { t: 0.0, life, draw }) }
/// Take the house lights down, `dim` of the way, to a night of this colour.
fn house(dim: f32, hue: u32) { fight(|f| (f.dim.1, f.hue) = (dim, hue)) }
fn light(i: usize, at: V3, rgb: u32, power: f32) { stage().light(i, at, rgb, power) }
/// Squash or stretch Scope Creep: 1 and 1 is its own shape.
fn stretch(x: f32, y: f32) { stage().boss.stretch = (x, y) }
fn watch(at: V3, near: f32, pace: f32) { fight(|f| f.watch(at, near, pace)) }
fn jolt(shake: f32, punch: f32, hold: f32) { fight(|f| (f.shake, f.punch, f.hold) = (f.shake.max(shake), f.punch.max(punch), hold)) }
fn pose(id: Id, p: Pose) { fight(|f| if id.party() && f.battle.get(id).hp > 0 { f.scene.actors[id as usize].pose = p; }) }
fn chest(id: Id) -> V3 { fight(|f| f.chest(id)) }
fn floor(id: Id) -> V3 { fight(|f| { let p = *f.at(id); v3(p.x, 0.0, p.z) }) }
/// Where something held up high would be.
fn hand(id: Id) -> V3 { fight(|f| *f.at(id) + v3(-0.45, 1.75, 0.3)) }
fn won() -> bool { fight(|f| f.battle.result() == Some(End::Won)) }
fn splash(at: V3, r: f32, rgb: u32) {
    show(0.45, move |b, k| { b.ring(v3(at.x, 0.06, at.z), r * ease(k), 0.5 * (1.0 - k), rgb, 1.0 - k, true); b.pool(at, r * 1.3, rgb, 1.5 * (1.0 - k)); });
}

/// A hit arrives, in the colour of whatever it was. `w` is its weight; 1 is an honest punch.
fn land(h: Hit, rgb: u32, w: f32) {
    let w = w * if h.crit { 1.4 } else { 1.0 };
    let (foe, at, top) = (!h.target.party(), chest(h.target), fight(|f| f.up(h.target, 1.5, if w > 1.8 { 0.7 } else { 1.9 }, 0.9)) + v3(0.0, 0.0, 0.6)); // below the letters of Say No
    let guard = fight(|f| f.battle.get(h.target).guard);
    fight(|f| { if h.amount > 0 { f.hud.number(top, h.amount, if h.heal { "heal" } else if h.crit { "crit" } else if guard { "guard" } else if foe { "" } else { "hurt" }); } f.paint(); });
    if h.heal { return; }
    let seed = (dice() * 1e6) as u32;
    show(0.5, move |b, k| {
        b.spray(at, 10 + (w * 9.0) as usize, seed, 2.4 + w * 1.5, 0.07 + w * 0.03, &[rgb, 0xffe9b0], k);
        b.glow(at, (2.0 + w * 2.2) * (1.0 - k * 0.5), rgb, 1.5 * (1.0 - k).powi(2));
        b.pool(at, 3.0 + w * 2.0, rgb, 0.8 * (1.0 - k).powi(2));
    });
    light(0, at, rgb, 26.0 * w);
    jolt(0.05 * w, 0.03 * w, 0.045 * w);
    sfx(if h.crit || w > 1.5 { Sfx::Crit } else { Sfx::Hit });
    if h.target == Id::Creep && h.down { fight(|f| (f.slow, f.hold, f.shake) = (0.3, 0.2, 0.3)); flash(0.14); }
    spawn_here(flinch(h, rgb, w));
}
async fn flinch(h: Hit, rgb: u32, w: f32) {
    let (id, i) = (h.target, h.target as usize);
    let home = fight(|f| f.home(id));
    pose(id, Pose::Hurt);
    tween(0.34, &mut |f, t| {
        let k = arch(t.sqrt()) * w;
        f.at(id).x = home.x + home.x.signum() * k * 0.34;
        f.tint(id, Some((rgb, (1.0 - t * 1.9).max(0.0) * 0.45)));
        if id == Id::Creep { f.boss.stretch = (1.0 + k * 0.1, 1.0 - k * 0.12); } else if i < 3 { f.scene.actors[i].tilt = -k * 0.2; }
    }).await;
    fight(|f| { f.at(id).x = home.x; f.tint(id, None); });
    if !h.down { return pose(id, Pose::Ready); }
    if i < 3 {
        sfx(Sfx::Down);
        fight(|f| f.scene.actors[i].pose = Pose::Hurt);
        tween(0.35, &mut |f, t| f.scene.actors[i].tilt = -smooth(t) * 1.45).await;
    } else if id != Id::Creep {
        sfx(Sfx::Down);
        fight(|f| { let at = f.chest(id); f.scene.burst(at, &[0x8a9a3c, 0xc6e05a, 0x1c1720], 30, 4.5, 7.0, 0.12, 0.0); f.scene.monsters[i - 4].shown = false; });
    }
}
/// Bring everyone back in line with the rules after a revive.
fn settle() {
    fight(|f| {
        for i in 0..3 { if f.battle.units[i].hp > 0 { let a = &mut f.scene.actors[i]; (a.tilt, a.lift, a.going, a.pose) = (0.0, 0.0, false, Pose::Ready); } }
        f.paint();
    });
}
/// Jump to a place on the stage, `high` off the ground on the way.
async fn leap(id: Id, to: V3, high: f32, secs: f32) {
    let from = fight(|f| *f.at(id));
    tween(secs, &mut |f, t| {
        *f.at(id) = from.lerp(to, smooth(t));
        let y = arch(t) * high;
        match id { Id::Creep => f.boss.lift = y, Id::Bug1 | Id::Bug2 => f.at(id).y = y, _ => f.scene.actors[id as usize].lift = y }
    }).await;
}

// ---------------------------------------------------------------- everyone's moves
/// Wind up, cross the stage in a blink, hit, and hop home.
async fn strike(id: Id, h: Hit) {
    let (home, foe, tall) = fight(|f| (f.home(id), *f.at(h.target), f.tall));
    let side = if id.party() { 1.0 } else { -1.0 };
    let gap = if h.target == Id::Creep { 2.1 } else { 1.0 } * if tall { 0.75 } else { 1.0 };
    let to = v3(foe.x + side * gap, 0.0, foe.z + 0.3);
    let rgb = match id { Id::Wayfarer => GOLD, Id::Grant => 0x8fd8ff, Id::Pip => LEAF, _ => OOZE };
    house(0.7, 0x1a1830);
    watch(chest(h.target), 0.35, 6.0);
    tween(0.2, &mut |f, t| {
        let k = smooth(t);
        f.at(id).x = home.x + side * 0.5 * k;
        if id.party() { f.scene.actors[id as usize].tilt = -0.2 * k; }
    }).await;
    let from = fight(|f| *f.at(id)) + v3(0.0, 0.9, 0.0);
    show(0.3, move |b, k| for i in 0..5 {
        let y = v3(0.0, i as f32 * 0.32 - 0.7, 0.1);
        b.ray(from.lerp(to + v3(0.0, 0.9, 0.0), ease(k * 1.4) * 0.8) + y, to + v3(0.0, 0.9, 0.0) + y, 0.07 * (1.0 - k), rgb, 1.0 - k);
    });
    tween(0.1, &mut |f, t| { let p = from.lerp(to, t * t); *f.at(id) = v3(p.x, 0.0, p.z); if id.party() { f.scene.actors[id as usize].tilt = 0.22; } }).await;
    pose(id, Pose::Strike);
    let at = chest(h.target) + v3(side * 0.5, 0.0, 0.5);
    match id {
        // a lantern at the end of a good long swing
        Id::Wayfarer => show(0.42, move |b, k| { let open = ease(k * 3.0); b.slash(at, 1.9, 2.4 - open * 2.9, open * 3.4, 0.5, rgb, 1.0 - k); b.slash(at, 1.35, 2.2 - open * 2.9, open * 3.0, 0.3, FIRE, 1.0 - k); }),
        // ticked off the list
        Id::Grant => show(0.5, move |b, k| {
            let (p, q, r) = (at + v3(-1.2, 0.4, 0.0), at + v3(-0.3, -1.0, 0.0), at + v3(1.8, 1.7, 0.0));
            b.ray(p, p.lerp(q, ease(k * 6.0)), 0.3 * (1.0 - k), rgb, 1.0 - k);
            if k > 0.12 { b.ray(q - v3(0.1, 0.1, 0.0), q.lerp(r, ease((k - 0.12) * 5.0)), 0.4 * (1.0 - k), rgb, 1.0 - k); }
        }),
        // bonk
        Id::Pip => show(0.42, move |b, k| b.star(at, Star { n: 9, turn: 0.2, near: (0.0, 1.2), far: (0.7, 1.7), odd: 0.8, every: 2, w: 0.2, rgb: [rgb, GOLD], fade: 0.5, ..STAR }, k)),
        // teeth
        _ => show(0.34, move |b, k| for s in [-1.0, 1.0] { let open = (1.0 - ease(k * 3.0)) * 0.7; b.slash(at + v3(0.0, s * open, 0.0), 0.9, if s > 0.0 { 0.3 } else { PI + 0.3 }, PI - 0.6, 0.3, rgb, 1.0 - k); }),
    }
    land(h, rgb, if id == Id::Pip { 0.9 } else { 1.1 });
    wait(0.34).await;
    pose(id, Pose::Ready);
    fight(|f| f.calm());
    if id.party() { fight(|f| f.scene.actors[id as usize].tilt = 0.0); }
    leap(id, home, 0.8, 0.26).await;
}

/// Everyone holds their breath. Then one word.
async fn say_no(id: Id, h: Hit) {
    let (me, at, tall) = fight(|f| (f.chest(id), f.home(Id::Creep), f.tall));
    g().sound.hush(true);
    house(1.0, 0x04050a);
    watch(me + v3(0.0, 0.4, 0.0), 0.85, 8.0);
    show(0.62, move |b, k| b.beam(me + v3(1.5, 8.0, -1.0), v3(me.x, 0.0, me.z), 1.3, 0xffe6c0, (k * 5.0).min(1.0) * 0.55));
    light(1, me, 0xffe0b0, 9.0);
    wait(0.5).await;
    g().sound.hush(false);
    pose(id, Pose::Cast);
    sfx(Sfx::Wipe);
    watch(chest(Id::Creep), 0.25, 20.0);
    let (no, k) = (fight(|f| f.no), if tall { 0.34 } else { 0.45 });
    let set = move |f: &mut Fight, y: f32, lean: f32| {
        let p = &mut f.scene.parts[no];
        (p.shown, p.at) = (true, Pose3 { at: v3(at.x, y, at.z + 0.9), ..Pose3::rot_z(lean).then(Pose3::scale(k, k, k)) });
    };
    tween(0.17, &mut |f, t| set(f, 8.0 - t * t * 6.3, 0.16)).await;
    // flat as a pancake, and every extra feature goes flying
    let gone: Vec<_> = fight(|f| {
        f.boss.want = 0;
        f.light(1, at + v3(0.0, 3.0, 1.0), RED, 60.0);
        (0..PERKS).filter(|i| f.perks[*i].1 > 0.0).map(|i| (f.perks[i].0, f.on_boss(PERK_AT[i].0, PERK_AT[i].1, 0.4))).collect()
    });
    for (i, (uv, p)) in gone.into_iter().enumerate() {
        let way = v3([-4.0, -6.5, 4.5, -2.0, 1.5][i % 5], 6.0 + (i * 3 % 4) as f32, 1.5);
        show(1.2, move |b, k| { let q = p + way * (k * 1.2) - v3(0.0, k * k * 13.0, 0.0); b.sprite(uv, v3(q.x, q.y.max(0.4), q.z), 1.6, 1.6, k * 9.0, 0.6, None); });
    }
    splash(at, 7.5, RED);
    show(0.5, move |b, k| b.star(at + v3(0.0, 2.0, 1.0), Star { n: 16, near: (1.5, 3.0), far: (2.6, 4.0), odd: 1.0, every: 3, w: 0.16, rgb: [RED, 0xfff0dc], ..STAR }, k));
    show(1.0, move |b, k| b.papers(at + v3(0.0, 1.5, 0.8), 18, 77, 5.0, 0.34, &NOTES, k));
    flash(0.1);
    land(h, RED, 1.9);
    jolt(0.3, 0.1, 0.13);
    sfx(Sfx::Down);
    tween(0.62, &mut |f, t| {
        set(f, 1.7 + arch(t * 2.0) * 0.25 * (1.0 - t), 0.16 - (1.0 - t).powi(3) * (t * 22.0).sin() * 0.14);
        let k = (1.0 - t).powi(2) * (t * 15.0).cos();
        f.boss.stretch = (1.0 + k * 0.5, 1.0 - k * 0.6);
    }).await;
    fight(|f| { f.scene.parts[no].shown = false; f.boss.stretch = (1.0, 1.0); f.scene.burst(at + v3(0.0, 2.2, 1.0), &[0xe8302a, 0xfff0dc, 0xc41c1c], 70, 7.0, 10.0, 0.3, 0.0); });
    sfx(Sfx::Hit);
    wait(0.25).await;
}

/// The lantern drinks in every spark on the terrace and lets them go at once.
async fn kindle(id: Id, h: Hit) {
    let (me, to, at) = (hand(id), chest(h.target), floor(h.target));
    let big = if h.target == Id::Creep { 1.0 } else { 0.55 };
    pose(id, Pose::Cast);
    sfx(Sfx::Cast);
    house(0.92, 0x6a1606);
    watch(me, 0.62, 6.0);
    show(0.6, move |b, k| {
        for i in 0..18 { // sparks falling in
            let (s, c) = (i as f32 * 2.4).sin_cos();
            let r = (1.0 - (k * 1.7 + i as f32 / 18.0).fract()) * 3.2;
            let d = v3(c, s * 0.8, 0.0);
            b.ray(me + d * r, me + d * (r + 0.55), 0.06, GOLD, k.sqrt());
        }
        for i in 0..5 { b.flame(me + v3((i as f32 - 2.0) * 0.16 * k, -0.35 * k, 0.1), 0.5 * k, 1.9 * k, k * 2.0 + i as f32, [0xffe080, FIRE], 0.9); }
        b.glow(me, 1.0 + k * 4.5, FIRE, k * 1.8);
        b.glow(me, 0.5 + k * 1.3, 0xfff2c8, k * 3.0);
        b.pool(me, 6.0, FIRE, k);
    });
    tween(0.52, &mut |f, t| f.light(0, me, FIRE, 6.0 + t * 34.0)).await;
    pose(id, Pose::Strike);
    watch(to, 0.3, 11.0);
    let path = move |t: f32| me.lerp(to, t) + v3(0.0, arch(t) * 0.9, 0.0);
    show(0.2, move |b, k| {
        b.band(8, [0xff3a08, 0xffe080], 0.3, &|s| (path(lerp(k - 0.5, k, s).max(0.0)), v3(0.0, 0.5 * s, 0.0), s));
        b.glow(path(k), 3.6, FIRE, 3.0);
        b.glow(path(k), 1.5, 0xfff2c8, 3.5);
    });
    tween(0.17, &mut |f, t| f.light(0, path(t), FIRE, 40.0)).await;
    // up like paper
    show(1.15, move |b, k| {
        let t = k * 1.15;
        let up = ease(k * 5.0) * (1.0 - smooth((k - 0.5) * 2.0)) * big;
        let mut d = Rng(9);
        for i in 0..20 {
            let (x, z, h) = (d.both(), d.both(), 0.5 + d.next() * 0.5);
            b.flame(at + v3(x * 2.5 * big, 0.0, z * 0.7 + 0.2), 1.0 * big, 5.6 * h * up * (1.15 - x.abs() * 0.6), t + i as f32 * 1.7, if i % 3 == 0 { [0xffc850, FIRE] } else { [0xff7a18, 0xd81404] }, 0.62);
        }
        for i in 0..36 { // embers
            let (x, y, s) = (d.both(), d.next(), d.next());
            let y = (y + t * (0.5 + s * 0.6)).fract() * 6.5;
            let p = at + v3(x * (2.2 + y * 0.5) * big + (t * 6.0 + s * 9.0).sin() * 0.15, y, 0.9);
            b.ray(p, p + v3(0.0, 0.3, 0.0), 0.06, if i % 2 == 0 { GOLD } else { 0xff5a1a }, up.min(1.0) + 0.1);
        }
        b.glow(at + v3(0.0, 1.8, -0.9), 14.0 * big, FIRE, 1.5 * up);
        b.glow(at + v3(0.0, 1.0, 1.0), 4.0 * big, 0xffd890, 0.9 * up * (1.0 - k));
        b.pool(at, 9.0 * big, FIRE, 1.1 * up);
    });
    splash(at, 6.0, FIRE);
    house(0.92, 0x8a2408);
    flash(0.07);
    land(h, FIRE, 1.7);
    tween(0.62, &mut |f, t| f.light(0, at + v3(0.0, 1.8, 0.8), FIRE, (52.0 + (t * 40.0).sin() * 10.0) * (1.0 - t * 0.6))).await;
}

/// Six small helpers, each of them very keen.
async fn dispatch(id: Id, hits: Vec<Hit>) {
    const N: usize = 6;
    let (me, art) = (floor(id), fight(|f| f.agent));
    let to: Vec<V3> = hits.iter().map(|h| chest(h.target)).collect();
    pose(id, Pose::Cast);
    sfx(Sfx::Cast);
    house(0.85, 0x04343c);
    watch(me, 0.3, 6.0);
    let leave = |i: usize| 0.3 + i as f32 * 0.075;
    const RUN: f32 = 0.3;
    let ends = to.clone();
    let path = move |i: usize, t: f32| {
        let from = me + v3((i % 3) as f32 * 0.75 - 1.9, 0.5, (i / 3) as f32 * 1.1 - 0.1);
        let t = t.clamp(0.0, 1.0);
        from.lerp(ends[i % ends.len()] + v3(0.0, (i % 3) as f32 * 0.7 - 0.7, 0.0), t * t * 0.4 + t * 0.6) + v3(0.0, arch(t) * (0.5 + (i % 3) as f32 * 0.8), 0.0)
    };
    show(1.25, move |b, k| {
        let t = k * 1.25;
        let on = (1.0 - t * 1.1).max(0.0);
        b.pool(me, 4.0, TEAL, on * 1.2);
        for r in [1.0, 1.5] { b.ring(me + v3(0.0, 0.06, 0.0), r * ease(t * 5.0), 0.1, TEAL, on, true); }
        for i in 0..6 { let (s, c) = (i as f32 * TAU / 6.0 + t * 2.0).sin_cos(); let p = me + v3(c * 1.5, 0.06, s * 1.5); b.ray(p, p + v3(0.0, 2.6 * ease(t * 4.0), 0.0), 0.08, TEAL, on); }
        for i in 0..N {
            let u = (t - leave(i)) / RUN;
            let s = (ease((t - i as f32 * 0.035) * 6.0) * 1.1).min(1.0) * if u > 1.0 { 1.0 - (u - 1.0) * 3.0 } else { 1.0 };
            if s <= 0.0 { continue; }
            if u > 0.0 { b.band(9, [0x0a8f9a, TEAL], 0.22, &|q| (path(i, lerp(u - 0.6, u, q)), v3(0.0, 0.2 * q * (1.0 - (u - 1.0).clamp(0.0, 1.0) * 3.0).max(0.0), 0.0), q)); }
            let p = path(i, u);
            b.glow(p, 1.8, TEAL, 0.9 * s);
            b.sprite(art[(t * 14.0) as usize % 2], p + v3(0.0, 0.1, 0.1), 1.3 * s, 1.43 * s, if u > 0.0 { 0.35 } else { 0.0 }, 0.75, None);
        }
    });
    wait(leave(0)).await;
    pose(id, Pose::Strike);
    watch(to[0], 0.25, 7.0);
    wait(RUN).await;
    for i in 0..N - 1 {
        let p = to[i % to.len()] + v3(0.0, (i % 3) as f32 * 0.7 - 0.7, 0.2);
        show(0.3, move |b, k| { b.ring(p, 0.3 + ease(k) * 1.3, 0.22, TEAL, 1.0 - k, false); b.spray(p, 7, i as u32 + 3, 2.0, 0.07, &[TEAL, 0xe8fffa], k); });
        fight(|f| { f.light(0, p, TEAL, 30.0); f.boss.tilt = if i % 2 == 0 { 0.05 } else { -0.05 }; });
        g().sound.chime(i + 1);
        jolt(0.05, 0.01, 0.0);
        wait(0.075).await;
    }
    fight(|f| f.boss.tilt = 0.0);
    for h in hits { let p = floor(h.target); splash(p, 4.5, TEAL); let c = chest(h.target); show(0.5, move |b, k| for r in [1.0, 1.7] { b.ring(c, r + ease(k) * 2.2, 0.3, TEAL, 1.0 - k, false); }); land(h, TEAL, 1.5); }
    wait(0.5).await;
}

/// Nobody is checking their messages.
async fn flow(id: Id) {
    let all = fight(|f| f.battle.alive(true)).into_iter().map(floor).collect::<Vec<_>>();
    let mid = floor(Id::Grant);
    pose(id, Pose::Cast);
    sfx(Sfx::Cast);
    house(0.9, 0x0a1660);
    watch(mid + v3(0.0, 1.2, 0.0), 0.4, 6.0);
    show(1.25, move |b, k| {
        let on = (k * 6.0).min(1.0) * (1.0 - smooth((k - 0.6) * 2.5));
        for j in 0..6 { // a river through the middle of it
            let z = j as f32 * 0.75 - 1.6;
            b.band(22, [BLUE, 0x8ff0ff], 0.2, &|s| (v3(lerp(mid.x + 7.0, mid.x - 6.0, s), 0.15 + (s * 11.0 - k * 16.0 + j as f32).sin() * 0.16, mid.z + z + (s * 5.0 - k * 7.0).sin() * 0.35), v3(0.0, 0.03, 0.14), on * arch(s) * ((s * 6.0 - k * 9.0 + j as f32 * 1.3).sin() * 0.5 + 0.5)));
        }
        for p in &all { for j in 0..3 {
            b.band(20, [BLUE, 0xc8f8ff], 0.25, &|s| { let (q, c) = (s * 7.0 + k * 13.0 + j as f32 * TAU / 3.0).sin_cos(); (*p + v3(c * 0.95, s * 2.9 * ease(k * 3.0), q * 0.7), v3(0.0, 0.11, 0.0), on * arch(s)) });
        } b.glow(*p + v3(0.0, 1.0, 0.0), 3.6, BLUE, on * 0.7); }
        b.pool(mid, 8.0, BLUE, on * 1.1);
    });
    tween(0.95, &mut |f, t| {
        f.light(0, mid + v3(0.0, 1.6, 0.6), BLUE, 55.0 * arch(t));
        for i in 0..3 { if f.battle.units[i].hp > 0 { let a = &mut f.scene.actors[i]; a.lift = arch(((t - i as f32 * 0.1) * 1.8).clamp(0.0, 1.0)) * 0.6; a.flash = Some((BLUE, arch(t) * 0.2)); } }
    }).await;
    fight(|f| for i in 0..3 { f.scene.actors[i].flash = None; });
}

/// Four acorns, thrown with feeling. The last has the most.
async fn volley(id: Id, hits: Vec<Hit>) {
    let art = fight(|f| f.acorn);
    sfx(Sfx::Cast);
    house(0.78, 0x0f3c12);
    watch(v3(0.3, 1.9, 0.0), 0.1, 5.0);
    let n = hits.len();
    drift(0.3 + n as f32 * 0.17, move |f, t| { let a = &mut f.scene.actors[id as usize]; a.lift = arch(t) * 1.1; a.pose = if (t * n as f32 * 2.0) as usize % 2 == 0 { Pose::Cast } else { Pose::Strike }; });
    all(hits.into_iter().enumerate().map(|(i, h)| Box::pin(async move {
        wait(0.14 + i as f32 * 0.17).await;
        let last = i == 3;
        let (from, to) = (hand(id) + v3(0.0, fight(|f| f.scene.actors[id as usize].lift), 0.0), chest(h.target) + v3((i % 2) as f32 * 0.9 - 0.3, (i % 3) as f32 * 0.5 - 0.2, 0.0));
        let s: f32 = if last { 2.9 } else { 1.1 };
        let path = move |t: f32| from.lerp(to, t) + v3(0.0, arch(t) * if last { 1.7 } else { 1.4 }, 0.0);
        let secs = if last { 0.42 } else { 0.3 };
        sfx(Sfx::Tick);
        show(secs, move |b, k| {
            b.band(8, [0xa8701c, GOLD], 0.15, &|q| (path(lerp(k - 0.35, k, q).max(0.0)), v3(0.0, 0.16 * s.sqrt() * q, 0.0), q * 0.9));
            b.glow(path(k), 1.6 * s, GOLD, 0.9);
            b.sprite(art, path(k), 0.62 * s, 0.7 * s, k * 14.0, 0.7, None);
        });
        wait(secs).await;
        show(0.95, move |b, k| b.papers(to, if last { 22 } else { 9 }, i as u32 + 40, if last { 4.6 } else { 2.8 }, if last { 0.3 } else { 0.24 }, &[0x6fae3a, 0xe0a63f, 0xc9602c, LEAF], k));
        show(0.34, move |b, k| b.star(to, Star { n: 8, turn: i as f32, near: (0.0, 0.9), far: (0.5, 1.6), w: 0.17, rgb: [GOLD, LEAF], fade: 0.6, size: s.sqrt(), ..STAR }, k));
        if last { splash(floor(h.target), 5.0, GOLD); }
        g().sound.chime(i + 2);
        land(h, if last { GOLD } else { LEAF }, if last { 1.6 } else { 0.7 });
    }) as Task).collect()).await;
    wait(0.45).await;
}

/// Pip does all the voices.
async fn table_read(id: Id, hits: Vec<Hit>) {
    let me = floor(id);
    let all: Vec<(V3, u32)> = hits.iter().map(|h| (floor(h.target), [0xffd070, TEAL, ROSE][h.target as usize % 3])).collect();
    sfx(Sfx::Cast);
    house(0.94, 0x4a0c3c);
    watch(me + v3(-0.8, 1.2, 0.0), 0.42, 6.0);
    show(1.6, move |b, k| {
        let on = (k * 7.0).min(1.0) * (1.0 - smooth((k - 0.7) * 3.4));
        for (i, (p, rgb)) in all.iter().enumerate() { // spotlights find their marks
            let hunt = (1.0 - ease(k * 2.6)) * 3.0 * if i % 2 == 0 { 1.0 } else { -1.0 };
            b.beam(v3(p.x * 0.4 + i as f32 * 2.0 - 3.0, 10.0, -2.5), *p + v3(hunt, 0.0, 0.0), 1.25, *rgb, on * 0.95);
            for j in 0..5 { let y = (k * 1.7 + j as f32 * 0.2).fract(); let q = *p + v3((j as f32 * 2.3).sin() * 0.8, y * 2.8, 0.7); let s = on * arch(y) * (k * 3.0 - 0.9).clamp(0.0, 1.0); b.ray(q - v3(0.0, 0.2, 0.0), q + v3(0.0, 0.2, 0.0), 0.11, MEND, s); b.ray(q - v3(0.2, 0.0, 0.0), q + v3(0.2, 0.0, 0.0), 0.11, MEND, s); }
        }
        for i in 0..14 { // the script, all of it at once
            let a = i as f32 * TAU / 14.0 + k * 7.0;
            let r = 1.5 + ease(k * 1.5) * 1.1;
            let p = me + v3(a.cos() * r, 0.7 + (i % 4) as f32 * 0.5 + k * 1.6, a.sin() * r * 0.7);
            b.note(Pose3 { at: p, ..Pose3::rot_y(a + k * 5.0).then(Pose3::rot_z(a * 2.0)) }, 0.4 * on, 0xfff4dc);
        }
    });
    drift(1.3, move |f, t| { let a = &mut f.scene.actors[id as usize]; a.lift = arch((t * 4.0).fract()) * 0.45; a.pose = if (t * 4.0) as usize % 2 == 0 { Pose::Cheer } else { Pose::Cast }; f.light(0, me + v3(-0.6, 1.8, 0.8), ROSE, 34.0); });
    wait(0.55).await;
    sfx(Sfx::Heal);
    for h in hits { heal(h); wait(0.12).await; }
    wait(0.6).await;
}
fn heal(h: Hit) {
    let at = floor(h.target);
    land(h, MEND, 1.0);
    show(0.7, move |b, k| { b.ring(at + v3(0.0, 0.1 + k * 2.0, 0.0), 0.9, 0.16, MEND, 1.0 - k, true); b.ring(at + v3(0.0, 0.05, 0.0), 0.4 + ease(k) * 1.5, 0.3, MEND, 1.0 - k, true); b.glow(at + v3(0.0, 1.0, -0.4), 4.0, MEND, (1.0 - k) * 1.1); });
    light(1, at + v3(0.0, 1.0, 0.0), MEND, 22.0);
}
async fn coffee(id: Id, h: Hit) {
    let at = chest(h.target);
    house(0.6, 0x3a1c08);
    watch(at, 0.45, 7.0);
    pose(id, Pose::Cast);
    sfx(Sfx::Heal);
    show(1.0, move |b, k| for i in 0..5 { let x = i as f32 * 0.28 - 0.56; b.band(10, [0xffc890, 0xfff4e0], 0.0, &|s| (at + v3(x + (s * 6.0 - k * 9.0 + i as f32).sin() * 0.16, s * 2.6 * ease(k * 2.0) - 0.8, 0.4), v3(0.12, 0.0, 0.0), arch(s) * (1.0 - k) * 0.9)); });
    wait(0.3).await;
    heal(h);
    settle();
    wait(0.5).await;
}
/// It hears you out. From a height.
async fn rubber_duck(id: Id, h: Hit) {
    let (at, art) = (floor(h.target), fight(|f| f.duck));
    pose(id, Pose::Cast);
    sfx(Sfx::Wipe);
    house(0.55, 0x3c3206);
    watch(chest(h.target), 0.25, 6.0);
    let s = if h.target == Id::Creep { 4.4 } else { 3.2 };
    show(1.15, move |b, k| {
        let t = k * 1.15;
        let (y, squash) = if t < 0.34 { (9.0 * (1.0 - (t / 0.34).powi(2)), 0.0) } else { let u = (t - 0.34) * 1.9; (arch(u * 1.6) * 0.9 * (1.0 - u).max(0.0), (1.0 - u).max(0.0).powi(3) * (u * 16.0).cos() * 0.4) };
        let gone = (1.0 - (k - 0.88).max(0.0) * 8.0).max(0.0);
        b.sprite(art, at + v3(0.0, y + s * 0.45 * (1.0 - squash), 0.8), s * (1.0 + squash) * gone, s * 0.95 * (1.0 - squash) * gone, 0.0, 0.75, None);
        b.spill(at, s * 0.5 * k.min(0.3) * 3.0, 0x201a08, 0.4);
    });
    wait(0.34).await;
    splash(at, 4.5, GOLD);
    g().sound.chime(7);
    land(h, GOLD, 1.5);
    wait(0.75).await;
}
async fn guard(id: Id) {
    let at = chest(id);
    house(0.4, 0x10203c);
    watch(at, 0.4, 7.0);
    sfx(Sfx::Ready);
    show(0.6, move |b, k| {
        for r in [0.8, 1.3] { b.ring(at, r * (1.35 - ease(k * 2.0) * 0.35), 0.16, 0x8fd0ff, 1.0 - k, false); }
        b.ray(at + v3(-1.5 + k * 3.0, 1.2, 0.3), at + v3(-2.0 + k * 3.0, -1.2, 0.3), 0.3, 0xe8f6ff, 1.0 - k);
        b.glow(at, 4.0, 0x6fb0ff, (1.0 - k) * 1.3);
    });
    light(0, at, 0x8fd0ff, 20.0);
    wait(0.45).await;
}

// ---------------------------------------------------------------- Scope Creep's moves
/// One more thing flies in, and sticks.
async fn grow(hits: Vec<Hit>) {
    let (at, want) = fight(|f| (f.chest(Id::Creep), f.battle.scope));
    house(0.7, 0x260c54);
    watch(at, 0.3, 5.0);
    sfx(Sfx::Grow);
    show(0.75, move |b, k| {
        for i in 0..22 {
            let u = (k * 1.5 - (i % 11) as f32 * 0.045).clamp(0.0, 1.0);
            if u >= 1.0 { continue; }
            let a = i as f32 * 2.39 + u * 2.2;
            let r = (1.0 - u * u) * 8.0;
            b.note(Pose3 { at: at + v3(a.cos() * r, a.sin() * r * 0.6 + 0.6, 0.6), ..Pose3::rot_z(a * 3.0 + u * 5.0) }, 0.55, NOTES[i % 5]);
        }
        b.ring(at, 5.0 * (1.0 - ease(k)), 0.4, INK, k, false);
        b.glow(at - v3(0.0, 0.0, 1.0), 11.0, INK, k * 1.5);
        b.pool(at, 7.0, INK, k * 1.3);
    });
    tween(0.5, &mut |f, t| { f.light(0, at, INK, 50.0 * t); f.shake = 0.05 * t; f.boss.stretch = (1.0 + t * 0.14, 1.0 - t * 0.16); }).await;
    fight(|f| f.boss.want = want);
    sfx(Sfx::Crit);
    jolt(0.16, 0.04, 0.05);
    splash(at, 6.0, INK);
    show(0.5, move |b, k| b.star(at, Star { n: 12, near: (1.0, 2.6), far: (2.0, 3.6), w: 0.14, rgb: [INK; 2], ..STAR }, k));
    for h in hits { land(h, MEND, 1.0); }
    tween(0.45, &mut |f, t| { let k = (1.0 - t).powi(2) * (t * 14.0).cos(); f.boss.stretch = (1.0 - k * 0.12, 1.0 + k * 0.2); }).await;
    stretch(1.0, 1.0);
}
/// All of it, all at once, on somebody's head.
async fn slam(h: Hit) {
    let (home, to) = fight(|f| (f.home(Id::Creep), f.home(h.target)));
    house(0.55, 0x1c0e40);
    watch(chest(h.target), 0.2, 4.0);
    sfx(Sfx::Grow);
    tween(0.3, &mut |f, t| { f.boss.stretch = (1.0 + t * 0.22, 1.0 - t * 0.3); f.boss.at.x = home.x - t * 0.5 + (t * 60.0).sin() * 0.03; }).await;
    stretch(0.86, 1.18);
    let spot = v3(to.x - 1.3, 0.0, to.z - 0.15);
    show(0.36, move |b, k| b.spill(v3(to.x, 0.0, to.z), 0.6 + k * 1.9, 0x0c0618, 0.3 + k * 0.4)); // its shadow gets there first
    leap(Id::Creep, spot, 4.4, 0.36).await;
    splash(to, 6.5, INK);
    show(0.6, move |b, k| for i in 0..18 { let (s, c) = (i as f32 * TAU / 18.0).sin_cos(); let d = v3(c, 0.0, s * 0.8); let p = v3(to.x, 0.0, to.z) + d * (1.0 + ease(k) * 3.4); b.glow(p + v3(0.0, 0.3 + k * 0.5, 0.0), 1.6 * (1.0 - k), 0xb09a88, 0.7 * (1.0 - k)); });
    light(1, v3(to.x, 1.0, to.z + 1.0), INK, 60.0);
    land(h, INK, 1.6);
    jolt(0.24, 0.05, 0.08);
    tween(0.28, &mut |f, t| { let k = (1.0 - t).powi(2) * (t * 9.0).cos(); f.boss.stretch = (1.0 + k * 0.34, 1.0 - k * 0.36); }).await;
    fight(|f| { f.boss.stretch = (1.0, 1.0); f.calm(); });
    leap(Id::Creep, home, 1.6, 0.32).await;
    jolt(0.07, 0.0, 0.0);
}
/// Everyone is on this thread now.
async fn reply_all(hits: Vec<Hit>) {
    let (at, want) = fight(|f| (f.on_boss(57.0, 62.0, 0.6), f.battle.scope));
    let to: Vec<V3> = hits.iter().map(|h| chest(h.target)).collect();
    house(0.95, 0x4c0420);
    watch(at, 0.45, 5.0);
    sfx(Sfx::Grow);
    show(0.55, move |b, k| { // the deep breath in
        for i in 0..16 { let a = i as f32 * 2.4; let r = (1.0 - (k * 1.6 + i as f32 * 0.13).fract()) * 4.0; let d = v3(a.cos(), a.sin() * 0.7, 0.0); b.ray(at + d * r, at + d * (r + 0.8), 0.08, RED, k); }
        b.glow(at, 1.0 + k * 5.0, RED, k * 2.2);
        b.glow(at, 0.4 + k * 1.4, 0xffe0d8, k * 2.5);
    });
    tween(0.5, &mut |f, t| { f.light(0, at, RED, 50.0 * t); f.shake = 0.08 * t; f.boss.stretch = (1.0 - t * 0.1, 1.0 + t * 0.16); f.boss.tilt = -t * 0.06; }).await;
    watch(to[to.len() / 2], 0.12, 9.0);
    fight(|f| { f.boss.want = want; f.boss.tilt = 0.1; f.boss.stretch = (1.16, 0.9); });
    jolt(0.16, 0.06, 0.04);
    sfx(Sfx::Wipe);
    let ends = to.clone();
    show(0.85, move |b, k| for (j, to) in ends.iter().enumerate() {
        let on = (k * 8.0).min(1.0) * (1.0 - smooth((k - 0.55) * 2.4));
        let wave = move |s: f32| at.lerp(*to, s) + v3(0.0, arch(s) * (1.2 - j as f32 * 0.5) + (s * 9.0 - k * 22.0).sin() * 0.14, 0.0);
        b.band(14, [RED, ROSE], 0.12, &|s| (wave(s), v3(0.0, (0.2 + s * 0.55) * on, 0.0), on * 0.9));
        for i in 0..9 { let s = (k * 2.6 + i as f32 / 9.0).fract(); b.note(Pose3 { at: wave(s) + v3(0.0, (i as f32 * 1.9).sin() * 0.45, 0.3), ..Pose3::rot_z(i as f32 + k * 12.0) }, 0.5 * on, if i % 3 == 0 { 0xff5060 } else { 0xfff6ee }); }
        b.glow(at, 4.0, RED, on * 2.0);
    });
    wait(0.16).await;
    for (i, h) in hits.into_iter().enumerate() {
        light(1, to[i], RED, 50.0);
        splash(to[i], 3.4, RED);
        land(h, RED, 1.2);
        wait(0.12).await;
    }
    tween(0.35, &mut |f, t| f.boss.stretch = (lerp(1.16, 1.0, t), lerp(0.9, 1.0, t))).await;
    fight(|f| f.boss.tilt = 0.0);
}
async fn spawn() {
    house(0.7, 0x1c3006);
    watch(floor(Id::Creep) + v3(0.0, 0.8, 1.0), 0.35, 5.0);
    sfx(Sfx::Grow);
    for b in [Id::Bug1, Id::Bug2] {
        let (i, at) = (b as usize - 4, fight(|f| f.home(b)));
        show(0.9, move |b, k| { b.spill(at, 1.9 * ease(k * 3.0) * (1.0 - smooth((k - 0.6) * 2.5)), 0x1c2c08, 0.9); b.pool(at, 3.0, OOZE, arch(k) * 1.5); b.ring(at + v3(0.0, 0.06, 0.0), 0.6 + ease(k) * 1.6, 0.25, OOZE, 1.0 - k, true); b.spray(at, 14, i as u32, 2.8, 0.1, &[OOZE, 0xe8ff9a], k); });
        fight(|f| { f.light(i, at + v3(0.0, 0.6, 0.0), OOZE, 34.0); f.scene.monsters[i].shown = true; f.shake = 0.1; });
        tween(0.32, &mut |f, t| { let m = &mut f.scene.monsters[i]; m.stretch = (lerp(0.5, 1.0, ease(t)), ease(t) + arch(t) * 0.4); }).await;
    }
    wait(0.25).await;
}

/// It comes up through the floor, and the party comes running.
async fn enter() {
    let (at, still) = (floor(Id::Creep), g().ui.still.get());
    fight(|f| {
        f.boss.stretch = (1.4, 0.0);
        for i in 0..3 { let a = &mut f.scene.actors[i]; (a.at.x, a.going) = (a.at.x + 5.5, true); }
        f.watch(at + v3(0.0, 1.9, 0.0), 0.5, 3.0);
        if !still { f.cam = f.goal; }
    });
    house(0.75, 0x260c54);
    show(1.0, move |b, k| { b.pool(at, 7.0, INK, arch(k) * 1.5); for i in 0..9 { b.flame(at + v3(i as f32 * 0.5 - 2.0, 0.0, -0.3), 0.7, 3.4 * arch(k * 1.2), k * 1.5 + i as f32, [INK, 0x3010a0], 0.8); } });
    wait(0.3).await;
    sfx(Sfx::Grow);
    tween(0.42, &mut |f, t| { f.boss.stretch = (1.4 - 0.4 * ease(t), ease(t) + arch(t) * 0.35); f.light(0, at + v3(0.0, 1.5, 1.0), INK, 50.0); }).await;
    stretch(1.0, 1.0);
    sfx(Sfx::Down);
    jolt(0.2, 0.05, 0.0);
    splash(at, 7.0, INK);
    show(1.3, move |b, k| b.papers(at + v3(0.0, 2.0, 0.5), 20, 8, 6.0, 0.4, &NOTES, k));
    fight(|f| f.calm());
    tween(0.5, &mut |f, t| for id in [Id::Wayfarer, Id::Grant, Id::Pip] { let x = f.home(id).x; f.at(id).x = x + 5.5 * (1.0 - ease(t)); }).await;
    settle();
    wait(0.2).await;
}

/// The heap comes apart into the notes it was made of.
async fn finale() {
    let at = fight(|f| f.chest(Id::Creep));
    house(1.0, 0x0a0814);
    watch(at, 0.42, 4.0);
    g().sound.hush(true);
    fight(|f| { f.slow = 1.0; f.boss.want = 0; f.boss.flash = Some((0x1c0c38, 0.4)); for m in &mut f.scene.monsters { m.shown = false; } });
    wait(0.4).await; // it can't believe it either
    g().sound.hush(false);
    sfx(Sfx::Grow);
    let mut d = Rng(5);
    let cracks: Vec<(f32, f32)> = (0..13).map(|i| (i as f32 * 2.4, 0.5 + d.next() * 0.5)).collect();
    show(1.25, move |b, k| {
        for (i, (a, l)) in cracks.iter().enumerate() { // light finds its way out
            let on = ((k * 1.5 - i as f32 * 0.06) * 5.0).clamp(0.0, 1.0);
            let (s, c) = (a + k * 0.5).sin_cos();
            let d = v3(c, s, 0.0);
            b.ray(at + d * 0.3, at + d * (9.0 * l * on), 0.3 * on * (0.5 + k * 0.8), if i % 3 == 0 { 0xfff0c0 } else { GOLD }, on);
        }
        b.glow(at, 2.0 + k * 9.0, GOLD, k * 1.2);
        b.glow(at, 0.5 + k * 3.0, 0xffffff, k * k * 1.8);
        b.pool(at, 9.0, GOLD, k * 1.6);
    });
    tween(1.2, &mut |f, t| {
        f.light(0, at, GOLD, 50.0 * t);
        f.shake = 0.05 + t * 0.1;
        f.boss.at.x = f.home(Id::Creep).x + (t * 90.0).sin() * 0.07 * t;
        f.boss.stretch = (1.0 - t * 0.12 + (t * 40.0).sin() * 0.03, 1.0 + t * 0.14);
        f.boss.flash = Some((0xffc860, t * t));
    }).await;
    fight(|f| { f.boss.shown = false; f.scene.burst(at, &[0xffd95a, 0xff9d7a, 0x8fe0d0, 0xf7f0d8, 0x6f5bb0], 160, 9.0, 5.0, 0.26, 0.0); f.light(0, at, GOLD, 60.0); });
    flash(0.12);
    sfx(Sfx::Crit);
    sfx(Sfx::Down);
    jolt(0.32, 0.1, 0.1);
    splash(at, 7.0, GOLD);
    for (n, seed) in [(34, 21), (34, 22)] { show(2.6, move |b, k| b.papers(at, n, seed, 8.5, 0.5, &NOTES, k)); }
    let to = fight(|f| f.home(Id::Wayfarer)) + v3(-0.5, 2.6, 0.4);
    show(900.0, move |b, k| { // and the lamp's spark comes home, and stays
        let t = k * 900.0;
        let fade = 1.0 - ease(t / 1.6);
        let p = at.lerp(to, smooth(t / 2.0)) + v3(0.0, arch(t / 2.0) * 1.6 + (t * 2.0).sin() * 0.07, 0.0);
        b.beam(at + v3(0.0, 12.0, -1.0), v3(at.x, 0.0, at.z), 2.0 * fade, 0xffe2a0, fade);
        for (i, r) in [(0.0, 1.0), (1.0, 0.6)] { let (s, c) = (t * 3.0 + i * 1.57).sin_cos(); for d in [v3(c, s, 0.0), v3(-c, -s, 0.0)] { b.ray(p, p + d * r, 0.14, 0xfff0c0, 1.0); } }
        b.glow(p, 3.4, GOLD, 1.6);
        b.pool(p, 4.0, GOLD, 0.9);
    });
    house(0.35, 0x2c2048);
    fight(|f| (f.goal, f.pace) = ((if f.tall { v3(0.7, 2.5, 0.0) } else { v3(0.95, 0.0, 0.0) }, 0.3), 2.2)); // leaves room for the card
    wait(0.5).await;
    for i in 0..3 { if fight(|f| f.battle.units[i].hp > 0) { pose(Id::ALL[i], Pose::Cheer); } }
    g().sound.play(Some(Song::Victory));
    tween(1.5, &mut |f, t| { f.light(0, at.lerp(to, smooth(t * 1.1)), GOLD, 40.0); for i in 0..3 { if f.battle.units[i].hp > 0 { f.scene.actors[i].lift = arch((t * 3.0 + i as f32 * 0.3).fract()) * 0.5; } } }).await;
    fight(|f| for a in &mut f.scene.actors { a.lift = 0.0; });
}

async fn perform(r: Report) {
    let id = r.actor;
    fight(|f| { f.hud.say(r.title); f.turn = None; }); // the bars wait for the blow to land
    let first = r.hits.first().copied();
    let act: Task = match (r.style, first) {
        (Style::Strike, Some(h)) => Box::pin(strike(id, h)),
        (Style::Skill(Move::SayNo), Some(h)) => Box::pin(say_no(id, h)),
        (Style::Skill(Move::Kindle), Some(h)) => Box::pin(kindle(id, h)),
        (Style::Skill(Move::Dispatch), _) => Box::pin(dispatch(id, r.hits)),
        (Style::Skill(Move::Flow), _) => Box::pin(flow(id)),
        (Style::Skill(Move::Volley), _) => Box::pin(volley(id, r.hits)),
        (Style::Skill(Move::TableRead), _) => Box::pin(table_read(id, r.hits)),
        (Style::Coffee, Some(h)) => Box::pin(coffee(id, h)),
        (Style::Duck, Some(h)) => Box::pin(rubber_duck(id, h)),
        (Style::Slam, Some(h)) => Box::pin(slam(h)),
        (Style::Grow, _) => Box::pin(grow(r.hits)),
        (Style::ReplyAll, _) => Box::pin(reply_all(r.hits)),
        (Style::Spawn, _) => Box::pin(spawn()),
        _ => Box::pin(guard(id)),
    };
    act.await;
    fight(|f| { f.calm(); f.paint(); f.hud.say(&r.note); });
    if won() { return; }
    settle();
    // the words stay up while the fight goes on, so this is only a breath
    if !r.note.is_empty() { wait(0.5).await; }
}

pub async fn run() -> End {
    let hud = fight(|f| { f.paint(); f.hud.say("Scope Creep blocks the lamp!"); f.hud.clone() });
    enter().await;
    let end = loop {
        if let Some(end) = fight(|f| f.battle.result()) { break end; }
        next().await;
        let Some(id) = fight(|f| { let id = f.battle.tick(crate::run::dt()); f.paint(); id }) else { continue };
        if !id.party() { let r = fight(|f| f.battle.enemy_turn(id)); perform(r).await; continue; }
        sfx(Sfx::Ready);
        fight(|f| { f.turn = Some(id); f.dim.1 = 0.3; f.hue = 0x1a1830; f.paint(); let h = f.home(id); f.at(id).x = h.x - 0.4; f.watch(h + v3(-1.5, 1.2, 0.0), 0.14, 4.0); });
        let c = hud.choose(id).await; // time stands still while you decide
        let Some(c) = c else { return End::Ran };
        let r = fight(|f| { *f.at(id) = f.home(id); f.battle.act(id, c) });
        perform(r).await;
    };
    g().sound.play(None);
    if end == End::Lost {
        house(0.8, 0x14082c);
        wait(0.8).await;
        hud.spoils("Overcommitted", &["Scope Creep has buried the party in tasks.", "Tip: when it swells up, have the Wayfarer Say No."], "", "Wake up in the square").await;
        return end;
    }
    hud.say("");
    finale().await;
    let t = fight(|f| format!("<b>{}</b>turns<b>{}</b>features cut<b>{}</b>biggest hit", f.battle.tally.turns, f.battle.tally.cut, f.battle.tally.best));
    hud.spoils("Shipped", &["Scope Creep is back to a reasonable size: zero.", "You recovered the lamp's spark."], &t, "Light the lamp").await;
    end
}
