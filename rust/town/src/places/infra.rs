use super::Place;
use super::play::{frame, go, part, say, script, tell, travel, tween, unless, wait, who, wrap};
use super::rules::*;
use crate::cast::{Facing, Pose, Who};
use crate::game::g;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::run::spawn_here;
use crate::signs::{Line, line};
use crate::sound::Sfx;
use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::rc::Rc;

// ---------------------------------------------------------------- VeinOS: wake the desktop, and put it on either machine
pub const DESKTOP: Place = Place { slug: "veinos", sub: "The same desk, on either machine", feel: Feel { sky: 0x93bfc4, ground: 0x403c4c, ambient: 1.2, key: 0xffc08a, power: 1.2, ..FEEL }, build: lab };
const LENTO: Voice = Voice(Some(Who::Lento), "Lento", 300.0);
const HUB: Voice = Voice(None, "The desktop", 980.0);
#[derive(Clone, Copy, PartialEq)]
enum Brain { Mac, Gpu }
/// Cables that light one after another, and their colour.
struct Wires(Vec<usize>, u32);
struct Lab {
    lento: usize, hub_glow: usize, mac_glow: usize, gpu_glow: usize,
    mac: Wires, gpu: Wires, wiki: Wires,
    up: Cell<bool>, brain: Cell<Option<Brain>>, knows: Cell<bool>, done: Cell<bool>,
}
fn lab(k: &mut Kit) {
    k.platform(ASHLAR, 7.2, -4.2, 3.6);
    let (silver, silver_dark, tower, wine, nv) = (paint(0xc4ccd4), paint(0x8894a0), paint(0x262a36), paint(0x8c2440), glow_paint(0xe05070, 1.5));
    // the desktop itself: one screen on an important plinth, with its bar along the bottom
    k.cyl(PALE, 0.0, 0.0, -0.6, 1.0, 0.85, 0.7, 10);
    k.cube(silver_dark, 0.0, 0.7, -0.7, 0.2, 0.4, 0.2);
    k.cube(tower, 0.0, 1.0, -0.7, 1.9, 1.2, 0.1);
    k.cube(wine, 0.0, 1.06, -0.66, 1.76, 1.08, 0.06);
    k.cube(CANVAS, -0.3, 1.4, -0.62, 0.8, 0.55, 0.03);
    k.cube(nv, 0.0, 1.1, -0.62, 1.3, 0.07, 0.03);
    k.round(0.0, -0.6, 0.95);
    // two machines
    k.cube(DARKWOOD, -4.9, 0.0, -2.6, 2.0, 0.8, 1.1);
    k.cube(silver, -4.9, 0.8, -2.6, 1.5, 0.1, 0.9);
    k.cube(silver, -4.9, 0.9, -2.95, 1.5, 1.1, 0.08);
    k.cube(tower, -4.9, 0.96, -2.9, 1.36, 0.94, 0.06);
    k.block(-5.9, -3.9, -3.2, -2.0);
    k.cube(tower, 4.9, 0.0, -2.6, 1.3, 2.5, 1.2);
    for y in [0.4, 1.1, 1.8] { k.cyl(silver_dark, 4.9, y, -1.99, 0.28, 0.28, 0.04, 10); k.cube(nv, 4.9, y + 0.24, -1.97, 0.9, 0.05, 0.05); }
    k.block(4.2, 5.6, -3.3, -1.9);
    // every file in the house
    k.cube(DARKWOOD, 0.0, 0.0, -3.7, 3.0, 2.8, 0.6);
    let tones = [0xa8483f, 0xd8b45c, 0x3f7f86, 0xe8dcc0].map(paint);
    for r in 0..3 { for i in 0..17 { k.cube(tones[(i * 5 + r) % 4], -1.32 + i as f32 * 0.165, 0.2 + r as f32 * 0.86, -3.42, 0.13, 0.44 + ((i * 7 + r) % 4) as f32 * 0.06, 0.2); } }
    k.block(-1.6, 1.6, -4.1, -3.3);
    let mac = Wires(vec![k.strip(-0.9, -0.6, -4.9, -0.6), k.strip(-4.9, -0.6, -4.9, -2.0)], 0x6fe0cf);
    let gpu = Wires(vec![k.strip(0.9, -0.6, 4.9, -0.6), k.strip(4.9, -0.6, 4.9, -1.9)], 0xff8aa0);
    let wiki = Wires(vec![k.strip(0.0, -1.5, 0.0, -3.3)], 0xffcb6b);
    let hub_glow = k.glow(0.0, 1.3, -0.5, 0x6fe0cf, 3.0, 0.0);
    let mac_glow = k.glow(-4.9, 1.5, -2.5, 0xbfe8ff, 3.4, 0.0);
    let gpu_glow = k.glow(4.9, 1.3, -1.8, 0xff8aa0, 3.6, 0.0);
    k.lamp(-2.4, 3.0, 0.4, 0xffb868, 16.0, 10.0);
    k.lamp(3.0, 3.0, 0.6, 0xffb868, 14.0, 9.0);
    crate::town::barrel(k.m(), -6.5, 1.8, 0.0);
    k.round(-6.5, 1.8, 0.45);
    let lento = k.person(Who::Lento, -2.6, 1.7, Facing::Right);
    let s = Rc::new(Lab { lento, hub_glow, mac_glow, gpu_glow, mac, gpu, wiki, up: Cell::new(false), brain: Cell::new(None), knows: Cell::new(false), done: Cell::new(false) });
    k.spot("hub", 0.0, -0.6, 1.9, "Use the desktop", None, script!(s, { hub(&s).await; next_step(&s); }));
    for (id, x, which, label) in [("mac", -4.9, Brain::Mac, "Put it on the silver machine"), ("gpu", 4.9, Brain::Gpu, "Put it on the black tower")] {
        k.spot(id, x, -2.3, 1.7, label, unless!(s, !s.up.get() || s.brain.get().is_some()), script!(s, mac = (which == Brain::Mac) as usize, {
            let mac = mac > 0;
            s.brain.set(Some(if mac { Brain::Mac } else { Brain::Gpu }));
            connect(if mac { &s.mac } else { &s.gpu }).await;
            shine(if mac { s.mac_glow } else { s.gpu_glow }, 0.55);
            sfx(Sfx::Ready);
            say(&LENTO, if mac { "The silver one. That's the Mac. Quiet... Polite. I nap on it." } else { "The tower. That's the PC. Fast... Warm. I nap on it." }, &[]).await;
            tell(&LENTO, &["The other would have worked too. Same bar, same search, same place for everything. So I never have to learn it twice."]).await;
            next_step(&s);
        }));
    }
    k.spot("wiki", 0.0, -3.1, 1.5, "Connect the files", unless!(s, s.brain.get().is_none() || s.knows.get()), script!(s, {
        s.knows.set(true);
        connect(&s.wiki).await;
        sfx(Sfx::Ready);
        cheer(0.0, 2.0, -3.2, &[0xffcb6b, 0xfff1c4], 18);
        next_step(&s);
    }));
    k.aim("Wake the desktop");
    k.meet(lento, "Talk to Lento", 1.7, None, script!(s, {
        if s.done.get() { return wrap(&LENTO, "Still here. I'll be here... a while.").await; }
        if s.up.get() { tell(&LENTO, &["No rush. The corner of your eye knows what's next."]).await; return; }
        tell(&LENTO, &[
            "Oh. Hello. I was going to come and meet you at the gate. I'm on my way.",
            "This is VeinOS. One desktop, for every computer in the house. Start with the screen in the middle. Give it a tap. Gently.",
        ]).await;
    }));
}
async fn connect(w: &Wires) { for i in &w.0 { sfx(Sfx::Tick); tween(0.35, &mut |t| light_strip(*i, w.1, t)).await; } }
fn next_step(s: &Lab) {
    aim(if s.done.get() { "" } else if !s.up.get() { "Wake the desktop" } else if s.brain.get().is_none() { "Pick a computer: silver machine or black tower" }
        else if !s.knows.get() { "Connect the files at the back" } else { "Talk to the desktop" });
}
async fn hub(s: &Lab) {
    if !s.up.replace(true) {
        sfx(Sfx::Heal);
        shine(s.hub_glow, 0.6);
        cheer(0.0, 1.8, -0.5, &[0xff8aa0, 0xffffff], 20);
        tell(&HUB, &["Good evening. I am a bar, a search box and very little else. I'm told that's the point."]).await;
    } else if s.brain.get().is_none() { tell(&HUB, &["I'll need a computer to sit on. I'm not fussy. They all get the same me."]).await; }
    else if !s.knows.get() { tell(&HUB, &["I have a search box and nothing to find. The shelves at the back, if you would."]).await; }
    else if s.done.get() { tell(&HUB, &["Still here. Still quiet. You're welcome."]).await; }
    else {
        let pick = say(&HUB, "All yours. You can type, or just say it. What would you like?", &["\"Find the lighthouse plans\"", "\"Dear Mum, it rained\"", "\"Who can hear me?\""]).await;
        for i in 0..3 { chime(i * 2); cheer(0.0, 1.8, -0.5, &[0xff8aa0, 0xfff1c4], 12); wait(0.22).await; }
        say(&HUB, ["Third shelf, blue folder. Opened in Vein, beside what you were doing. I didn't cover anything up.", "Typed, in the box you were already in. I left the comma. She'd want the comma.", "Me. Only me. What you say is turned into words right here, and it never leaves this room."][pick], &[]).await;
        s.done.set(true);
        next_step(s);
        who(s.lento, &mut |a| a.look(1.0, 0.0));
        wrap(&LENTO, "See? Nothing jumped out at you. That's VeinOS. It's early... it's private... and it still needs trying on a lot of real computers. But it's calm. I like calm.").await;
    }
}

// ---------------------------------------------------------------- upfund: fill a jar, see it built
pub const FUND: Place = Place { slug: "upfund", sub: "Good ideas, and a jar for each", feel: Feel { sky: 0xc8c0a0, ground: 0x5a4a44, ambient: 1.6, key: 0xffcf90, power: 1.7, ..FEEL }, build: fund };
const FLORIN: Voice = Voice(Some(Who::Florin), "Florin", 760.0);
const FULL: usize = 6;
const IDEAS: [(&str, f32, &str, &str); 3] = [
    ("Hats for the gulls", -4.4, "They'd look smart.", "Funded! And the gulls have already started arguing over who gets the red one."),
    ("A proper fountain", 0.0, "Something to throw coins in, on purpose.", "Funded! Listen to that. Somebody asked for it, and now it's wet."),
    ("Fireworks on Fridays", 4.4, "The moth has concerns.", "Funded! It isn't Friday. Nobody seems to mind."),
];
struct Fund { coins: [[usize; FULL]; 3], prizes: [usize; 3], locals: [usize; 2], n: [Cell<usize>; 3], purse: Cell<usize>, built: Cell<bool> }
fn fund(k: &mut Kit) {
    k.platform(COBBLE, 7.2, -4.2, 3.6);
    let (gold, water, straw) = (glow_paint(0xffcb4c, 1.15), glow_paint(0x5fc4d0, 1.1), paint(0xe8cf8a));
    let coins = IDEAS.map(|(name, x, ..)| {
        k.cyl(PALE, x, 0.0, -1.4, 0.85, 0.75, 0.8, 10);
        k.cyl(DARKWOOD, x, 0.8, -1.4, 0.72, 0.72, 0.08, 12);
        k.round(x, -1.4, 0.8);
        for s in [-1.0, 1.0] { k.cube(COPPER, x + s * 0.62, 0.86, -1.4, 0.07, 1.7, 0.07); }
        k.cube(COPPER, x, 2.5, -1.4, 1.32, 0.07, 0.07);
        k.label(name, x, 3.05, -1.35, 28.0);
        std::array::from_fn(|i| {
            let c = k.prop(x + ((i * 7) % 3) as f32 * 0.05 - 0.05, coin_y(i), -1.4, |m| m.cyl(gold, 0.0, 0.0, 0.0, 0.44, 0.44, 0.19, 12));
            k.sc().parts[c].shown = i == 0;
            c
        })
    });
    k.post(-6.4, 1.4);
    k.post(6.4, 1.4);
    k.cube(DARKWOOD, 0.0, 0.0, -3.9, 9.0, 0.6, 0.4);
    k.block(-4.6, 4.6, -4.2, -3.6);
    let hats = k.prop(-4.4, 0.6, -3.8, |m| for i in 0..3 {
        let (x, y) = (i as f32 - 1.0, i as f32 * 0.3);
        m.cube(DARKWOOD, x, 0.0, 0.0, 0.1, 0.9 + y, 0.1);
        m.cyl(straw, x, 0.9 + y, 0.0, 0.5, 0.46, 0.07, 10);
        m.cyl(straw, x, 0.95 + y, 0.0, 0.27, 0.22, 0.28, 10);
        m.cyl(ROOF_RED, x, 0.96 + y, 0.0, 0.29, 0.28, 0.09, 10);
    });
    let fountain = k.prop(0.0, 0.6, -3.9, |m| {
        m.cyl(PALE, 0.0, 0.0, 0.0, 1.3, 1.4, 0.5, 12);
        m.cyl(water, 0.0, 0.42, 0.0, 1.2, 1.2, 0.1, 12);
        m.cyl(PALE, 0.0, 0.4, 0.0, 0.24, 0.18, 1.1, 8);
        m.cyl(PALE, 0.0, 1.5, 0.0, 0.3, 0.7, 0.2, 10);
        m.cyl(water, 0.0, 1.66, 0.0, 0.6, 0.6, 0.06, 10);
    });
    let rockets = k.prop(4.4, 0.6, -3.8, |m| for (i, s) in [ROOF_RED, ROOF_BLUE, straw].into_iter().enumerate() {
        let x = -0.8 + i as f32 * 0.8;
        m.cyl(s, x, 0.0, 0.0, 0.2, 0.2, 1.1, 8);
        m.cyl(DARKWOOD, x, 1.1, 0.0, 0.24, 0.02, 0.35, 8);
    });
    let prizes = [hats, fountain, rockets];
    for p in prizes { k.sc().parts[p].shown = false; }
    let florin = k.person(Who::Florin, -2.4, 1.7, Facing::Right);
    let locals = [k.person(Who::Yara, 2.4, 1.9, Facing::Up), k.person(Who::Moss, 4.0, 2.0, Facing::Up)];
    let s = Rc::new(Fund { coins, prizes, locals, n: [1, 1, 1].map(Cell::new), purse: Cell::new(5), built: Cell::new(false) });
    for (i, id) in ["jar0", "jar1", "jar2"].into_iter().enumerate() {
        let (name, x, ..) = IDEAS[i];
        k.spot(id, x, -1.4, 1.7, &format!("Back \"{name}\""), unless!(s, s.built.get()), script!(s, i = i, { back(&s, i).await }));
    }
    k.aim("5 pretend coins left. Back the idea you like");
    k.meet(florin, "Talk to Florin", 1.7, None, script!(s, {
        if s.built.get() { return wrap(&FLORIN, "One down. I've a drawer with two hundred more in it.").await; }
        tell(&FLORIN, &[
            "Welcome, welcome. Three ideas, three jars. Whichever one fills up first gets built, right there, while you watch.",
            "Here are five coins. They're pretend, please don't bite them. If you back something, your neighbours tend to follow.",
        ]).await;
    }));
}
fn coin_y(i: usize) -> f32 { 0.9 + i as f32 * 0.25 }
fn count(s: &Fund) { let n = s.purse.get(); aim(format!("{n} pretend coin{} left. Back the idea you like", if n == 1 { "" } else { "s" })); }
async fn drop_coin(s: &Fund, i: usize) {
    let n = s.n[i].replace(s.n[i].get() + 1);
    let (coin, y) = (s.coins[i][n], coin_y(n));
    part(coin, &mut |p| p.shown = true);
    tween(0.28, &mut |t| part(coin, &mut |p| p.at.at.y = y + (1.0 - t * t) * 1.5)).await;
    chime(n + 1);
    cheer(IDEAS[i].1, y + 0.2, -1.2, &[0xffcb6b, 0xfff1c4], 8);
}
async fn back(s: &Rc<Fund>, i: usize) {
    let (name, x, note, _) = IDEAS[i];
    if s.purse.get() == 0 { tell(&FLORIN, &["You're out of coins. Everyone's always out of coins. That's why there's more than one of us."]).await; return; }
    s.purse.set(s.purse.get() - 1);
    count(s);
    drop_coin(s, i).await;
    if s.n[i].get() >= FULL { return build(s, i).await; }
    let left = s.purse.get();
    if left == 4 { say(&FLORIN, &format!("\"{name}.\" {note} One coin in. The others will notice."), &[]).await; }
    if left % 2 == 1 { return; } // every other coin, a neighbour joins in
    let local = s.locals[left / 2 % 2];
    let home = at(local);
    travel(local, x + if x > 0.0 { -1.3 } else { 1.3 }, -0.4, 5.0).await;
    who(local, &mut |a| a.facing = Facing::Up);
    drop_coin(s, i).await;
    spawn_here(async move { travel(local, home.0, home.1, 4.0).await; who(local, &mut |a| a.facing = Facing::Up); });
    if s.n[i].get() >= FULL { return build(s, i).await; }
    if left == 0 { s.purse.set(3); count(s); tell(&FLORIN, &["You spread yours thin. Admirable, and also nothing got built. Here, three more. Pick one and mean it."]).await; }
}
async fn build(s: &Fund, i: usize) {
    let (_, x, _, line) = IDEAS[i];
    s.built.set(true);
    aim("");
    frame(Look { at: v3(x, 1.6, -3.0), dist: 9.0, up: 1.6, ..LOOK }).await;
    sfx(Sfx::Cast);
    let size = |v: f32| part(s.prizes[i], &mut |p| { p.shown = true; p.at = Pose3 { at: p.at.at, ..Pose3::scale(v, v, v) }; });
    tween(0.8, &mut |t| size(if t < 0.8 { t * 1.4 } else { 1.12 - (t - 0.8) * 0.6 })).await;
    size(1.0);
    let party: [&[u32]; 3] = [&[0xff8a5c, 0xffe08a], &[0x6fe0cf, 0xffffff], &[0xf28ab8, 0xffd9ec]];
    for n in 0..if i == 2 { 6 } else { 2 } {
        cheer(x + (n % 3) as f32 * 1.6 - 1.6, if i == 2 { 4.0 + (n % 2) as f32 } else { 2.2 }, -3.4, party[n % 3], 36);
        chime(n + 2);
        wait(0.32).await;
    }
    let mut c = 0.0;
    let burst = |at, colors: &[u32], n, speed, fall, size, floor| k().scene.borrow_mut().burst(at, colors, n, speed, fall, size, floor);
    if i == 1 { k().keep(move |dt| { c += dt; if c > 0.12 { c = 0.0; burst(v3(0.0, 2.4, -3.9), &[0x9fe4ec], 2, 1.6, 6.0, 0.09, 1.1); } }); }
    if i == 2 { k().keep(move |dt| { c += dt; if c > 2.6 && !g().ui.still.get() { c = 0.0; burst(v3(3.0 + dice() * 3.0, 5.0 + dice(), -4.5), &[0xff8a5c, 0xffe08a, 0x6fe0cf], 34, 4.0, 3.0, 0.13, 0.0); } }); }
    unframe();
    say(&FLORIN, line, &[]).await;
    wrap(&FLORIN, "People ask, people pre-order, and nobody pays until the thing ships. That's upfund. If it never ships, everyone keeps their money. The coins here are only pretend, so I'm keeping them.").await;
}

// ---------------------------------------------------------------- Vein: a shift at the one window
pub const VEIN: Place = Place { slug: "vein", sub: "One window for everything", feel: Feel { sky: 0xa8b8d0, ground: 0x4c4650, ambient: 1.4, key: 0xffc890, ..FEEL }, build: vein };
const REEVE: Voice = Voice(Some(Who::Reeve), "Reeve", 600.0);
struct Gate { log: usize, arm: usize, token: usize, queue: [usize; 4], lines: RefCell<Vec<Line>>, at: Cell<usize>, right: Cell<usize> }
fn vein(k: &mut Kit) {
    k.platform(PALE, 7.2, -4.2, 3.6);
    // post office wall with a gate through it on the right
    k.cube(BRICK, -2.2, 0.0, -3.7, 10.0, 3.6, 0.7);
    k.cube(ROOF_RED, -2.2, 3.6, -3.6, 10.4, 0.24, 1.1);
    k.block(-7.2, 2.8, -4.2, -3.2);
    for x in [3.1, 6.2] { k.cube(ASHLAR, x, 0.0, -3.6, 0.7, 4.0, 0.9); }
    k.cube(ASHLAR, 4.65, 4.0, -3.6, 3.9, 0.5, 0.9);
    k.block(2.7, 7.2, -4.2, -3.0);
    k.cube(GLOW_WARM, 4.65, 3.6, -3.2, 0.4, 0.36, 0.3);
    let arm = k.prop(3.5, 1.1, -2.7, |m| for i in 0..6 { m.cube(if i % 2 == 1 { CANVAS } else { ROOF_RED }, 0.22 + i as f32 * 0.44, 0.0, 0.0, 0.44, 0.16, 0.12); });
    k.cube(DARKWOOD, 3.4, 0.0, -2.7, 0.24, 1.3, 0.24);
    // the desk and the sign above it
    k.cube(DARKWOOD, -0.4, 0.0, -1.5, 2.6, 0.95, 0.8);
    k.cube(COPPER, -0.4, 0.95, -1.5, 2.7, 0.07, 0.9);
    k.boxy(CANVAS, -0.9, 1.02, -1.4, 0.5, 0.05, 0.4, 0.2);
    k.cube(ROOF_RED, 0.4, 1.02, -1.5, 0.18, 0.3, 0.18);
    k.block(-1.8, 1.0, -2.0, -1.0);
    let ink = "#1b2a3a";
    k.screen(-1.1, 2.4, -3.28, (3.1, 2.1), "#f6ead2", &[line("One window", "#9a2440", 30.0), line("Folders and files", ink, 22.0), line("Films and pictures", ink, 22.0), line("Web pages too", ink, 22.0), line("Mistakes undone", "#9a2440", 22.0)]);
    let lines = vec![line("Today, at the window", "#fff1c4", 22.0)];
    let log = k.screen(-4.9, 2.3, -3.28, (3.3, 2.1), LOG_PAPER, &lines);
    k.lamp(-3.4, 3.2, -1.8, 0xffb868, 16.0, 9.0);
    k.lantern(4.65, 3.7, -2.9, 0xffb868, 16.0, 9.0);
    k.post(6.5, 1.2);
    let reeve = k.person(Who::Reeve, 1.3, -2.3, Facing::Down);
    let queue = std::array::from_fn(|i| { let n = i as f32; k.small(Who::Agent, 2.6 + n * 0.7 + if i > 0 { 0.9 } else { 0.0 }, 0.2 + n * 0.35, Facing::Left, 0.72) });
    let token = k.prop(0.0, 0.0, 0.0, |m| { m.cyl(COPPER, 0.0, 0.0, 0.0, 0.26, 0.26, 0.08, 12); m.cube(GLOW_TEAL, 0.0, 0.08, 0.0, 0.2, 0.03, 0.2); });
    k.sc().parts[token].shown = false;
    let s = Rc::new(Gate { log, arm, token, queue, lines: RefCell::new(lines), at: Cell::new(0), right: Cell::new(0) });
    k.aim("Talk to Reeve at the window");
    k.meet(reeve, "Talk to Reeve", 2.6, None, script!(s, {
        if s.at.get() >= CALLERS.len() { return wrap(&REEVE, "Queue's empty. The one with the web page sent a card.").await; }
        tell(&REEVE, &[
            "Evening. There used to be nine counters here. One for pictures, one for films, one for forms about the other counters. Now there's this window.",
            "My relief hasn't turned up, so for the next minute that's you. If they've brought something, open it. If they've had an accident, undo it. Ready?",
        ]).await;
        go(HERO, 0.55, -0.55, 4.0).await;
        who(HERO, &mut |h| h.facing = Facing::Right);
        while s.at.get() < CALLERS.len() { serve(&s).await; s.at.set(s.at.get() + 1); }
        let right = s.right.get();
        if right == 4 { tell(&REEVE, &["Four out of four, and nobody was sent to another counter. I may cry."]).await; }
        else { say(&REEVE, &format!("{right} out of 4 first time, and the sign caught the rest. Old habits. You'll stop sending people away by Thursday."), &[]).await; }
        wrap(&REEVE, "That's Vein. Folders, films, tables, web pages: one window, side by side, and nearly everything can be undone. It's free, for Windows and Mac, at vein.red.").await;
    }));
}
const LOG_PAPER: &str = "#1a2432";
async fn serve(s: &Gate) {
    let at = s.at.get();
    let (c, a) = (&CALLERS[at], s.queue[at]);
    let caller = |pitch| Voice(Some(Who::Agent), "Next in line", pitch);
    travel(a, 1.7, -0.6, 3.0).await;
    who(a, &mut |a| a.facing = Facing::Left);
    let pick = say(&caller(1150.0), c.ask, &["Open it here", "Undo it", "Send them to another counter"]).await;
    if [Some(Help::Open), Some(Help::Undo), None][pick] == Some(c.need) { s.right.set(s.right.get() + 1); sfx(Sfx::Ready); }
    else { sfx(Sfx::Back); say(&REEVE, &format!("Not quite: {}. Let me get that.", c.slip), &[]).await; }
    s.lines.borrow_mut().push(line(c.log, "#9be08a", 20.0));
    draw_screen(s.log, LOG_PAPER, &s.lines.borrow(), None);
    let token = |on: bool, t: f32| part(s.token, &mut |k| { k.shown = on; k.at.at = v3(0.9 + 0.8 * t, 1.4 + (t * PI).sin() * 0.9, -1.2 + 0.7 * t); });
    tween(0.5, &mut |t| token(true, t)).await;
    token(false, 0.0);
    who(a, &mut |a| a.pose = Pose::Cheer);
    chime(4);
    cheer(1.7, 1.6, -0.5, &[0xff8aa0, 0xfff1c4], 14);
    say(&caller(1150.0), c.thanks, &[]).await;
    let arm = |t: f32| part(s.arm, &mut |p| p.at = Pose3::at(3.5, 1.1, -2.7).then(Pose3::rot_z(t * 1.35)));
    tween(0.35, &mut |t| arm(t)).await;
    go(a, 4.65, -1.6, 3.6).await;
    go(a, 4.65, -3.6, 4.0).await;
    who(a, &mut |a| a.shown = false);
    tween(0.25, &mut |t| arm(1.0 - t)).await;
}
