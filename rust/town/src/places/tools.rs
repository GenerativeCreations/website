use super::Place;
use super::play::{act, frame, go, part, say, script, tell, travel, tween, unless, wait, who, word, wrap};
use super::rules::*;
use crate::cast::{Facing, Pose, Who};
use crate::game::g;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::run::{both, spawn_here};
use crate::signs::{Line, line};
use crate::sound::Sfx;
use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::rc::Rc;

const INK: &str = "#1b2a3a";

// ---------------------------------------------------------------- Flowstate: catch the words, hear them back
pub const FLOWSTATE: Place = Place { slug: "flowstate", sub: "A quiet desk above the water", feel: Feel { sky: 0xc4b8dc, ground: 0x6a5060, ambient: 1.7, key: 0xffd2a0, fog: 0x77698a, ..FEEL }, build: flowstate };
const WREN: Voice = Voice(Some(Who::Wren), "Wren", 880.0);
const WORDS: [&str; 6] = ["When", "the lamp", "went out,", "we wrote", "by the", "stars."];
const DRIFT: [(f32, f32); 6] = [(-5.0, 1.6), (-4.2, -1.6), (-2.0, 0.9), (-0.6, -1.8), (1.2, 1.7), (2.9, -1.9)];
struct Draft { page: usize, wren: usize, got: [Cell<bool>; 6], done: Cell<bool> }
impl Draft {
    fn caught(&self) -> usize { self.got.iter().filter(|g| g.get()).count() }
}
/// The page as it stands: words not caught yet are blanks, and `lit` marks the row being read.
fn draft(caught: impl Fn(usize) -> bool, words: [&str; 6], order: [usize; 6], lit: Option<usize>) -> [Line; 3] {
    let row = |n: usize| {
        let t = order[n * 3..n * 3 + 3].iter().map(|&i| if caught(i) { words[i].to_string() } else { "_".repeat((WORDS[i].len() * 9).div_ceil(10)) }).collect::<Vec<_>>().join(" ");
        Line { mark: lit.filter(|l| l / 3 == n).map(|_| "#ffd98a"), ..line(t, INK, 44.0) }
    };
    [line("Draft one", "#9a7d62", 22.0), row(0), row(1)]
}
const PAPER: &str = "#f6ead2";
const ORDER: [usize; 6] = [0, 1, 2, 3, 4, 5];

fn shelf(k: &mut Kit, x: f32, z: f32) {
    const W: f32 = 1.7;
    k.cube(DARKWOOD, x, 0.0, z, W, 2.6, 0.5);
    let tones = [0xa8483f, 0x3f7f86, 0xd8b45c, 0x5c4a78].map(paint);
    for row in 0..3 {
        let y = row as f32 * 0.8;
        k.cube(PLANK, x, 0.18 + y, z + 0.2, W - 0.16, 0.08, 0.3);
        for n in 0..10 { k.cube(tones[(n * 7 + row * 3) % 4], x - W / 2.0 + 0.2 + n as f32 * 0.15, 0.26 + y, z + 0.22, 0.12, 0.42 + (((n + 1) * 5) % 4) as f32 * 0.05, 0.22); }
    }
    k.block(x - W / 2.0, x + W / 2.0, z - 0.3, z + 0.35);
}
fn flowstate(k: &mut Kit) {
    k.platform(PLANK, 7.0, -4.0, 3.6);
    for x in [-5.9, 5.9] { shelf(k, x, -3.3); }
    k.cube(DARKWOOD, 0.0, 0.0, -3.6, 8.4, 0.3, 0.6);
    for x in [-4.0, 4.0] { k.cube(DARKWOOD, x, 0.0, -3.6, 0.24, 3.9, 0.24); }
    k.block(-4.2, 4.2, -4.0, -3.2);
    let page = k.screen(0.0, 2.25, -3.42, (7.6, 2.9), PAPER, &draft(|_| false, WORDS, ORDER, None));
    // the desk
    k.cube(PLANK, 4.6, 0.85, 0.2, 2.0, 0.12, 1.1);
    for x in [3.75, 5.45] { k.cube(DARKWOOD, x, 0.0, 0.2, 0.14, 0.85, 0.9); }
    k.boxy(CANVAS, 4.4, 0.97, 0.3, 0.6, 0.04, 0.7, 0.2);
    k.cube(COPPER, 5.2, 0.97, 0.0, 0.16, 0.5, 0.16);
    k.cube(GLOW_WARM, 5.2, 1.45, 0.0, 0.4, 0.26, 0.4);
    k.block(3.6, 5.6, -0.4, 0.8);
    k.lantern(5.2, 2.0, 0.6, 0xffb868, 16.0, 9.0);
    k.lamp(-4.0, 3.0, -1.0, 0xc8a8ff, 12.0, 10.0);
    k.post(-6.3, 2.2);
    let wren = k.person(Who::Wren, 3.1, 0.6, Facing::Left);
    let d = Rc::new(Draft { page, wren, got: Default::default(), done: Cell::new(false) });
    for (i, &(hx, hz)) in DRIFT.iter().enumerate() {
        let w = k.bare(WORDS[i], hx, 1.3, hz, 46.0, "#fff1c4");
        let step = { let d = d.clone(); k.step(hx, hz, 0.95, move || catch(&d, i, w)) };
        let d = d.clone();
        let mut c = i as f32 * 1.3;
        k.tick(move |dt| {
            if d.got[i].get() { return; }
            c += dt;
            let at = v3(hx + (c * 0.6).sin() * 0.45, 1.35 + (c * 1.4).sin() * 0.14, hz + (c * 0.5).cos() * 0.3);
            word(w, &mut |w| w.at = at);
            crate::kit::k().move_step(step, at.x, at.z);
        });
    }
    k.aim("Catch the drifting words");
    k.meet(wren, "Talk to Wren", 1.7, None, script!(d, {
        if d.done.get() { return wrap(&WREN, "I'm writing the next line. It's about you. It's flattering, mostly.").await; }
        tell(&WREN, &[
            "Shh. You're not in trouble, I'm just mid-sentence. It got away from me.",
            "Walk through the words and they'll go back on the page. Any order. Don't think too hard, that's how you lose them.",
        ]).await;
    }));
}
fn catch(d: &Rc<Draft>, i: usize, w: usize) {
    if d.got[i].replace(true) { return; }
    chime(d.caught() - 1);
    let (from, to) = (crate::kit::word(w, |w| w.at), v3(-2.6 + (i % 3) as f32 * 2.6, if i < 3 { 2.5 } else { 1.7 }, -3.3));
    cheer(from.x, 1.4, from.z, &[0xfff1c4, 0xc8a8ff], 14);
    let d = d.clone();
    spawn_here(async move {
        tween(0.7, &mut |t| word(w, &mut |w| { w.at = from.lerp(to, t * t); w.scale = 1.0 - t * 0.4; })).await;
        word(w, &mut |w| w.shown = false);
        draw_screen(d.page, PAPER, &draft(|i| d.got[i].get(), WORDS, ORDER, None), None);
        let n = d.caught();
        aim(if n < 6 { format!("{n} of 6 words caught") } else { String::new() });
        if n == 6 && !d.done.replace(true) { act(task(read_back(d))); }
    });
}
async fn read_back(d: Rc<Draft>) {
    let party = |on: bool| for i in [HERO, d.wren] { who(i, &mut |a| a.shown = on) };
    party(false); // nobody's head in front of the page
    frame(Look { at: v3(0.0, 2.1, -3.4), dist: 8.5, up: 1.0, wide: 8.0, ..LOOK }).await;
    let swap = say(&WREN, "Caught them all, and you never once stopped to check your messages. Now, which half goes first?", &["Leave it as it is", "Lead with the stars"]).await == 1;
    let (order, words) = if swap { ([3, 4, 5, 0, 1, 2], ["when", "the lamp", "went out.", "We wrote", "by the", "stars"]) } else { (ORDER, WORDS) };
    let show = |lit| draw_screen(d.page, PAPER, &draft(|_| true, words, order, lit), None);
    show(None);
    sfx(Sfx::Ok);
    tell(&WREN, &["Good. Before you change another thing, listen to it."]).await;
    for i in 0..6 {
        show(Some(i));
        for _ in 0..3 { g().sound.blip(520.0 - i as f32 * 14.0); wait(0.12).await; }
        wait(0.16).await;
    }
    show(None);
    party(true);
    unframe();
    wrap(&WREN, "Write it, move it around, hear it back, and never leave the page. That's Flowstate. It's free, and your pages stay on your own computer.").await;
}

// ---------------------------------------------------------------- Orchestrator: three agents, one of you
pub const ORCHESTRATOR: Place = Place { slug: "orchestrator", sub: "Three jobs, three agents, one of you", feel: Feel { sky: 0x9fc4d8, ground: 0x4a4450, ambient: 1.4, key: 0xffc590, ..FEEL }, build: orchestrator };
const DEX: Voice = Voice(Some(Who::Dex), "Dex", 640.0);
const JOBS: [&str; 3] = ["Write the docs", "Fix the login", "Run the tests"];
const JOB_X: [f32; 3] = [-4.6, 0.0, 4.6];
#[derive(Clone, Copy, PartialEq)]
enum Job { Open, Going, Stuck, Done }
struct Shift { jobs: [Cell<(Job, f32)>; 3], screens: [usize; 3], crew: [usize; 3], on: [Cell<usize>; 3], sent: Cell<usize> }
impl Shift {
    fn is(&self, i: usize, j: Job) -> bool { self.jobs[i].get().0 == j }
    fn done(&self) -> usize { (0..3).filter(|i| self.is(*i, Job::Done)).count() }
}
fn job_card(i: usize, (job, v): (Job, f32)) -> (&'static str, [Line; 2], (f32, &'static str)) {
    let (note, ink, bar) = match job { Job::Open => ("Waiting for an agent", "#8fb0c0", "#6fe0cf"), Job::Going => ("Working...", "#6fe0cf", "#6fe0cf"), Job::Stuck => ("Has a question", "#ffb35c", "#ffb35c"), Job::Done => ("Done. Ready to read", "#9be08a", "#9be08a") };
    (if job == Job::Stuck { "#4a2f20" } else { "#10232f" }, [line(JOBS[i], "#fff1c4", 28.0), line(note, ink, 22.0)], (v, bar))
}
fn orchestrator(k: &mut Kit) {
    k.platform(ASHLAR, 7.0, -4.0, 3.6);
    let screens = std::array::from_fn(|i| {
        let x = JOB_X[i];
        k.cube(DARKWOOD, x, 0.0, -3.3, 3.2, 0.9, 0.9);
        k.cube(COPPER, x, 0.9, -3.3, 3.3, 0.1, 1.0);
        for s in [-1.35, 1.35] { k.cube(DARKWOOD, x + s, 1.0, -3.5, 0.14, 2.5, 0.14); }
        k.block(x - 1.65, x + 1.65, -3.8, -2.8);
        let (paper, lines, bar) = job_card(i, (Job::Open, 0.0));
        k.screen_with(x, 2.35, -3.4, (3.0, 1.8), paper, &lines, Some(bar))
    });
    // the desk you steer from
    k.cube(DARKWOOD, -3.6, 0.0, 1.4, 1.9, 0.8, 0.7);
    k.cube(GLOW_TEAL, -3.6, 0.8, 1.4, 1.5, 0.05, 0.4);
    k.cube(COPPER, -3.6, 0.78, 1.4, 1.9, 0.04, 0.72);
    k.block(-4.6, -2.6, 1.0, 1.8);
    k.lamp(-3.6, 2.0, 1.6, 0x6fe0cf, 10.0, 7.0);
    k.lamp(0.0, 3.4, -2.0, 0xffa04d, 18.0, 11.0);
    crate::town::crate_at(k.m(), 6.2, 0.0, -1.2, 0.9, 0.3);
    k.round(6.2, -1.2, 0.6);
    let crew = std::array::from_fn(|i| k.small(Who::Agent, 3.0 + i as f32 * 1.3, 1.8, Facing::Left, 0.72));
    let dex = k.person(Who::Dex, -5.4, 0.7, Facing::Right);
    let s = Rc::new(Shift { jobs: std::array::from_fn(|_| Cell::new((Job::Open, 0.0))), screens, crew, on: Default::default(), sent: Cell::new(0) });
    k.spot("desk", -3.6, 1.4, 1.7, "Dispatch an agent", unless!(s, s.sent.get() >= 3), script!(s, {
        let open: Vec<usize> = (0..3).filter(|i| s.is(*i, Job::Open)).collect();
        let mut names: Vec<&str> = open.iter().map(|i| JOBS[*i]).collect();
        names.push("Nothing yet");
        let pick = say(&Voice(None, "Dispatch desk", 780.0), "Send the next agent to do what?", &names).await;
        if let Some(&i) = open.get(pick) { spawn_here(send(s, i)); }
    }));
    k.spot("question", 0.0, -2.1, 1.5, "Answer the agent", unless!(s, !s.is(1, Job::Stuck)), script!(s, {
        const AGENT: Voice = Voice(Some(Who::Agent), "Agent", 1180.0);
        if say(&AGENT, "One login test fails. I could delete the test. Then it would not fail.", &["Fix the code, keep the test", "Sure, delete it"]).await == 1 {
            tell(&AGENT, &["Understood. Wait. I have read that back to myself. I will fix the code."]).await;
        } else { tell(&AGENT, &["That is the harder way. I had hoped you would say it. Resuming."]).await; }
        spawn_here(work(s, 1, 1.0));
    }));
    k.aim("Dispatch your agents from the desk");
    k.meet(dex, "Talk to Dex", 1.7, None, script!(s, {
        if s.done() == 3 { return wrap(&DEX, "All quiet. I love all quiet.").await; }
        tell(&DEX, &[
            "You're on shift! Three jobs on the wall, three agents by the rail, and that desk sends them.",
            "Don't stand and watch one. Start them all, then go to whoever puts a hand up.",
        ]).await;
    }));
}
fn set_job(s: &Shift, i: usize, job: Job, v: f32) {
    s.jobs[i].set((job, v));
    let (paper, lines, bar) = job_card(i, (job, v));
    draw_screen(s.screens[i], paper, &lines, Some(bar));
}
fn settle(s: &Shift) {
    let (done, waiting) = (s.done(), 3 - s.sent.get());
    aim(if s.is(1, Job::Stuck) { "An agent has a question for you".into() } else if done == 3 { String::new() }
        else if waiting > 0 { format!("{waiting} agent{} waiting at the desk", if waiting == 1 { "" } else { "s" }) } else { format!("{done} of 3 jobs done") });
    if done == 3 {
        act(task(async {
            tell(&DEX, &["Three jobs, all at once, and you only got interrupted when it mattered. That's the whole trick."]).await;
            wrap(&DEX, "Orchestrator does that for real coding agents, from your desk or from your phone. Mostly my phone. I'm rarely where I should be.").await;
        }));
    }
}
async fn work(s: Rc<Shift>, i: usize, up_to: f32) {
    let from = s.jobs[i].get().1;
    set_job(&s, i, Job::Going, from);
    tween((up_to - from) * 5.5, &mut |t| {
        let v = lerp(from, up_to, t);
        if (v * 24.0) as i32 != (s.jobs[i].get().1 * 24.0) as i32 { set_job(&s, i, Job::Going, v); } else { s.jobs[i].set((Job::Going, v)); }
    }).await;
    let done = up_to == 1.0;
    set_job(&s, i, if done { Job::Done } else { Job::Stuck }, up_to);
    if done {
        who(s.on[i].get(), &mut |a| a.pose = Pose::Cheer);
        cheer(JOB_X[i], 2.0, -2.4, &[0x9be08a, 0xfff1c4], 18);
        chime(i * 2 + 2);
    } else { sfx(Sfx::Grow); }
    settle(&s);
}
async fn send(s: Rc<Shift>, i: usize) {
    let a = s.crew[s.sent.replace(s.sent.get() + 1)];
    s.on[i].set(a);
    s.jobs[i].set((Job::Going, 0.0));
    settle(&s);
    travel(a, JOB_X[i], -2.35, 3.4).await;
    who(a, &mut |a| a.facing = Facing::Up);
    work(s, i, if i == 1 { 0.55 } else { 1.0 }).await;
}

// ---------------------------------------------------------------- TableRead: cast the voices, hear the scene
pub const TABLEREAD: Place = Place { slug: "tableread", sub: "Tonight: The Keeper and the Moth", feel: Feel { sky: 0x9c8cb4, ground: 0x5a3a40, ambient: 1.05, key: 0xffb58a, power: 0.9, fog: 0x5c5068 }, build: tableread };
const FENN: Voice = Voice(Some(Who::Fenn), "Fenn", 700.0);
const VOICES: [&str; 3] = ["Deep and weary", "Bright and quick", "Like a kettle"];
const PITCH: [f32; 3] = [210.0, 1050.0, 1650.0];
struct Show { keeper: usize, moth: usize, all: [usize; 5], shows: Cell<usize> }
fn tableread(k: &mut Kit) {
    k.platform(PLANK, 7.0, -4.2, 3.6);
    let folds = [paint(0x6e1f2e), paint(0x9c2f3c)];
    let gilt = paint(0xe0b04c);
    k.floor(PLANK, crate::map::rect(-4.4, 4.4, -4.1, -1.0), 0.4, 0.4);
    for i in 0..26 { k.cube(folds[i % 2], -5.6 + i as f32 * 0.45, 0.0, -4.1 + (i % 2) as f32 * 0.08, 0.46, 4.4, 0.2); }
    for s in [-1.0, 1.0] {
        for i in 0..4 { k.cube(folds[i % 2], s * (4.6 + i as f32 * 0.34), 0.0, -1.6 + (i % 2) as f32 * 0.1, 0.36, 4.2, 0.3); }
        k.block(s * 5.15 - 0.75, s * 5.15 + 0.75, -2.0, -1.2);
    }
    k.cube(folds[1], 0.0, 3.75, -1.5, 12.0, 0.75, 0.3);
    k.cube(gilt, 0.0, 3.65, -1.36, 12.0, 0.12, 0.1);
    k.block(-6.0, 6.0, -4.4, -3.8);
    for i in 0..7 { let x = -3.6 + i as f32 * 1.2; k.cube(COPPER, x, 0.36, -1.05, 0.34, 0.2, 0.2); k.cube(GLOW_WARM, x, 0.42, -1.14, 0.24, 0.14, 0.1); }
    for x in [-2.0, 2.0] { k.lamp(x, 1.4, -0.6, 0xffb060, 14.0, 8.0); }
    for (x, z) in [(-4.4, 1.0), (-2.9, 1.2), (3.0, 1.2), (4.5, 1.0)] { k.cube(DARKWOOD, x, 0.0, z, 1.0, 0.5, 0.5); k.block(x - 0.5, x + 0.5, z - 0.25, z + 0.25); }
    let (keeper, moth) = (k.person(Who::Marlowe, -1.7, -2.4, Facing::Right), k.person(Who::Tilda, 1.7, -2.4, Facing::Left));
    let (a, b) = (k.person(Who::Moss, 3.1, 1.75, Facing::Up), k.small(Who::Agent, 4.5, 1.6, Facing::Up, 0.8));
    let fenn = k.person(Who::Fenn, -2.9, 2.0, Facing::Up);
    let s = Rc::new(Show { keeper, moth, all: [keeper, moth, fenn, a, b], shows: Cell::new(0) });
    k.aim("Talk to Fenn about tonight's script");
    k.meet(fenn, "Talk to Fenn", 1.7, None, script!(s, { perform(s).await }));
}
async fn line_of(i: usize, v: Voice, t: &str) {
    who(i, &mut |a| a.pose = Pose::Cast);
    say(&v, t, &[]).await;
    who(i, &mut |a| a.pose = Pose::Stand);
}
async fn perform(s: Rc<Show>) {
    if s.shows.get() == 0 {
        tell(&FENN, &[
            "Thank goodness. I've read this scene so many times it's gone silent. I need to hear somebody else say it.",
            "It's short. A lighthouse keeper, and a moth. The moth's last line isn't written. You choose it.",
        ]).await;
    }
    const LINES: [&str; 3] = ["I've had a career change.", "One of us had to be.", "I brought a candle."];
    let last = LINES[say(&FENN, "\"You're very calm, for a moth.\" And the moth says...", &LINES).await];
    let a = say(&FENN, "Lovely. How should the Keeper sound?", &VOICES).await;
    let b = say(&FENN, "And the Moth?", &VOICES).await;
    tell(&FENN, &["Places, everyone. Quiet, please. That includes the sea."]).await;
    g().ui.bars(true);
    frame(Look { at: v3(0.0, 1.7, -2.4), dist: 8.0, up: 0.8, secs: 1.4, wide: 0.0 }).await;
    let (keeper, moth) = (Voice(Some(Who::Marlowe), "The Keeper", PITCH[a]), Voice(Some(Who::Tilda), "The Moth", PITCH[b]));
    line_of(s.keeper, keeper, "The lamp went out at nine.").await;
    line_of(s.moth, moth, "I know. I was in it.").await;
    spawn_here(frame(Look { at: v3(0.0, 1.6, -2.4), dist: 6.0, up: 0.4, secs: 2.5, wide: 0.0 }));
    line_of(s.keeper, keeper, "You're very calm, for a moth.").await;
    line_of(s.moth, moth, last).await;
    let all = |pose| for i in s.all { who(i, &mut |a| a.pose = pose) };
    all(Pose::Cheer);
    for i in 0..3 { cheer(-2.0 + i as f32 * 2.0, 2.8, -2.0, &[0xffcb6b, 0xf28a9a, 0xfff1c4], 20); chime(3 + i * 2); wait(0.45).await; }
    wait(0.6).await;
    all(Pose::Stand);
    g().ui.bars(false);
    unframe();
    s.shows.set(s.shows.get() + 1);
    say(&FENN, if a == b { "They sound like the same person. Honestly? That might be the twist." } else { "There it is. You only find out what a line does when somebody says it back to you." }, &[]).await;
    wrap(&FENN, "The cast is only ours, sorry. But TableRead does this for your script: a voice for each character, and notes pinned to the exact lines. New draft? The notes come along. It's free, for Mac and Windows.").await;
}

// ---------------------------------------------------------------- Open Cinescript: three shots on a budget
pub const CINESCRIPT: Place = Place { slug: "open-cinescript", sub: "Stage four, quiet on set", feel: Feel { sky: 0x8fa8cc, ground: 0x403c50, ambient: 1.15, key: 0xcfd8ff, power: 1.1, fog: 0x4e5470 }, build: cinescript };
const VIV: Voice = Voice(Some(Who::Viv), "Viv", 560.0);
const SCENES: [&str; 3] = ["1. The lamp goes out.", "2. The keeper runs.", "3. The light comes back."];
struct Set { lamp: usize, beam: Option<usize>, rig: usize, board: usize, star: usize, viv: usize, picks: RefCell<Vec<usize>> }
fn cost(picks: &[usize]) -> i32 { picks.iter().map(|p| SHOTS[*p].cost).sum() }
fn shot_list(picks: &[usize]) -> Vec<Line> {
    let mut all = vec![line("Shot list", "#fff1c4", 26.0)];
    for (i, s) in SCENES.iter().enumerate() {
        all.push(line(*s, "#cfe0ea", 18.0));
        all.push(line(format!("   {}", picks.get(i).map_or("...", |p| SHOTS[*p].name)), "#6fe0cf", 18.0));
    }
    let sum = cost(picks);
    if sum > 0 { all.push(line(format!("Estimate: {sum} of {SHOT_BUDGET}"), if sum > SHOT_BUDGET { "#ff9a7a" } else { "#ffcb6b" }, 22.0)); }
    all
}
fn cinescript(k: &mut Kit) {
    k.platform(COBBLE, 7.4, -4.4, 3.6);
    // the set: a painted night, a small lighthouse, and the struts that hold it up
    let (night, night2, wave, moon) = (paint(0x22345c), paint(0x2e4a78), paint(0x3a6f8c), glow_paint(0xfff3cf, 1.4));
    k.cube(night, 0.0, 0.0, -4.2, 9.6, 4.6, 0.16);
    k.cube(night2, 0.0, 0.1, -4.1, 9.2, 1.7, 0.1);
    k.m().with(Pose3::at(-3.1, 3.5, -4.1).then(Pose3::rot_x(PI / 2.0)), |m| m.cyl(moon, 0.0, 0.0, 0.0, 0.5, 0.5, 0.03, 14));
    for i in 0..12 {
        k.cube(moon, -4.2 + ((i * 37) % 85) as f32 / 10.0, 2.4 + ((i * 53) % 19) as f32 / 10.0, -4.08, 0.07, 0.07, 0.05);
        k.cube(wave, -4.2 + i as f32 * 0.76, 0.0, -3.9, 0.7, 0.34 + (i % 2) as f32 * 0.14, 0.12);
    }
    k.block(-5.0, 5.0, -4.5, -3.7);
    k.cyl(PALE, 1.6, 0.0, -2.6, 0.95, 0.65, 2.9, 10);
    k.cyl(ROOF_RED, 1.6, 1.1, -2.6, 0.9, 0.81, 0.5, 10);
    k.cyl(DARKWOOD, 1.6, 2.9, -2.6, 0.85, 0.85, 0.1, 10);
    k.cyl(ROOF_RED, 1.6, 3.65, -2.6, 0.75, 0.05, 0.6, 10);
    k.cube(DARKWOOD, 1.6, 0.0, -1.72, 0.6, 1.1, 0.16);
    k.round(1.6, -2.6, 1.0);
    let lamp = k.prop(1.6, 2.975, -2.6, |m| m.cyl(GLOW_WARM, 0.0, 0.0, 0.0, 0.45, 0.45, 0.65, 10));
    let beam = k.lamp(1.6, 3.4, -1.8, 0xffcb7a, 24.0, 12.0);
    // camera on its rails, studio lights, shot board
    for z in [1.3, 1.8] { k.cube(COPPER, -2.4, 0.02, z, 5.4, 0.06, 0.1); }
    let rig = k.prop(-3.6, 0.0, 1.55, |m| {
        m.cube(DARKWOOD, 0.0, 0.1, 0.0, 0.8, 0.14, 0.7);
        m.cube(COPPER, 0.0, 0.2, 0.0, 0.12, 1.1, 0.12);
        m.cube(DARKWOOD, 0.0, 1.25, 0.0, 0.5, 0.45, 0.8);
        m.cyl(COPPER, -0.16, 1.68, 0.12, 0.26, 0.26, 0.12, 10);
        m.cyl(COPPER, 0.16, 1.68, -0.2, 0.26, 0.26, 0.12, 10);
        m.cube(GLOW_TEAL, 0.0, 1.35, -0.45, 0.24, 0.24, 0.08);
    });
    k.round(-3.6, 1.55, 0.55);
    k.lamp(-5.6, 3.0, -1.6, 0xbcd0ff, 12.0, 9.0);
    k.cube(DARKWOOD, -5.8, 0.0, -1.6, 0.12, 2.8, 0.12);
    k.boxy(GLOW_TEAL, -5.7, 2.8, -1.5, 0.5, 0.5, 0.2, 0.6);
    k.round(-5.8, -1.6, 0.2);
    let board = k.screen(5.7, 1.9, 0.0, (2.9, 2.4), BOARD_PAPER, &shot_list(&[]));
    for x in [4.5, 6.9] { k.cube(DARKWOOD, x, 0.0, -0.1, 0.12, 3.2, 0.12); }
    k.block(4.3, 7.1, -0.3, 0.1);
    let star = k.person(Who::Marlowe, -1.2, -2.0, Facing::Right);
    let viv = k.person(Who::Viv, -1.4, 0.5, Facing::Right);
    let s = Rc::new(Set { lamp, beam, rig, board, star, viv, picks: RefCell::default() });
    k.aim("Talk to Viv about the shot list");
    k.meet(viv, "Talk to Viv", 1.7, None, script!(s, {
        if s.picks.borrow().is_empty() { tell(&VIV, &["You're the director? You are now. We've got a script, three lines long, and a camera that goes where you say."]).await; }
        plan(&s).await;
        tell(&VIV, &["Quiet on set. Rolling."]).await;
        roll(&s).await;
        tell(&VIV, &["Cut! That was a script a minute ago. I still get a lump in my throat."]).await;
        wrap(&VIV, "Open Cinescript turns a script into a video one shot at a time, and estimates the cost before it spends. It's an early beta. So is the lighthouse, don't lean on it.").await;
    }));
}
const BOARD_PAPER: &str = "#1a2432";
async fn plan(s: &Set) {
    let choices = SHOTS.map(|x| format!("{} ({})", x.name, x.cost));
    let choices = [0, 1, 2].map(|i| choices[i].as_str());
    let show = || draw_screen(s.board, BOARD_PAPER, &shot_list(&s.picks.borrow()), None);
    loop {
        s.picks.borrow_mut().clear();
        show();
        for (i, scene) in SCENES.iter().enumerate() {
            let pick = say(&VIV, &format!("Shot {scene} How do you see it?"), &choices).await;
            s.picks.borrow_mut().push(pick);
            show();
            chime(i + 1);
        }
        let sum = cost(&s.picks.borrow());
        if sum <= SHOT_BUDGET { say(&VIV, &format!("That's {sum} credits, and we've got {SHOT_BUDGET}. See? You find out before you spend it."), &[]).await; return; }
        if say(&VIV, &format!("That comes to {sum} credits. The purse says {SHOT_BUDGET}."), &["Choose cheaper shots", "Render on our own machine"]).await == 1 {
            tell(&VIV, &["Local it is. It costs nothing but patience, and I brought a sandwich."]).await;
            return;
        }
    }
}
fn lamp_on(s: &Set, on: bool) {
    part(s.lamp, &mut |p| p.tint = (!on).then(|| crate::scene::linear(0x3a4048)));
    light(s.beam, if on { 26.0 } else { 0.0 });
}
/// One shot: cut to where it starts, then move while `go` happens in front of the camera.
async fn film(s: &Set, i: usize, at: V3, go: impl Future<Output = ()>) {
    let shot = &SHOTS[s.picks.borrow()[i]];
    frame(Look { at, dist: shot.dist, up: shot.up, secs: 0.01, wide: 0.0 }).await;
    let to = v3(at.x, at.y + if shot.rise > 3.0 { 0.8 } else { 0.0 }, at.z);
    both(frame(Look { at: to, dist: shot.to, up: shot.rise, secs: 2.7, wide: 0.0 }), both(go, wait(2.9))).await;
}
async fn roll(s: &Set) {
    let crew = |on: bool| { part(s.rig, &mut |p| p.shown = on); for i in [s.viv, HERO] { who(i, &mut |a| a.shown = on); } };
    g().ui.bars(true);
    crew(false);
    film(s, 0, v3(0.8, 1.9, -2.6), async {
        lamp_on(s, true);
        wait(1.1).await;
        for on in [false, true, false] { lamp_on(s, on); sfx(Sfx::Tick); wait(0.14).await; }
        who(s.star, &mut |a| a.pose = Pose::Hurt);
    }).await;
    place(s.star, -4.4, -1.6);
    film(s, 1, v3(-1.0, 1.4, -1.8), async { wait(0.3).await; go(s.star, 0.4, -1.5, 2.6).await; who(s.star, &mut |a| a.facing = Facing::Up); }).await;
    film(s, 2, v3(1.2, 2.0, -2.4), async {
        wait(0.9).await;
        lamp_on(s, true);
        sfx(Sfx::Cast);
        cheer(1.6, 3.4, -2.0, &GOLD, 40);
        who(s.star, &mut |a| { a.facing = Facing::Down; a.pose = Pose::Cheer; });
    }).await;
    who(s.star, &mut |a| { a.pose = Pose::Stand; a.facing = Facing::Right; });
    place(s.star, -1.2, -2.0);
    crew(true);
    g().ui.bars(false);
    unframe();
}
