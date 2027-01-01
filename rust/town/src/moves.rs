//! How it feels to get around: running, stopping, jumping, what's underfoot, the camera, and how the town answers.
use crate::cast::{Facing, Kind, Who};
use crate::game::*;
use crate::map::*;
use crate::math::*;
use crate::scene::{Actor, Bird, Mote};
use crate::sound::Floor as Under;
use crate::town::{PEOPLE, VENDORS};
use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;

const WALK: f32 = 4.4;
const RUN: f32 = 6.6;

/// Speed of a fresh jump, and how hard the ground pulls: on the way up with the button held, or let go; over the top; and down.
/// A tap clears a crate (1.1) and a long press nearly your own height (2.1).
const JUMP: f32 = 9.2;
fn pull(rise: f32, held: bool) -> f32 { if rise > 1.4 { if held { 21.0 } else { 42.0 } } else if rise > -1.4 { 16.0 } else { 34.0 } }
/// The crouch before take-off: long enough to see, too short to wait for.
const CROUCH: f32 = 0.05;
/// A press this long before landing still counts, and so does one this long after running off an edge.
const EARLY: f32 = 0.14;
const LATE: f32 = 0.1;

#[derive(Clone, Copy)]
struct Leap { /** Since the last press that hasn't been used. */ asked: f32, held: bool, /** Since the ground was last there. */ off: f32, spent: bool, crouch: f32 }
#[derive(Clone, Copy, Default)]
struct Lens { v: V3, /** How far a landing has knocked it down, and how fast. */ dip: f32, sink: f32, /** Extra distance. */ back: f32, /** How long you've stood still. */ rest: f32, t: f32 }

pub struct Moves {
    speed: Cell<(f32, f32)>,
    /// How long they've been on the go: a walk warms up into a run.
    warm: Cell<f32>,
    leap: Cell<Leap>, lens: Cell<Lens>,
    town: Footing,
    /// Who has noticed the visitor, one bit each.
    seen: Cell<u32>,
    /// How many sparks in a row, and how long ago the last one was.
    run: Cell<(usize, f32)>,
}
impl Moves {
    pub fn new(ground: &Ground) -> Moves {
        Moves { speed: Cell::default(), warm: Cell::new(0.0), leap: Cell::new(Leap { asked: 9.0, held: false, off: 0.0, spent: false, crouch: 0.0 }), lens: Cell::default(), town: Footing::new(ground), seen: Cell::new(0), run: Cell::new((0, 9.0)) }
    }
    /// Standing somewhere new, from a standstill.
    pub fn reset(&self) {
        self.speed.set((0.0, 0.0));
        self.warm.set(0.0);
        self.lens.set(Lens { back: self.lens.get().back, ..Lens::default() });
        hero(|h| (h.lift, h.rise, h.lean, h.skid) = (0.0, 0.0, 0.0, 0.0));
    }
}
/// Birds on the pier and the quay.
const GULLS: [(f32, f32); 8] = [(-1.0, 7.4), (0.7, 8.2), (0.2, 11.6), (-8.0, 4.9), (7.6, 4.7), (8.5, 4.9), (17.6, -0.1), (-2.4, 4.9)];
/// Sparks in the air: beside the basin, along the quay, down the dock, by the oak, and above the barrels and crates.
const MOTES: [(f32, f32, f32); 15] = [
    (-1.6, 3.1, 1.3), (1.6, 3.1, 1.3), (-9.9, 2.9, 4.2), (-8.4, 3.7, 4.2), (-6.9, 2.9, 4.2), (7.0, 2.9, 4.5), (8.4, 3.7, 4.5), (9.8, 2.9, 4.5),
    (15.0, 2.9, 0.1), (16.2, 3.7, 0.1), (17.4, 2.9, 0.1), (-12.3, 2.9, -1.0), (-13.6, 3.6, -0.6), (-8.05, 4.4, 5.0), (14.5, 4.4, -2.2),
];
pub fn gulls() -> Vec<Bird> { GULLS.iter().map(|&(x, z)| Bird::new(x, 0.0, z)).collect() }
pub fn motes() -> Vec<Mote> { MOTES.iter().map(|&(x, y, z)| Mote { at: v3(x, y, z), gone: -1.0 }).collect() }

// ---------------------------------------------------------------- underfoot
/// Radius of the basin's rim, which comes to a ridge.
const RIM: f32 = 1.72;
/// How high a step you take without jumping, once you're off the ground.
const STEP: f32 = 0.34;

/// What there is to stand on in town: its floors, and the things low enough to hop onto.
struct Footing { ground: Ground, /** The same with those things out of the way. */ over: Ground, tops: Vec<(Rect, f32)> }
impl Footing {
    fn new(ground: &Ground) -> Footing {
        // barrels on the quay, a crate and a barrel on the dock, and every counter
        let mut tops = vec![(rect(-8.5, -7.6, 4.6, 5.4), 0.92), (rect(13.7, 14.5, -2.6, -1.9), 0.64), (rect(14.5, 15.3, -2.6, -1.9), 0.92)];
        tops.extend(VENDORS.iter().map(|v| (v.x, v.z + CART_AHEAD)).map(|(x, z)| (rect(x - CART.0 / 2.0, x + CART.0 / 2.0, z - CART.1 / 2.0, z + CART.1 / 2.0), 0.69)));
        let mut over = ground.clone();
        over.blocks.retain(|b| !tops.iter().any(|(t, _)| b.x0 < t.x1 && b.x1 > t.x0 && b.z0 < t.z1 && b.z1 > t.z0));
        for r in &mut over.rounds { if (r.x, r.z) == (0.0, 0.0) { r.r = 0.5; } } // of the basin, only the pillar in the middle
        Footing { ground: ground.clone(), over, tops }
    }
    /// Something to stand on that isn't the town's own floor.
    fn top(&self, x: f32, z: f32) -> Option<f32> {
        let r = x.hypot(z);
        if r < RIM + 0.2 { return Some(if r < RIM - 0.2 { 0.08 } else { 0.69 - (r - RIM).abs() * 2.2 }); }
        self.tops.iter().filter(|(t, _)| x > t.x0 - 0.2 && x < t.x1 + 0.2 && z > t.z0 - 0.2 && z < t.z1 + 0.2).map(|t| t.1).reduce(f32::max)
    }
    fn height(&self, x: f32, z: f32) -> f32 { self.top(x, z).unwrap_or(0.0).max(self.ground.height(x, z)) }
    /// On the ground the town's own walls decide. In the air, or up on something, anything no higher than your feet can be stood on.
    fn tread(&self, p: V3, feet: f32, air: bool, step: (f32, f32), crowd: &[Solid]) -> (f32, f32) {
        if !air && self.top(p.x, p.z).is_none() && self.ground.can_stand(p.x, p.z, &[]) { return self.ground.walk(p.x, p.z, step.0, step.1, crowd); }
        [step, (step.0, 0.0), (0.0, step.1)].into_iter().map(|s| self.over.walk(p.x, p.z, s.0, s.1, crowd)).find(|t| self.height(t.0, t.1) < feet + STEP).unwrap_or((p.x, p.z))
    }
    /// The nearest ground to step down to, for anyone who isn't on it.
    fn way_down(&self, p: V3, to: (f32, f32)) -> Option<(f32, f32)> {
        if self.ground.can_stand(p.x, p.z, &[]) { return None; }
        let far = |q: &(f32, f32)| (q.0 - p.x).hypot(q.1 - p.z) + 0.3 * (q.0 - to.0).hypot(q.1 - to.1);
        (0..60).map(|i| { let (a, r) = (i as f32 * TAU / 12.0, 0.5 + (i / 12) as f32 * 0.5); (p.x + a.sin() * r, p.z + a.cos() * r) })
            .filter(|q| self.ground.can_stand(q.0, q.1, &[])).min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}
fn floor(x: f32, z: f32) -> f32 { if here().is_some() { ground(|g| g.height(x, z)) } else { g().moves.town.height(x, z) } }
fn under(p: V3) -> Under {
    let r = p.x.hypot(p.z);
    if here().is_some() { Under::Stone }
    else if r < RIM - 0.2 { Under::Water }
    else if p.z > PIER.z0 || p.x > DOCK.x0 || (r > 2.0 && g().moves.town.top(p.x, p.z).is_some()) { Under::Wood }
    else { Under::Stone }
}
/// Somewhere to start from, for anyone up on something who wants to walk away.
pub fn way_down(p: V3, to: (f32, f32)) -> Option<(f32, f32)> { if here().is_some() { None } else { g().moves.town.way_down(p, to) } }

// ---------------------------------------------------------------- jumping
pub fn press() { let m = &g().moves; m.leap.set(Leap { asked: 0.0, held: true, ..m.leap.get() }); }
pub fn release() { let m = &g().moves; m.leap.set(Leap { held: false, ..m.leap.get() }); }
fn leap(dt: f32) {
    let m = &g().moves;
    let mut j = m.leap.get();
    let (air, sprung) = hero(|h| (h.rise != 0.0, h.crouch > 0.0));
    j.asked += dt;
    (j.off, j.spent) = if air { (j.off + dt, j.spent) } else { (0.0, false) };
    let mut go = false;
    if j.crouch > 0.0 { j.crouch -= dt; go = j.crouch <= 0.0; }
    else if j.asked < EARLY && !j.spent && j.off < LATE {
        j.asked = 9.0;
        if air || sprung { go = true; } // already bent from landing: straight back up
        else { j.crouch = CROUCH; hero(|h| { h.crouch = CROUCH + 0.02; h.nudge(-5.0); }); }
    }
    if go {
        j.spent = true;
        hero(|h| { h.crouch = 0.0; h.skid = 0.0; h.rise = JUMP; h.nudge(7.0); });
        g().sound.leap();
        kick(4, 0.6);
        cheer_on();
    }
    hero(|h| h.pull = pull(h.rise, j.held));
    m.leap.set(j);
}
const STONE_DUST: u32 = 0xbfae9e;
const WOOD_DUST: u32 = 0xc79f78;
/// Dust, or a splash, going out from the feet.
fn kick(n: usize, hard: f32) {
    let p = hero(|h| h.at);
    let on = under(p);
    scene(|s| match on {
        Under::Water => {
            let at = v3(p.x, 0.36, p.z);
            s.burst(at, &[0x9ff2e6, 0xe4fffb, 0x5fc8c4], 4 + (n as f32 * 5.0 * hard) as usize, 1.5 + hard * 3.6, 10.0, 0.11, 0.3);
            s.ripple(at, 0.7 + hard * 0.7);
        }
        _ => for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * TAU;
            let out = v3(a.sin(), 0.0, a.cos() * 0.6);
            s.puff(p + out * 0.22, out * (1.6 + hard * 1.8), 0.42 + hard * 0.22, if on == Under::Wood { WOOD_DUST } else { STONE_DUST });
        }
    });
}
fn land(speed: f32) {
    let (g, p) = (g(), hero(|h| h.at));
    let hard = (speed / 13.0).min(1.0);
    g.sound.step(under(p), 0.3 + hard * 0.7);
    kick(4 + (hard * 5.0) as usize, hard);
    let mut l = g.moves.lens.get();
    l.sink -= speed * 0.11;
    g.moves.lens.set(l);
    if here().is_some() { return; }
    let mut t = g.town.borrow_mut();
    for b in &mut t.scene.birds { b.startle(p, 3.0 + hard * 2.0); }
    for a in t.scene.actors.iter_mut().filter(|a| (a.at.x - p.x).hypot(a.at.z - p.z) < 1.2 + hard * 1.6) { a.hop(0.8 + hard); }
}

/// Jump through a spark and it rings, each one a note higher while you keep it up.
fn gather(dt: f32) {
    let (g, body) = (g(), hero(|h| h.at + v3(0.0, h.lift + 1.2, 0.0)));
    let (mut n, t) = g.moves.run.get();
    let mut t = t + dt;
    let s = &mut g.town.borrow_mut().scene;
    if let Some(m) = s.motes.iter_mut().find(|m| m.gone < -0.3 && (m.at.x - body.x).abs() < 0.75 && (m.at.y - body.y).abs() < 1.35 && (m.at.z - body.z).abs() < 0.85) {
        m.gone = 12.0;
        let at = m.at;
        n = if t < 3.0 { n + 1 } else { 0 };
        t = 0.0;
        g.sound.chime(n);
        // starting in a ring, so the light never piles up over a face
        for i in 0..12 { let (x, y) = (i as f32 * TAU / 12.0).sin_cos(); s.burst(at + v3(x, y, 0.0) * 0.6, &[[0xffcb6b, 0xff9d45, 0xe08a3c][i % 3]], 1, 1.8, 2.0, 0.08, 0.0); }
    }
    g.moves.run.set((n, t));
}

// ---------------------------------------------------------------- people
fn bouncy(a: &Actor) -> bool { a.who == Who::Bit || a.who.look().kind == Kind::Sqwirl }
/// The young and the sqwirls can't watch someone jump without jumping too.
fn cheer_on() {
    if here().is_some() { return; }
    let p = hero(|h| h.at);
    for a in g().town.borrow_mut().scene.actors.iter_mut().filter(|a| bouncy(a) && (a.at.x - p.x).hypot(a.at.z - p.z) < 3.0) { a.hop(5.0); }
}
/// People look round when someone comes close, say hello once, and go back to what they were doing.
fn people() {
    let m = &g().moves;
    let p = hero(|h| h.at);
    let mut seen = m.seen.get();
    let s = &mut g().town.borrow_mut().scene;
    for b in &mut s.birds { b.startle(p, 1.3 + m.speed.get().0.hypot(m.speed.get().1) * 0.2); }
    for (i, a) in s.actors.iter_mut().enumerate() {
        let (dx, dz, was, bit) = (p.x - a.at.x, p.z - a.at.z, a.facing, 1 << i);
        let d = dx.hypot(dz);
        if d < 2.6 && seen & bit == 0 {
            seen |= bit;
            a.wave = 1.0;
            if bouncy(a) { a.hop(4.0); }
        }
        if d > 4.5 { seen &= !bit; }
        if seen & bit != 0 { a.look(dx, dz); } else {
            // now and then they glance about
            let t = (s.time * 0.09 + i as f32 * 0.37).fract();
            a.facing = if t < 0.07 { Facing::Left } else if t < 0.14 { Facing::Right } else if i < PEOPLE.len() { PEOPLE[i].3 } else { VENDORS[i - PEOPLE.len()].facing };
        }
        if a.facing != was { a.nudge(-1.6); }
    }
    m.seen.set(seen);
}

// ---------------------------------------------------------------- walking
/// Everything about the visitor's own body, once a frame.
pub fn walk_hero(dt: f32) {
    let (g, m) = (g(), &g().moves);
    let busy = g.ui.menu_open();
    let (mut dx, mut dz) = g.keys.borrow().iter().filter_map(|k| way(k)).fold((0.0, 0.0), |a, w| (a.0 + w.0, a.1 + w.1));
    let drag = g.drag.get().and_then(|d| d.way);
    if let Some(w) = drag { (dx, dz) = w; }
    let p = hero(|h| h.at);
    let (mut there, mut left) = (None, None);
    {
        let mut h = g.heading.borrow_mut();
        if let Some(to) = &mut *h {
            let near = g.near.borrow();
            if to.spot.is_some() && near.as_ref().zip(to.spot.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) { there = to.spot.take(); *h = None; }
            else if let Some(&(x, z)) = to.path.first() {
                (dx, dz) = (x - p.x, z - p.z);
                let d = dx.hypot(dz);
                left = Some((d, to.path.len() == 1));
                if d < 0.16 { to.path.remove(0); }
            } else { *h = None; }
        }
    }
    if there.is_some() { halt(dt); return interact(there); }
    if busy { return halt(0.0); }
    leap(dt);

    let (len, (vx, vz)) = (dx.hypot(dz), m.speed.get());
    let (air, mut skid, feet) = hero(|h| (h.rise != 0.0, h.skid > 0.0, h.at.y + h.lift));
    let (go, now) = (len > 0.05, vx.hypot(vz));
    let to = if go { (dx / len, dz / len) } else { (0.0, 0.0) };
    let full = if drag.is_some() { len.min(1.0) } else { 1.0 };
    // a few paces in, a walk becomes a run
    let warm = if go && full > 0.9 && (now > WALK * 0.6 || air) { m.warm.get() + dt } else { 0.0 };
    m.warm.set(warm);
    let top = lerp(WALK, RUN, smooth((warm - 0.3) / 0.35)) * full * if !air && under(p) == Under::Water { 0.65 } else { 1.0 };
    // running feet can't turn or stop on the spot: they slide first
    let along = vx * to.0 + vz * to.1;
    if !air && now > 5.2 && along < now * 0.1 && !skid && left.is_none() {
        skid = true;
        hero(|h| h.skid = 0.13);
        g.sound.step(under(p), 0.5);
        scene(|s| for k in [0.1, 0.3, 0.5] { s.puff(p + v3(vx, 0.0, vz) * (0.05 + k * 0.05), v3(vx, 0.0, vz) * k, 0.45, STONE_DUST); });
    }
    let grip = if air { if go { 7.0 } else { 1.5 } } else if skid { 12.0 } else { 17.0 };
    let e = 1.0 - (-grip * dt).exp();
    let mut v = (lerp(vx, to.0 * top, e), lerp(vz, to.1 * top, e));
    if let Some((d, last)) = left {
        // following a route: always straight at the next corner, easing in at the end
        let s = lerp(now, top, e).min(if last { 1.2 + d * 7.0 } else { RUN }).min(d / dt.max(0.001));
        v = (to.0 * s, to.1 * s);
    }
    if !go && v.0.hypot(v.1) < 0.3 { v = (0.0, 0.0); }
    let want = v.0.hypot(v.1);
    let (x, z) = if want == 0.0 { (p.x, p.z) } else {
        let (step, crowd) = ((v.0 * dt, v.1 * dt), solids());
        if here().is_some() { ground(|g| g.walk(p.x, p.z, step.0, step.1, &crowd)) } else { m.town.tread(p, feet, air, step, &crowd) }
    };
    let moved = (x - p.x).hypot(z - p.z);
    if moved < want * dt * 0.3 {
        let mut h = g.heading.borrow_mut();
        if let Some(to) = &mut *h { to.stuck += dt; if to.stuck > 0.4 { *h = None; } }
    }
    // whatever they ran into takes that much speed away
    if moved < want * dt * 0.8 && dt > 0.0 { v = ((x - p.x) / dt, (z - p.z) / dt); }
    m.speed.set(v);

    let y = floor(x, z);
    let (foot, landed) = hero(|h| {
        let drop = h.at.y - y;
        h.at = v3(x, y, z);
        if h.rise != 0.0 { h.lift = (h.lift + drop).max(0.0); } else if drop > 0.2 { h.lift = drop; h.rise = -0.01; }
        if go && !(skid && along < 0.0) {
            let was = h.facing;
            h.look(dx, dz);
            if h.facing != was && !air { h.nudge(-1.8); }
        }
        let lean = (v.0 * 0.011 + (to.0 * top - v.0) * 0.016).clamp(-0.12, 0.12);
        h.lean = lerp(h.lean, lean, (dt * 16.0).min(1.0));
        h.update(dt, moved > 1.2 * dt);
        (std::mem::take(&mut h.step), std::mem::take(&mut h.landed))
    });
    if landed > 0.0 { land(landed); }
    if foot { tap(v); }
    if moved > 0.0005 { g.ui.welcome(); }
    if here().is_none() { people(); gather(dt); shade(); }
}
/// The lamps are set afresh every frame. One you jump right up to dims, or it would bleach your face.
fn shade() {
    let (head, lift) = hero(|h| (h.at + v3(0.0, h.lift + 1.6, 0.0), h.lift));
    for l in g().town.borrow_mut().scene.lights.iter_mut().filter(|l| l.reach < 20.0) {
        let near = ((l.at - head).len() / 2.4).min(1.0);
        l.power *= lerp(1.0, near * near, (lift * 2.0).min(1.0));
    }
}
/// One footfall.
fn tap(v: (f32, f32)) {
    let p = hero(|h| h.at);
    let (fast, on) = (v.0.hypot(v.1) > 5.3, under(p));
    g().sound.step(on, if fast { 0.16 } else { 0.05 });
    if on == Under::Water { kick(1, 0.15); }
    else if fast { scene(|s| s.puff(p - v3(v.0, 0.0, v.1) * 0.04, v3(v.0, 0.0, v.1) * -0.12, 0.36, if on == Under::Wood { WOOD_DUST } else { STONE_DUST })); }
}
/// The visitor stands still, but still falls and breathes.
pub fn halt(dt: f32) {
    let m = &g().moves;
    m.speed.set((0.0, 0.0));
    m.leap.set(Leap { asked: 9.0, crouch: 0.0, ..m.leap.get() });
    let landed = hero(|h| { h.pull = pull(h.rise, false); h.lean *= 1.0 - (dt * 14.0).min(1.0); let going = h.going; h.update(dt, going); std::mem::take(&mut h.landed) });
    if landed > 0.0 { land(landed); }
}

// ---------------------------------------------------------------- the camera
/// Where the camera sits: a little ahead of where you're going, back when you run, in when you rest.
pub fn follow(dt: f32, tall: bool, sink: f32) -> (V3, V3) {
    let (g, m) = (g(), &g().moves);
    let (mut c, at, still) = (m.lens.get(), g.lead.get(), g.ui.still.get());
    let (v, (p, lift)) = (m.speed.get(), hero(|h| (h.at, h.lift)));
    let pace = v.0.hypot(v.1) / RUN;
    // a weight on a soft spring: it eases away and eases in, and never snaps
    let to = p + v3(v.0 * 0.5, lift * 0.16, v.1 * 0.42);
    let k = 7.0;
    c.v = c.v + ((to - at) * (k * k) - c.v * (2.0 * k)) * dt;
    let at = at + c.v * dt;
    g.lead.set(at);
    c.t += dt;
    c.rest = if pace > 0.05 || g.mode.get() != Mode::Walk { 0.0 } else { c.rest + dt };
    c.back = lerp(c.back, if still { 0.0 } else { pace * 0.9 - smooth((c.rest - 2.5) / 4.0) * 1.3 }, (dt * 1.8).min(1.0));
    c.sink -= (c.dip * 260.0 + c.sink * 20.0) * dt;
    c.dip += c.sink * dt;
    m.lens.set(c);
    let (dip, sway) = if still { (0.0, 0.0) } else { (c.dip, 1.0) };
    let eye = v3(at.x + (c.t * 0.43).sin() * 0.07 * sway, at.y + 5.7 + c.back * 0.25 + (c.t * 0.61).sin() * 0.05 * sway - sink * 0.4 + dip, at.z + if tall { 18.5 } else { 15.5 } + c.back);
    (eye, v3(at.x, at.y + 1.75 - sink + dip, at.z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels::Rng;
    /// How high a jump goes and how long it lasts, with the button held for this long.
    fn jump(hold: f32, fps: f32) -> (f32, f32) {
        let (mut a, mut top, mut t) = (Actor::new(Who::Wayfarer, V3::default(), Facing::Down), 0.0f32, 0.0);
        a.rise = JUMP;
        while a.rise != 0.0 { a.pull = pull(a.rise, t < hold); a.update(1.0 / fps, false); t += 1.0 / fps; top = top.max(a.lift); }
        (top, t)
    }
    #[test]
    fn a_tap_reaches_a_crate_and_a_long_press_goes_twice_as_high() {
        for fps in [30.0, 60.0, 120.0] {
            let (tap, held) = (jump(0.05, fps), jump(1.0, fps));
            assert!(tap.0 > 0.95 && tap.0 < 1.5 && tap.1 < 0.7, "{fps}: {tap:?}");
            assert!(held.0 > 1.9 && held.0 < 2.5 && held.1 < 1.0, "{fps}: {held:?}");
        }
    }
    #[test]
    fn a_landing_settles_within_half_a_second() {
        let mut a = Actor::new(Who::Wayfarer, V3::default(), Facing::Down);
        a.hop(6.0);
        for _ in 0..30 { a.update(1.0 / 60.0, false); }
        assert!(a.rise == 0.0 && a.landed > 4.0);
        for _ in 0..30 { a.update(1.0 / 60.0, false); }
        assert!(a.height() > 0.98 && a.height() < 1.02, "{}", a.height());
    }
    /// Leap about at random, then walk away from wherever that ended.
    #[test]
    fn wherever_you_jump_you_can_walk_away_again() {
        let (t, mut r) = (Footing::new(&crate::town::ground()), Rng(4));
        let mut perched = 0;
        for (i, (top, _)) in t.tops.iter().enumerate().cycle().take(600) {
            let mut p = if i % 3 == 0 { v3(0.0, 0.0, 3.0) } else { v3((top.x0 + top.x1) / 2.0, 0.0, top.z1 + 0.6) };
            if !t.ground.can_stand(p.x, p.z, &[]) { continue; }
            let aim = if i % 3 == 0 { 0.0 } else { (top.x0 + top.x1) / 2.0 - p.x } + r.both() * 0.6;
            for k in 0..60 {
                let lift = ((k as f32 / 50.0).min(1.0) * std::f32::consts::PI).sin() * 1.6;
                let feet = t.height(p.x, p.z).max(lift);
                let (x, z) = t.tread(p, feet, lift > 0.01, (aim * 0.03, -0.05 * r.next()), &[]);
                p = v3(x, t.height(x, z), z);
                assert!(t.ground.floors.iter().any(|f| x >= f.on.x0 && x <= f.on.x1 && z >= f.on.z0 && z <= f.on.z1), "{p:?}");
            }
            perched += t.top(p.x, p.z).is_some() as i32;
            let Some(to) = t.way_down(p, (0.0, 3.4)) else { continue };
            for _ in 0..80 {
                let (dx, dz) = (to.0 - p.x, to.1 - p.z);
                let d = dx.hypot(dz).max(0.06);
                let (x, z) = t.tread(p, p.y, false, (dx / d * 0.06, dz / d * 0.06), &[]);
                p = v3(x, t.height(x, z), z);
                if t.ground.can_stand(x, z, &[]) { break; }
            }
            assert!(t.ground.can_stand(p.x, p.z, &[]), "stuck at {p:?} heading for {to:?}");
        }
        assert!(perched > 100, "{perched}");
    }
}
