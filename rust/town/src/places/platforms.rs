use super::Place;
use super::play::{act, frame, go, part, say, script, tell, travel, tween, unless, wait, who, word, wrap};
use super::rules::*;
use crate::cast::{Facing, Pose, Who};
use crate::kit::*;
use crate::map::rect;
use crate::math::*;
use crate::mesh::*;
use crate::run::{both, spawn_here};
use crate::scene::linear;
use crate::signs::{Line, line};
use crate::sound::Sfx;
use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

// ---------------------------------------------------------------- Nexus: you only hear what's near you
pub const NEXUS: Place = Place { slug: "nexus", sub: "You only hear what's near you", feel: Feel { sky: 0x7a7ca8, ground: 0x3a3450, ambient: 1.0, key: 0xc8c4f0, power: 0.7, fog: 0x3a3860 }, build: nexus };
const RELAY: Voice = Voice(Some(Who::Relay), "Relay", 460.0);
const NEAR: f32 = 3.4;
const LOST: [(Who, f32, f32); 3] = [(Who::Tilda, -8.2, -4.4), (Who::Agent, 8.4, -1.0), (Who::Burr, 2.4, -5.0)];
struct Dark { posts: usize, seen: [Cell<bool>; 3], heard: Cell<usize>, caught: Cell<bool> }
impl Dark { fn found(&self) -> usize { self.seen.iter().filter(|s| s.get()).count() } }
fn nexus(k: &mut Kit) {
    let rim = glow_paint(0x8f8ae0, 0.9);
    k.floor(SLATE, rect(-10.0, 10.0, -6.0, 3.6), 0.0, 0.4);
    k.cube(ASHLAR, 0.0, -3.4, -1.2, 19.5, 3.02, 9.1);
    for s in [-1.0, 1.0] { k.cube(rim, s * 5.6, -0.14, 3.62, 8.8, 0.1, 0.08); k.cube(rim, s * 10.02, -0.14, -1.2, 0.08, 0.1, 9.6); }
    k.gangway(3.6, 2.4);
    // every post is something in the world; you're only told about the close ones
    let mut posts = vec![];
    for i in 0..13 {
        for j in 0..6 {
            let (x, z) = (-9.0 + i as f32 * 1.5 + (j % 2) as f32 * 0.7, -5.3 + j as f32 * 1.45);
            if (x.abs() < 1.4 && z > 0.4) || x.abs() >= 9.6 { continue; }
            posts.push((x, z, k.prop(x, 0.35, z, |m| m.gem(paint(0xffffff), 0.16)), 0.0f32));
        }
    }
    let ring = k.prop(0.0, 0.05, 0.0, |m| m.ring(glow_paint(0x6fe0cf, 0.6), 0.0, 0.0, 0.0, NEAR - 0.07, NEAR, 48));
    let lost = LOST.map(|(who, x, z)| { let a = k.person(who, x, z, Facing::Down); k.sc().actors[a].shown = false; a });
    let relay = k.person(Who::Relay, -2.6, 2.0, Facing::Right);
    k.lamp(-2.6, 2.4, 1.6, 0xb8a4ff, 14.0, 8.0);
    k.lamp(5.0, 2.6, -2.0, 0x6f8cff, 12.0, 10.0);
    let s = Rc::new(Dark { posts: posts.len(), seen: Default::default(), heard: Cell::new(0), caught: Cell::new(false) });
    let (dim, bright, d, mut clock) = (linear(0x474a78), linear(0xb8a4ff) * 1.9, s.clone(), 0.0f32);
    k.tick(move |dt| {
        clock += dt;
        let (hx, hz) = at(HERO);
        let mut n = 0;
        {
            let k = crate::kit::k();
            let parts = &mut k.scene.borrow_mut().parts;
            parts[ring].at.at = v3(hx, 0.05, hz);
            for (i, (x, z, part, level)) in posts.iter_mut().enumerate() {
                let near = (*x - hx).hypot(*z - hz) < NEAR;
                n += near as usize;
                *level += (near as u8 as f32 - *level) * (dt * 7.0).min(1.0);
                let (l, s, i) = (*level, 0.6 + *level * 0.9, i as f32);
                parts[*part].at = Pose3::at(*x, 0.35 + l * 0.45 + (clock * 2.0 + i).sin() * 0.06 * l, *z).then(Pose3::rot_y(clock + i)).then(Pose3::scale(s, s, s));
                parts[*part].tint = Some(dim.lerp(bright, l));
            }
        }
        for (i, a) in lost.into_iter().enumerate() {
            let (_, x, z) = LOST[i];
            let near = (x - hx).hypot(z - hz) < NEAR;
            who(a, &mut |a| a.shown = near);
            if !near || d.seen[i].replace(true) { continue; }
            who(a, &mut |a| a.pose = Pose::Cheer);
            chime(d.found() * 2);
            cheer(x, 1.6, z, &[0xb8a4ff, 0x6fe0cf, 0xffffff], 24);
            d.heard.set(usize::MAX);
            spawn_here(async move { wait(1.4).await; who(a, &mut |a| a.pose = Pose::Stand); });
            if d.found() == 3 { let d = d.clone(); act(task(async move {
                tell(&RELAY, &["Three found. They were here the whole time. I just didn't tell you until it mattered to you."]).await;
                if !d.caught.get() { tell(&RELAY, &["Try the cheat pad before you go. I enjoy it."]).await; }
                wrap(&RELAY, "I'm a sketch of Nexus. It's a concept still, growing out of SQWIRLD's own plumbing: one server that decides who hears what, so a crowded world stays light.").await;
            })); }
        }
        if n != d.heard.replace(n) && d.found() < 3 { aim(format!("Hearing from {n} of {} things. Players found: {} of 3", d.posts, d.found())); }
    });
    k.cube(COPPER, 5.2, 0.0, 1.6, 1.1, 0.06, 1.1);
    k.cube(GLOW_TEAL, 5.2, 0.05, 1.6, 0.7, 0.05, 0.7);
    k.label("Cheat pad", 5.2, 1.5, 0.9, 26.0);
    k.spot("cheat", 5.2, 1.6, 1.0, "Try to teleport across the map", None, script!(s, {
        s.caught.set(true);
        let (x, z) = at(HERO);
        sfx(Sfx::Cast);
        cheer(x, 1.0, z, &[0x6fe0cf], 20);
        place(HERO, -7.0, -2.0);
        wait(0.9).await;
        who(HERO, &mut |h| h.pose = Pose::Hurt);
        sfx(Sfx::Back);
        cheer(-7.0, 1.0, -2.0, &[0xff8a5c], 20);
        place(HERO, x, z);
        wait(0.4).await;
        who(HERO, &mut |h| h.pose = Pose::Stand);
        tell(&RELAY, &["No. You were at the pad a moment ago, and it's fourteen paces. The server does its own sums."]).await;
        s.heard.set(usize::MAX);
    }));
    k.meet(relay, "Talk to Relay", 1.7, None, script!(s, {
        if s.found() == 3 { return wrap(&RELAY, "I can still hear you. You're near.").await; }
        say(&RELAY, &format!("There are {} things on this floor. If I told you about all of them, all the time, you would leave. So would your connection.", s.posts), &[]).await;
        tell(&RELAY, &["I only send what's inside your ring. Three players are out there in the dark. Walk, and they'll appear when they matter."]).await;
    }));
}

// ---------------------------------------------------------------- Trubuvy: a small circle, and when it splits
pub const TRUBUVY: Place = Place { slug: "trubuvy", sub: "Room for four at the fire", feel: Feel { sky: 0x7a78a8, ground: 0x4a3434, ambient: 1.0, key: 0xc8b4e0, power: 0.7, fog: 0x54506e }, build: trubuvy };
const HOLLIS: Voice = Voice(Some(Who::Hollis), "Hollis", 520.0);
const MOSS: Voice = Voice(Some(Who::Moss), "Moss", 820.0);
const YARA: Voice = Voice(Some(Who::Yara), "Yara", 660.0);
const DEX: Voice = Voice(Some(Who::Dex), "Dex", 640.0);
const A: (f32, f32) = (-2.9, -0.9);
const B: (f32, f32) = (3.7, -1.1);
struct Camp { moss: usize, yara: usize, late: usize, second: Rc<Cell<bool>>, done: Cell<bool> }
/// A ring of stones with a fire in it. Returns the switch.
fn fire(k: &mut Kit, x: f32, z: f32, lit: bool) -> Rc<Cell<bool>> {
    for i in 0..8 { let a = i as f32 * 0.785; k.boxy(ASHLAR, x + a.cos() * 0.62, 0.0, z + a.sin() * 0.62, 0.3, 0.2, 0.3, i as f32); }
    for a in [0.0, 1.05, 2.1] { k.boxy(BARK, x, 0.05, z, 0.16, 0.16, 1.0, a); }
    k.round(x, z, 0.75);
    let flames = [0, 1, 2].map(|i| { let tall = 0.9 - (i % 2) as f32 * 0.25; k.prop(x + (i as f32 - 1.0) * 0.17, 0.18, z + (i % 2) as f32 * 0.12, |m| m.cyl(GLOW_WARM, 0.0, 0.0, 0.0, 0.2, 0.02, tall, 5)) });
    let (lamp, halo) = (k.lamp(x, 1.3, z + 0.3, 0xff9a4a, 26.0, 9.0), k.glow(x, 0.9, z, 0xff9a4a, 5.0, 0.5));
    let on = Rc::new(Cell::new(lit));
    let (lit, mut c) = (on.clone(), x);
    k.tick(move |dt| {
        c += dt;
        let on = lit.get();
        for (i, f) in flames.into_iter().enumerate() { part(f, &mut |p| { p.shown = on; p.at.y.y = 0.8 + (c * 9.0 + i as f32 * 2.0).sin() * 0.25; }); }
        shine(halo, if on { 0.5 } else { 0.0 });
        light(lamp, if on { 24.0 + (c * 11.0).sin() * 3.0 } else { 0.0 });
    });
    on
}
fn trubuvy(k: &mut Kit) {
    k.platform(GRASS, 7.6, -4.4, 3.6);
    fire(k, A.0, A.1, true);
    let second = fire(k, B.0, B.1, false);
    for f in [A, B] { for (dx, dz, r) in [(-1.7, 0.0, 0.0), (1.7, 0.0, 0.0), (0.0, -1.5, 1.57)] {
        k.m().with(Pose3::at(f.0 + dx * 1.18, 0.2, f.1 + dz * 1.25).then(Pose3::rot_y(r)).then(Pose3::rot_x(PI / 2.0)), |m| m.cyl(BARK, 0.0, -0.65, 0.0, 0.22, 0.22, 1.3, 7));
    } }
    for (x, z) in [(-6.6, -3.6), (6.8, -3.7), (0.4, -3.9)] {
        k.cyl(BARK, x, 0.0, z, 0.25, 0.2, 1.3, 7);
        k.canopy(x, 2.5, z, 1.0, 22, 0x3f7058, 0xa8b85c, 1.0);
        k.canopy(x, 3.6, z, 0.6, 9, 0x4a8560, 0xc8c85c, 0.8);
        k.round(x, z, 0.4);
    }
    let hollis = k.person(Who::Hollis, A.0 - 1.6, A.1 + 0.2, Facing::Right);
    let moss = k.person(Who::Moss, A.0, A.1 - 1.35, Facing::Down);
    let yara = k.person(Who::Yara, A.0 + 1.6, A.1 + 0.2, Facing::Left);
    let late = k.person(Who::Dex, 0.0, 3.2, Facing::Up);
    k.sc().actors[late].shown = false;
    let s = Rc::new(Camp { moss, yara, late, second, done: Cell::new(false) });
    k.aim("There's a space at the fire");
    k.spot("seat", A.0, A.1 + 1.5, 1.4, "Join the circle", unless!(s, s.done.get()), script!(s, { sit(&s).await }));
    k.meet(hollis, "Talk to Hollis", 1.7, None, script!(s, {
        if s.done.get() { return wrap(&HOLLIS, "Fire's still warm. They usually are.").await; }
        if say(&HOLLIS, "Evening. There's a place at the fire, if you'd like it.", &["Join them", "In a minute"]).await == 0 { sit(&s).await; }
    }));
}
async fn sit(s: &Camp) {
    aim("");
    travel(HERO, A.0, A.1 + 1.45, 3.6).await;
    who(HERO, &mut |h| h.facing = Facing::Up);
    tell(&HOLLIS, &["Sit, sit. That makes 4. A good number. Everybody gets a word in, and nobody has to perform."]).await;
    tell(&YARA, &["We were on the leak in the ferry. It's the plank under the stern. I think."]).await;
    who(s.late, &mut |a| a.shown = true);
    go(s.late, 0.1, 1.0, 4.0).await;
    who(s.late, &mut |a| a.look(-1.0, 0.0));
    tell(&DEX, &["Is this the boat talk? I also have opinions about the sail."]).await;
    let stays = say(&HOLLIS, "That'd be five, and at five somebody stops talking. So we fork. Who takes the sail over to the other fire?", &["Moss goes with Dex", "Yara goes with Dex"]).await == 0; // Yara, that is
    let (goer, goes, voice) = if stays { (s.moss, MOSS, YARA) } else { (s.yara, YARA, MOSS) };
    both(travel(s.late, B.0 - 1.5, B.1 + 0.4, 3.6), async { wait(0.3).await; go(goer, 0.2, 0.4, 3.6).await; travel(goer, B.0, B.1 + 1.5, 3.6).await; }).await;
    who(s.late, &mut |a| a.facing = Facing::Right);
    who(goer, &mut |a| a.facing = Facing::Up);
    s.second.set(true);
    sfx(Sfx::Cast);
    cheer(B.0, 0.8, B.1, &[0xff9a4a, 0xffe08a], 30);
    say(&goes, "There. Two fires, two conversations, and you can wander between them.", &[]).await;
    tell(&HOLLIS, &["Now, the leak. Three of us left, so let's settle it. What do you say?"]).await;
    const FIXES: [&str; 2] = ["New plank", "More tar"];
    let mine = FIXES[say(&HOLLIS, "New plank, or more tar?", &FIXES).await];
    // whoever mends boats for a living counts for more on boats
    let votes = tally(&[(mine, 1), ("More tar", 1), if stays { ("New plank", 3) } else { ("More tar", 1) }]);
    say(&voice, if stays { "New plank. I've built nine boats. The tar's a plaster." } else { "More tar. I cook, mind you. I'd put tar on anything." }, &[]).await;
    let (first, n) = votes[0];
    let next = votes.get(1).map_or(0, |v| v.1);
    let board = add_label(&votes.iter().map(|(t, n)| format!("{t}: {n}")).collect::<Vec<_>>().join("\n"), v3(A.0, 3.4, A.1 - 0.6), 32.0);
    chime(4);
    if stays { say(&HOLLIS, &format!("{first}, {n} to {next}. On boats, a boatbuilder's vote counts for three. On soup, it wouldn't."), &[]).await; }
    else { say(&HOLLIS, &format!("{first}, {n} to {next}. Mind you, we sent our boatbuilder to the other fire. Her vote counts for three on boats. Something to think about."), &[]).await; }
    word(board, &mut |w| w.shown = false);
    s.done.set(true);
    wrap(&HOLLIS, "And we write down who said what first, so the credit follows the idea. That's Trubuvy: small circles, people you trust, and nobody shouting. It's a prototype, and there's room.").await;
}

// ---------------------------------------------------------------- Story Studio: one story, four ways of looking at it
pub const STUDIO: Place = Place { slug: "story-studio", sub: "One story, four ways of seeing it", feel: Feel { sky: 0x6f7cb0, ground: 0x302c48, ambient: 1.1, key: 0xc0c8ff, power: 0.9, fog: 0x444a74 }, build: spatial };
const JUNO: Voice = Voice(Some(Who::Juno), "Juno", 940.0);
const AGENT: Voice = Voice(Some(Who::Agent), "Helper", 1100.0);
const PANEL_X: [f32; 4] = [-5.4, -1.85, 1.85, 5.4];
/// The one that has lost the thread, and what it says until it's sent back.
const BAD: usize = 2;
const BAD_CODE: &[&str] = &["Shot 1: the quay, night", "- the lamp is out", "+ the lamp is lit"];
const PANELS: [(&str, &[&str]); 4] = [
    ("The script", &["EXT. QUAY, NIGHT", "+ The lamp is out.", "+ TAR waits with a rope."]),
    ("The story map", &["1  The lamp goes out", "+ 2  Somebody climbs", "+ 3  The lamp is lit"]),
    ("The storyboard", &["Shot 1: the quay, night", "+ the lamp is out", "+ Tar, holding a rope"]),
    ("The level", &["A quay you can walk", "+ 41 steps to climb", "+ one lamp to light"]),
];
#[derive(Clone, Copy, PartialEq)]
enum Panel { Review, Rework, Done }
struct Desk { views: [usize; 4], crew: [usize; 4], state: [Cell<Panel>; 4], fixed: Cell<bool> }
impl Desk { fn left(&self) -> usize { self.state.iter().filter(|s| s.get() != Panel::Done).count() } }
fn panel(i: usize, state: Panel, fixed: bool) -> (&'static str, Vec<Line>) {
    let (file, good) = PANELS[i];
    let mut all = vec![line(file, "#fff1c4", 24.0)];
    if state == Panel::Rework { all.push(line("redrawing...", "#ffb35c", 22.0)); }
    else { for t in if i == BAD && !fixed { BAD_CODE } else { good } { all.push(line(*t, match t.as_bytes()[0] { b'+' => "#9be08a", b'-' => "#ff9a7a", _ => "#a8bccb" }, 20.0)); } }
    if state == Panel::Done { all.push(line("Kept", "#9be08a", 22.0)); }
    (if state == Panel::Done { "#143026" } else { "#10202c" }, all)
}
fn spatial(k: &mut Kit) {
    k.platform(ASHLAR, 7.6, -4.2, 3.6);
    let crew = PANEL_X.map(|x| k.small(Who::Agent, x, -2.9, Facing::Up, 0.72));
    let views = std::array::from_fn(|i| {
        let x = PANEL_X[i];
        k.cyl(DARKWOOD, x, 0.0, -2.1, 0.5, 0.4, 0.25, 8);
        k.cyl(GLOW_TEAL, x, 0.25, -2.1, 0.26, 0.26, 0.06, 8);
        k.round(x, -2.1, 0.45);
        let (paper, lines) = panel(i, Panel::Review, false);
        let w = k.screen(x, 2.75, -2.0, (3.1, 1.9), paper, &lines);
        k.sc().words[w].turn = -x * 0.045;
        let mut c = i as f32 * 1.7;
        k.tick(move |dt| { c += dt; word(w, &mut |w| w.at.y = 2.75 + (c * 0.9).sin() * 0.08); });
        k.glow(x, 0.8, -2.1, 0x6fe0cf, 3.0, 0.3);
        w
    });
    k.lamp(-3.6, 2.6, 0.2, 0x6fe0cf, 11.0, 9.0);
    k.lamp(3.6, 2.6, 0.2, 0xb8a4ff, 11.0, 9.0);
    let juno = k.person(Who::Juno, -4.2, 1.5, Facing::Right);
    let s = Rc::new(Desk { views, crew, state: [Panel::Review; 4].map(Cell::new), fixed: Cell::new(false) });
    for (i, id) in ["panel0", "panel1", "panel2", "panel3"].into_iter().enumerate() {
        k.spot(id, PANEL_X[i], -1.5, 1.5, &format!("Read t{}", &PANELS[i].0[1..]), unless!(s, i = i, s.state[i].get() != Panel::Review), script!(s, i = i, { review(&s, i).await }));
    }
    k.aim("Panels to check: 4");
    k.meet(juno, "Talk to Juno", 1.7, None, script!(s, {
        if s.left() == 0 { return finish().await; }
        tell(&JUNO, &[
            "Don't mind the arm waving, it's how I read. One story: a lamp goes out, somebody climbs, it's lit again. Here it is as a script, a map, a storyboard and a level.",
            "My helpers drew the rest from the script. Keep the ones that tell the same story. One of them has NOT been paying attention.",
        ]).await;
    }));
}
fn set_panel(s: &Desk, i: usize, to: Panel) {
    s.state[i].set(to);
    let (paper, lines) = panel(i, to, s.fixed.get());
    draw_screen(s.views[i], paper, &lines, None);
    aim(if s.left() > 0 { format!("Panels to check: {}", s.left()) } else { String::new() });
}
fn rework(s: &Rc<Desk>, i: usize) {
    set_panel(s, i, Panel::Rework);
    let s = s.clone();
    spawn_here(async move {
        tween(3.2, &mut |t| who(s.crew[i], &mut |a| a.pose = if (t * 16.0) as i32 % 2 == 1 { Pose::Cast } else { Pose::Ready })).await;
        who(s.crew[i], &mut |a| a.pose = Pose::Stand);
        if i == BAD { s.fixed.set(true); }
        set_panel(&s, i, Panel::Review);
        sfx(Sfx::Ready);
    });
}
async fn finish() {
    tell(&JUNO, &["Four panels, one story, and they all agree. Do you know how rare that is? I've worked in film."]).await;
    wrap(&JUNO, "That's Story Studio: write it, see it, cut it, or play it, all in one place, and you keep the last word. It's in development, and the trailer's ready to watch.").await;
}
async fn review(s: &Rc<Desk>, i: usize) {
    let x = PANEL_X[i];
    who(HERO, &mut |h| { h.look(0.0, -1.0); h.pose = Pose::Cheer; });
    sfx(Sfx::Ok);
    frame(Look { at: v3(x, 2.6, -2.0), dist: 5.4, up: 0.2, secs: 0.6, wide: 3.6 }).await;
    let bad = i == BAD && !s.fixed.get();
    let pick = say(&AGENT, if i == BAD && !bad { "I have read the script this time. The lamp is out. Is this better?" } else { "Drawn from the script. Shall we keep it?" }, &["Keep it", "Send it back", "Step away"]).await;
    who(HERO, &mut |h| h.pose = Pose::Stand);
    unframe();
    match (pick, bad) {
        (0, true) => {
            sfx(Sfx::Down);
            let was = blackout();
            wait(0.5).await;
            tell(&JUNO, &["Wait. If the lamp's already lit in shot one, what's everybody climbing FOR? There goes the whole story. Undo! There. This is why we read them."]).await;
            lights_back(was);
            rework(s, i);
        }
        (0, false) => {
            set_panel(s, i, Panel::Done);
            let a = s.crew[i];
            who(a, &mut |a| a.pose = Pose::Cheer);
            spawn_here(async move { wait(1.0).await; who(a, &mut |a| a.pose = Pose::Stand); });
            chime(8 - s.left() * 2);
            cheer(x, 2.8, -1.8, &[0x9be08a, 0x6fe0cf], 22);
            wait(0.6).await;
            if s.left() == 0 { finish().await; }
        }
        (1, _) => {
            if bad { tell(&JUNO, &["Good catch. The lamp can't be lit in shot one. That's the ending!"]).await; }
            else { tell(&AGENT, &["I will look again. I think it was right. I will look anyway."]).await; }
            rework(s, i);
        }
        _ => {}
    }
}
