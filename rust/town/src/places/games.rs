use super::Place;
use super::play::{act, go, part, say, script, tell, travel, tween, unless, wait, who, wrap};
use super::rules::*;
use crate::cast::{Facing, Pose, Who};
use crate::game::g;
use crate::kit::*;
use crate::map::*;
use crate::math::*;
use crate::mesh::*;
use crate::run::spawn_here;
use crate::sound::Sfx;
use std::cell::Cell;
use std::rc::Rc;

// ---------------------------------------------------------------- SQWIRLD: a race for acorns up an oak
pub const SQWIRLD: Place = Place { slug: "sqwirld", sub: "Partway up one giant oak", feel: Feel { sky: 0xb8d0a8, ground: 0x5a4630, ambient: 1.6, key: 0xffd08a, power: 1.7, fog: 0x6a7a70 }, build: sqwirld };
const BURR: Voice = Voice(Some(Who::Burr), "Burr", 1260.0);
const HOMES: [(f32, f32); 11] = [(-7.2, -1.6), (-6.0, 0.2), (-7.2, 1.8), (-2.4, -1.8), (-2.3, 1.6), (-0.2, 0.3), (2.4, -1.9), (2.3, 2.5), (6.4, -1.7), (7.8, 0.0), (6.4, 1.8)];
/// An acorn: its part, its glow, and whether it's still there to take.
struct Nut { x: f32, z: f32, part: usize, glow: usize, left: Cell<bool> }
struct Race { nuts: Vec<Nut>, burr: usize, mine: Cell<usize>, theirs: Cell<usize>, on: Cell<bool>, won: Cell<bool> }

fn sqwirld(k: &mut Kit) {
    let (nut, cup) = (paint(0xd08a3c), paint(0x5c3d2a));
    // the trunk goes up, and keeps going
    k.cyl(BARK, 0.0, -4.0, -7.4, 4.4, 3.6, 16.0, 14);
    for i in 0..14 {
        let a = -0.2 + i as f32 / 13.0 * 3.5;
        k.boxy(if i % 2 == 1 { DARKWOOD } else { BARK }, a.cos() * 4.0, -4.0, -7.4 + a.sin() * 4.0, 0.5, 15.0, 0.4, -a);
    }
    for (x, y) in [(-1.8, 2.6), (1.6, 3.8), (0.1, 5.6)] { k.cyl(DARKWOOD, x, y - 0.1, -3.6, 0.5, 0.5, 0.9, 8); k.cube(GLOW_WINDOW, x, y + 0.1, -3.12, 0.5, 0.6, 0.1); }
    k.cube(DARKWOOD, 0.0, 0.0, -3.35, 1.3, 1.9, 0.3);
    k.cube(GLOW_WINDOW, 0.0, 1.1, -3.2, 0.4, 0.4, 0.1);
    k.block(-4.4, 4.4, -9.0, -3.05);
    // three boughs: one flat, one low, one high
    k.floor(BARK, rect(-3.4, 3.4, -3.4, 3.6), 0.0, 0.7);
    k.floor(BARK, rect(-8.0, -5.0, -2.6, 2.6), 1.2, 0.7);
    k.ramp(PLANK, Floor { on: rect(-5.05, -3.35, -1.5, 0.3), y: 1.2, to: 0.0, ramp: Ramp::AlongX }, 0.2);
    k.floor(BARK, rect(5.6, 8.6, -2.6, 2.6), 1.6, 0.7);
    k.ramp(PLANK, Floor { on: rect(3.35, 5.65, -0.4, 1.4), y: 0.0, to: 1.6, ramp: Ramp::AlongX }, 0.2);
    for (x, y) in [(-6.5, 0.6), (7.1, 1.0)] { k.cyl(BARK, x * 0.8, y - 1.4, -3.6, 1.0, 0.8, 1.6, 8); }
    for (x, y, z, s, n) in [(-7.4, 3.9, -4.2, 1.5, 28), (-5.4, 5.6, -5.0, 2.0, 40), (7.8, 4.2, -4.2, 1.5, 28), (5.6, 5.9, -5.0, 2.0, 40), (-9.2, 0.6, 1.0, 0.9, 12), (9.8, 0.9, 1.2, 0.9, 12), (-2.6, 7.4, -4.8, 1.7, 30), (3.0, 7.6, -4.8, 1.7, 30)] {
        k.canopy(x, y, z, s, n, 0x4a8560, if x > 5.0 { 0xe0a84c } else { 0xd0cc62 }, 1.0);
    }
    for (x, y, z) in [(-3.3, -0.5, 2.6), (3.4, -0.5, 3.0), (-6.6, 0.5, 2.6), (7.2, 0.9, 2.6), (-3.2, 0.1, -3.0), (3.2, 0.1, -3.0)] { k.canopy(x, y, z, 0.5, 7, 0x4a8560, 0xc8c85c, 0.6); }
    for (x0, y0, x1, y1) in [(-3.0, 2.0, -8.0, 3.4), (3.0, 2.4, 8.2, 3.8)] {
        let (dx, dy): (f32, f32) = (x1 - x0, y1 - y0);
        let (len, lean) = (dx.hypot(dy), dy.atan2(dx) - std::f32::consts::FRAC_PI_2);
        k.m().with(Pose3::at((x0 + x1) / 2.0, (y0 + y1) / 2.0, -5.2).then(Pose3::rot_z(lean)), |m| m.cyl(BARK, 0.0, -len / 2.0, 0.0, 0.5, 0.22, len, 7));
    }
    k.gangway(3.6, 2.4);
    k.lamp(0.0, 2.4, -2.4, 0xffb45c, 18.0, 10.0);
    k.lamp(-6.4, 3.4, -1.4, 0xffc870, 14.0, 8.0);
    k.lamp(7.0, 3.8, -1.4, 0xffc870, 14.0, 8.0);
    let nuts = HOMES.iter().enumerate().map(|(i, &(x, z))| {
        let y = k.ground.height(x, z);
        let part = k.prop(x, y + 0.5, z, |m| { m.cyl(nut, 0.0, -0.1, 0.0, 0.1, 0.24, 0.24, 8); m.cyl(nut, 0.0, 0.1, 0.0, 0.24, 0.2, 0.2, 8); m.cyl(cup, 0.0, 0.28, 0.0, 0.29, 0.16, 0.14, 8); m.cube(cup, 0.0, 0.4, 0.0, 0.07, 0.14, 0.07); });
        k.sc().parts[part].shown = false;
        let glow = k.glow(x, y + 0.5, z, 0xffcb6b, 1.6, 0.0);
        let mut c = i as f32;
        k.tick(move |dt| {
            c += dt;
            let y = y + 0.5 + (c * 2.4).sin() * 0.09;
            crate::kit::part(part, |p| p.at = Pose3::at(x, y, z).then(Pose3::rot_y(c)));
        });
        Nut { x, z, part, glow, left: Cell::new(false) }
    }).collect();
    let burr = k.person(Who::Burr, 1.7, -1.0, Facing::Down);
    let r = Rc::new(Race { nuts, burr, mine: Cell::new(0), theirs: Cell::new(0), on: Cell::new(false), won: Cell::new(false) });
    for (i, &(x, z)) in HOMES.iter().enumerate() { let r = r.clone(); k.step(x, z, 0.75, move || take(&r, i, true)); }
    k.aim("Someone has to be the top sqwirl");
    k.meet(burr, "Talk to Burr", 1.7, unless!(r, r.on.get()), script!(r, {
        if r.won.get() {
            if say(&BURR, "Best of three?", &["You're on", "I'm retiring undefeated"]).await == 0 { race(r).await; }
            return;
        }
        tell(&BURR, &["Hey. Hey! This is my bough. Those are my acorns. That's my view."]).await;
        if say(&BURR, "Eleven acorns. Whoever grabs the most is top sqwirl. Scared?", &["Ready", "A little"]).await == 0 { race(r).await; }
    }));
}
fn take(r: &Rc<Race>, i: usize, you: bool) {
    let n = &r.nuts[i];
    if !n.left.get() || !r.on.get() { return; }
    n.left.set(false);
    part(n.part, &mut |p| p.shown = false);
    shine(n.glow, 0.0);
    let score = if you { &r.mine } else { &r.theirs };
    score.set(score.get() + 1);
    if you { chime(score.get()); } else { g().sound.blip(420.0); }
    let colors: &[u32] = if you { &[0xffcb6b, 0xfff1c4] } else { &[0x8d8fa0, 0xc8cad4] };
    cheer(n.x, k().ground.height(n.x, n.z) + 0.8, n.z, colors, 14);
    aim(format!("You {}, Burr {}", r.mine.get(), r.theirs.get()));
    if r.nuts.iter().all(|n| !n.left.get()) { r.on.set(false); act(task(result(r.clone()))); }
}
/// Burr goes for whichever acorn is nearest.
async fn rival(r: Rc<Race>) {
    while r.on.get() {
        let (x, z) = at(r.burr);
        let far = |i: &usize| (r.nuts[*i].x - x).hypot(r.nuts[*i].z - z);
        let Some(i) = (0..r.nuts.len()).filter(|i| r.nuts[*i].left.get()).min_by(|a, b| far(a).total_cmp(&far(b))) else { return };
        travel(r.burr, r.nuts[i].x, r.nuts[i].z, 2.75).await;
        take(&r, i, false);
        wait(0.35).await;
    }
}
async fn race(r: Rc<Race>) {
    r.mine.set(0);
    r.theirs.set(0);
    for n in &r.nuts { n.left.set(true); part(n.part, &mut |p| p.shown = true); shine(n.glow, 0.35); }
    for t in ["Three", "Two", "One"] { sfx(Sfx::Tick); aim(t); g().ui.announce(t); wait(0.45).await; }
    sfx(Sfx::Ready);
    r.on.set(true);
    aim("Get more acorns than Burr");
    spawn_here(rival(r));
}
async fn result(r: Rc<Race>) {
    let (h, b) = (at(HERO), at(r.burr));
    who(r.burr, &mut |a| a.look(h.0 - b.0, h.1 - b.1));
    let (mine, theirs) = (r.mine.get(), r.theirs.get());
    if mine > theirs {
        r.won.set(true);
        say(&BURR, &format!("{mine} to {theirs}. I slipped. There was a leaf. Everyone saw the leaf."), &[]).await;
        return wrap(&BURR, "Fine. Tonight YOU'RE top sqwirl. The whole tree is at sqwirld.com, it's free, it runs in one tab, and there are monsters further up. I'd start climbing.").await;
    }
    say(&BURR, &format!("{theirs} to {mine}! Top sqwirl! Tell the tree! Tell the NEXT tree!"), &[]).await;
    if say(&BURR, "You can have another go. I'm generous in victory.", &["Again", "Let me breathe"]).await == 0 { race(r).await; }
    else { aim("Challenge Burr when you're ready"); }
}

// ---------------------------------------------------------------- Open Tactics: get behind the knight
pub const TACTICS: Place = Place { slug: "open-tactics", sub: "A courtyard, a knight, three turns", feel: Feel { sky: 0xc0b8c8, ground: 0x5a4a48, ambient: 1.45, key: 0xffc890, power: 1.8, ..FEEL }, build: tactics };
const ROE: Voice = Voice(Some(Who::Roe), "Castellan Roe", 420.0);
const T: f32 = 1.35;
const CZ: f32 = -0.7;
const STEP: f32 = 0.38;
struct Bout { knight: usize, dial: usize, tag: usize, hp: Cell<i32>, turn: Cell<i32>, facing: Cell<Side>, on: Cell<bool>, tries: Cell<i32>, won: Cell<bool> }

fn tactics(k: &mut Kit) {
    k.platform(COBBLE, 7.0, -4.2, 3.6);
    let (mark, danger) = (glow_paint(0x6fe0cf, 1.1), glow_paint(0xff8a5c, 1.2));
    for (j, row) in BOARD.iter().enumerate() {
        for (i, h) in row.iter().enumerate() {
            let (x, z, h) = ((i as f32 - 2.0) * T, CZ + (j as f32 - 2.0) * T, *h as f32 * STEP);
            let s = if (i + j) % 2 == 1 { PALE } else { ASHLAR };
            if h > 0.0 { k.floor(s, rect(x - T / 2.0, x + T / 2.0, z - T / 2.0, z + T / 2.0), h, h); } else { k.cube(s, x, 0.0, z, T - 0.04, 0.03, T - 0.04); }
        }
    }
    for s in [-1.0, 1.0] {
        let x = s * 5.6;
        k.cube(ASHLAR, x, 0.0, -3.5, 1.4, 3.4, 1.0);
        k.cube(PALE, x, 3.4, -3.5, 1.6, 0.24, 1.2);
        for d in [-0.55, 0.0, 0.55] { k.cube(PALE, x + d, 3.6, -3.5, 0.34, 0.4, 1.1); }
        k.cube(ROOF_RED, x, 1.0, -2.95, 0.8, 1.9, 0.06);
        k.block(x - 0.8, x + 0.8, -4.2, -2.9);
        k.lantern(s * 4.6, 2.4, -2.4, 0xffa04d, 16.0, 9.0);
        k.cube(GLOW_WARM, s * 4.75, 2.1, -3.1, 0.24, 0.34, 0.24);
    }
    let knight = k.small(Who::Knight, 0.0, CZ, Facing::Down, 1.12);
    let roe = k.person(Who::Roe, -4.9, 1.6, Facing::Right);
    let dial = k.prop(0.0, STEP + 0.05, CZ, |m| { m.cube(danger, 0.0, 0.0, 0.72, 0.5, 0.05, 0.16); m.cube(danger, 0.0, 0.0, 0.86, 0.26, 0.05, 0.14); });
    let tag = k.label("Talk to Roe", 0.0, 3.35, CZ, 30.0);
    let b = Rc::new(Bout { knight, dial, tag, hp: Cell::new(KNIGHT_HP), turn: Cell::new(0), facing: Cell::new(Side::South), on: Cell::new(false), tries: Cell::new(0), won: Cell::new(false) });
    for side in Side::ALL {
        let ((dx, dz), climb) = (side.way(), side.climb());
        let (x, z) = (dx * T, CZ + dz * T);
        let y = k.ground.height(x, z) + 0.02;
        for (a, c, w, d) in [(0.0, -0.55, 1.1, 0.07), (0.0, 0.55, 1.1, 0.07), (-0.55, 0.0, 0.07, 1.1), (0.55, 0.0, 0.07, 1.1)] { k.cube(mark, x + a, y, z + c, w, 0.03, d); }
        let ground = if climb > 0 { "high ground" } else if climb < 0 { "low ground" } else { "level" };
        k.spot(side.name(), x, z, 0.62, &format!("Strike from the {} ({ground})", side.name()), unless!(b, !b.on.get()), script!(b, i = side as usize, { strike(b, Side::ALL[i]).await }));
    }
    k.aim("Talk to Castellan Roe");
    k.meet(roe, "Talk to Castellan Roe", 1.7, None, script!(b, {
        if b.on.get() { tell(&ROE, &["From behind, a blow counts double. From the high tile it counts a quarter more. He turns to face whoever hit him last."]).await; return; }
        if !b.won.get() {
            tell(&ROE, &[
                "Ah. New recruit? No? You're holding a lantern like a recruit.",
                "Three turns, one knight. Stand on a marked tile and strike. A blow from behind counts double. High ground adds a quarter, low ground takes one away.",
                "After every blow he turns to face you. Do with that what you will.",
            ]).await;
        } else if say(&ROE, "Again? He'd like that. He's been polishing.", &["Set the board", "No, thank you"]).await == 1 { return; }
        begin(&b);
    }));
}
fn caption(b: &Bout, t: &str) { relabel(b.tag, t, 30.0); }
fn face(b: &Bout, s: Side) {
    b.facing.set(s);
    let (dx, dz) = s.way();
    who(b.knight, &mut |a| a.look(dx, dz));
    part(b.dial, &mut |p| p.at = Pose3::at(0.0, STEP + 0.05, CZ).then(Pose3::rot_y(dx.atan2(dz))));
}
fn status(b: &Bout) {
    let left = KNIGHT_TURNS - b.turn.get();
    caption(b, &format!("{} HP   Turn {} of {KNIGHT_TURNS}", b.hp.get(), b.turn.get() + 1));
    aim(format!("{left} turn{} left. Find his back", if left == 1 { "" } else { "s" }));
}
fn begin(b: &Bout) { b.hp.set(KNIGHT_HP); b.turn.set(0); b.on.set(true); face(b, Side::South); status(b); }
async fn strike(b: Rc<Bout>, side: Side) {
    let (dx, dz) = side.way();
    go(HERO, dx * T, CZ + dz * T, 4.0).await;
    who(HERO, &mut |h| { h.look(-dx, -dz); h.pose = Pose::Ready; });
    wait(0.22).await;
    let (damage, spot) = blow(side, b.facing.get(), side.climb());
    let back = spot == "back";
    who(HERO, &mut |h| h.pose = Pose::Strike);
    who(b.knight, &mut |a| a.pose = Pose::Hurt);
    sfx(if back { Sfx::Crit } else { Sfx::Hit });
    let (colors, n): (&[u32], _) = if back { (&[0xffe08a, 0xff8a5c], 34) } else { (&[0xffffff, 0x8f9db0], 16) };
    cheer(0.0, 1.6 + STEP, CZ, colors, n);
    b.hp.set((b.hp.get() - damage).max(0));
    caption(&b, &format!("{damage}, from the {spot}"));
    wait(0.9).await;
    for i in [HERO, b.knight] { who(i, &mut |a| a.pose = Pose::Stand); }
    b.turn.set(b.turn.get() + 1);
    if b.hp.get() == 0 { return finish(b, true).await; }
    face(&b, side);
    sfx(Sfx::Tick);
    if b.turn.get() >= KNIGHT_TURNS { return finish(b, false).await; }
    status(&b);
}
async fn finish(b: Rc<Bout>, ok: bool) {
    const IRON: Voice = Voice(Some(Who::Knight), "Practice Knight", 180.0);
    b.on.set(false);
    b.tries.set(b.tries.get() + 1);
    if ok {
        b.won.set(true);
        caption(&b, "0 HP");
        who(b.knight, &mut |a| a.pose = Pose::Cheer);
        tell(&IRON, &["Defeated. Excellent. I shall tell the other suit of armour."]).await;
        return wrap(&ROE, "He always turns to face the last blow, so you made him turn. That's Open Tactics: where you stand, how high, and which way everyone's looking. You can play the real one from here.").await;
    }
    let hp = b.hp.get();
    caption(&b, &format!("{hp} HP left"));
    say(&IRON, &format!("I still have {hp} HP and all of my dignity."), &[]).await;
    say(&ROE, if b.tries.get() > 1 { "Hit his back. He'll turn to face you. So now his back is on the other side, isn't it?" } else { "Watch the orange mark by his feet. That's where he's looking. You want to be where it isn't." }, &[]).await;
    if say(&ROE, "Set the board again?", &["Again", "Not yet"]).await == 0 { begin(&b); } else { aim("Talk to Roe to try again"); }
}

// ---------------------------------------------------------------- FLUFFA: three past the otter
pub const FLUFFA: Place = Place { slug: "fluffa", sub: "A small pitch and a large otter", feel: Feel { sky: 0xbcd4c4, ground: 0x4c5a38, ambient: 1.6, key: 0xffe0a0, power: 1.9, fog: 0x7c9a94 }, build: fluffa };
const TANSY: Voice = Voice(Some(Who::Tansy), "Tansy", 940.0);
const HOLT: Voice = Voice(Some(Who::Holt), "Holt", 360.0);
const LINE: f32 = -3.3;
const SPOT: (f32, f32) = (0.0, 1.5);
const GOALS: i32 = 3;
struct Match { ball: usize, holt: usize, tansy: usize, board: usize, crowd: Vec<usize>, clock: Cell<f32>, goals: Cell<i32>, saves: Cell<i32>, on: Cell<bool>, busy: Cell<bool>, won: Cell<bool> }

fn fluffa(k: &mut Kit) {
    let (grass, stripe, chalk, net) = (paint(0x5f9a4c), paint(0x6dab56), paint(0xf4f0e2), paint(0xd4dcd8));
    k.platform(ASHLAR, 7.2, -5.4, 4.2);
    k.cube(grass, 0.0, 0.0, -0.6, 13.2, 0.03, 8.8);
    for i in 0..5 { k.cube(stripe, 0.0, 0.03, -4.2 + i as f32 * 1.76, 13.2, 0.01, 0.88); }
    // chalk: the goal line, the box, the spot
    k.cube(chalk, 0.0, 0.04, LINE, 12.6, 0.02, 0.09);
    for s in [-1.0, 1.0] { k.cube(chalk, s * 4.6, 0.04, LINE + 1.7, 0.09, 0.02, 3.4); }
    k.cube(chalk, 0.0, 0.04, LINE + 3.4, 9.3, 0.02, 0.09);
    k.cyl(chalk, SPOT.0, 0.03, SPOT.1, 0.13, 0.13, 0.03, 10);
    // the goal
    for s in [-1.0, 1.0] { k.cyl(chalk, s * 3.1, 0.0, LINE, 0.09, 0.09, 2.3, 8); k.cube(chalk, s * 3.1, 0.0, LINE - 1.2, 0.06, 1.3, 0.06); k.round(s * 3.1, LINE, 0.15); }
    k.cube(chalk, 0.0, 2.24, LINE, 6.36, 0.15, 0.15);
    for i in 0..13 { k.cube(net, -3.0 + i as f32 * 0.5, 0.0, LINE - 1.25, 0.03, 1.9, 0.03); }
    for i in 0..5 { k.cube(net, 0.0, 0.1 + i as f32 * 0.42, LINE - 1.25, 6.1, 0.03, 0.03); }
    k.block(-3.2, 3.2, LINE - 1.5, LINE - 0.55);
    // hoardings, and a stand of fans who bob up and down
    for (x, t) in [(-4.9, "Nap Time Savings Bank"), (4.9, "Hibernation Holidays")] {
        k.cube(if x < 0.0 { ROOF_BLUE } else { ROOF_RED }, x, 0.0, -4.7, 3.3, 0.8, 0.14);
        k.bare(t, x, 0.42, -4.6, 19.0, "#fff6df");
        k.block(x - 1.7, x + 1.7, -5.4, -4.6);
    }
    let fur = [0xd9702e, 0x8d8fa0, 0xe8d8b8, 0x6b4a34, 0xf2f0ea, 0xc9713a, 0x4a4a55];
    let mut crowd = vec![];
    for s in [-1.0, 1.0] { for i in 0..4 {
        let (x, z) = (s * 6.75, -3.6 + i as f32 * 1.7);
        k.cube(PLANK, x, 0.0, z, 0.8, 0.45, 1.5);
        for j in 0..2 {
            let coat = paint(fur[(i * 2 + j + if s > 0.0 { 3 } else { 0 }) % fur.len()]);
            let tall = (i + j) % 2 == 1;
            crowd.push(k.prop(x, 0.45, z - 0.36 + j as f32 * 0.72, |m| {
                m.ball(coat, 0.27, 8, 6, 3.2);
                m.cyl(coat, 0.0, 0.2, 0.0, 0.2, 0.17, 0.26, 8);
                for e in [-0.11, 0.11] { m.cube(coat, 0.0, 0.42, e, 0.07, if tall { 0.32 } else { 0.12 }, 0.09); }
                for e in [-0.08, 0.08] { m.cube(paint(0x1c2036), -s * 0.18, 0.32, e, 0.05, 0.08, 0.05); }
            }));
        }
    } k.block(s * 6.75 - 0.5, s * 6.75 + 0.5, -4.4, 2.3); }
    for s in [-1.0, 1.0] { k.lantern(s * 6.75, 3.6, -4.7, 0xfff0c8, 20.0, 12.0); k.cyl(DARKWOOD, s * 6.75, 0.0, -4.95, 0.09, 0.07, 3.6, 6); k.cube(GLOW_WINDOW, s * 6.75, 3.5, -4.9, 0.7, 0.4, 0.14); }
    let board = k.label("You 0  Holt 0", 0.0, 3.25, LINE - 0.4, 34.0);
    let (white, patch) = (paint(0xf7f4ea), paint(0x2a2c3a));
    let ball = k.prop(SPOT.0, 0.26, SPOT.1, |m| { m.ball(white, 0.24, 10, 8, 3.2); for (x, y, z) in [(0.0, 0.2, 0.08), (0.17, 0.0, 0.13), (-0.17, 0.02, 0.13), (0.0, -0.15, 0.15), (0.0, 0.03, -0.21)] { m.cube(patch, x, y - 0.05, z, 0.12, 0.1, 0.1); } });
    let holt = k.person(Who::Holt, 0.0, LINE + 0.3, Facing::Down);
    let tansy = k.person(Who::Tansy, -3.7, 1.7, Facing::Right);
    let m = Rc::new(Match { ball, holt, tansy, board, crowd, clock: Cell::new(0.0), goals: Cell::new(0), saves: Cell::new(0), on: Cell::new(false), busy: Cell::new(false), won: Cell::new(false) });
    let r = m.clone();
    let mut c = 0.0;
    k.tick(move |dt| {
        c += dt;
        let loud = if r.busy.get() { 0.2 } else { 0.07 };
        for (i, p) in r.crowd.iter().enumerate() { part(*p, &mut |p| p.at.at.y = 0.45 + ((c * 5.0 + i as f32 * 1.9).sin() * loud).max(0.0)); }
        if !r.on.get() || r.busy.get() { return; }
        r.clock.set(r.clock.get() + dt);
        let (x, was) = (keeper_at(r.clock.get()), at(r.holt).0);
        place(r.holt, x, LINE + 0.3);
        who(r.holt, &mut |a| a.pose = if ((x - was).abs() > 0.012) && (r.clock.get() * 6.0) as i32 % 2 == 0 { Pose::Step1 } else { Pose::Ready });
    });
    let mark = glow_paint(0xffd95a, 1.1);
    for (i, (name, x)) in CORNERS.into_iter().enumerate() {
        k.cube(mark, x * 0.62, 0.04, SPOT.1 + 0.95, 0.7, 0.02, 0.12);
        k.spot(name, x * 0.62, SPOT.1 + 1.0, 0.62, &if name == "middle" { "Shoot down the middle".to_string() } else { format!("Shoot {name}") }, unless!(m, !m.on.get() || m.busy.get()), script!(m, i = i, { shoot(m, CORNERS[i].1).await }));
    }
    k.aim("Talk to Tansy");
    k.meet(tansy, "Talk to Tansy", 1.7, None, script!(m, {
        if m.on.get() { tell(&TANSY, &["Stand on a yellow mark to pick your corner. Watch Holt's feet. When he's over there, put it over here."]).await; return; }
        if !m.won.get() {
            tell(&TANSY, &[
                "There you are! We're a player short. Can you kick? You've got feet, that's a good start.",
                "Three goals past Holt. He's an otter, so he dives. Pick a corner when he's nowhere near it.",
            ]).await;
        } else if say(&TANSY, "Rematch? He's been practising. On the riverbank, mostly.", &["Kick off", "Full time"]).await == 1 { return; }
        kick_off(&m);
    }));
}
fn score(m: &Match) { relabel(m.board, &format!("You {}  Holt {}", m.goals.get(), m.saves.get()), 34.0); }
fn kick_off(m: &Match) {
    m.goals.set(0);
    m.saves.set(0);
    m.on.set(true);
    score(m);
    sfx(Sfx::Ready);
    aim(format!("Score {GOALS} past Holt"));
}
async fn shoot(m: Rc<Match>, x: f32) {
    if m.busy.get() { return; }
    go(HERO, SPOT.0 + 0.1, SPOT.1 + 0.55, 5.0).await;
    who(HERO, &mut |h| { h.look(x, -4.0); h.pose = Pose::Strike; });
    m.busy.set(true);
    let from = at(m.holt).0;
    let stopped = saved(from, x);
    sfx(Sfx::Hit);
    // Holt always goes for it. Sometimes that's enough.
    let reach = if stopped { x } else { from + (x - from).signum() * DIVE * 0.8 };
    who(m.holt, &mut |a| a.pose = Pose::Cheer);
    let end = if stopped { LINE + 0.45 } else { LINE - 0.95 };
    let ball = m.ball;
    tween(0.55, &mut |t| {
        part(ball, &mut |p| p.at = Pose3::at(lerp(SPOT.0, x, t), 0.26 + (t * std::f32::consts::PI).sin() * 0.5 + t * 0.6, lerp(SPOT.1, end, t)).then(Pose3::rot_x(-t * 14.0)));
        place(m.holt, lerp(from, reach, (t * 1.5).min(1.0)), LINE + 0.3);
    }).await;
    if stopped {
        m.saves.set(m.saves.get() + 1);
        sfx(Sfx::Back);
        aim(["Saved! Wait until he's further away", "Saved again. He does love a dive", "Saved! Try the corner he just left"][(m.saves.get() - 1) as usize % 3]);
        tween(0.4, &mut |t| part(ball, &mut |p| p.at = Pose3::at(x * (1.0 - t * 0.3), 0.26 + (1.0 - t) * 0.6, lerp(end, end + 1.6, t)))).await;
    } else {
        m.goals.set(m.goals.get() + 1);
        sfx(Sfx::Crit);
        chime(m.goals.get() as usize * 3);
        cheer(x, 1.2, LINE - 0.4, &[0xffd95a, 0xf472b6, 0x6fe0cf, 0xffffff], 36);
        who(HERO, &mut |h| h.pose = Pose::Cheer);
        who(m.tansy, &mut |a| a.pose = Pose::Cheer);
        let left = GOALS - m.goals.get();
        aim(if left > 0 { format!("Goal! {left} more") } else { "Goal! That's the match".into() });
        tween(0.35, &mut |t| part(ball, &mut |p| p.at = Pose3::at(x, lerp(0.86, 0.26, t), end))).await;
    }
    score(&m);
    wait(0.75).await;
    for i in [HERO, m.holt, m.tansy] { who(i, &mut |a| a.pose = Pose::Stand); }
    if m.goals.get() < GOALS {
        part(ball, &mut |p| p.at = Pose3::at(SPOT.0, 0.26, SPOT.1));
        m.busy.set(false);
        return;
    }
    m.on.set(false);
    m.busy.set(false);
    m.won.set(true);
    part(ball, &mut |p| p.at = Pose3::at(SPOT.0, 0.26, SPOT.1));
    say(&HOLT, if m.saves.get() == 0 { "Not one save. I'd like it noted that I looked magnificent." } else { "Good game. I let the last one in because the grass was comfortable." }, &[]).await;
    wrap(&TANSY, "Three! You're on the team. The real thing's at fluffaworldcup.com: forty-eight nations, two hundred and fourteen animals, and your friends can join from a link. It's free, and it opens in a tab.").await;
}
