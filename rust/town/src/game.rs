//! The running game: walking, talking, the way between places, and the one frame that ties it together.
use crate::battle::End;
use crate::cast::{Facing, Pose, Who};
use crate::content::*;
use crate::fight::Fight;
use crate::kit::Kit;
use crate::map::{Ground, Solid};
use crate::math::*;
use crate::moves::{self, Moves};
use crate::page::*;
use crate::places::PLACES;
use crate::run::{self, Task, spawn, tween};
use crate::scene::{Actor, Scene};
use crate::sound::{Sfx, Song, Sound};
use crate::stage::{Camera, Finish, Stage};
use crate::town::{PEOPLE, SETS, Town, VENDORS, Vendor};
use crate::ui::Ui;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use web_sys::{HtmlElement, KeyboardEvent, PointerEvent};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Walk, Busy, Battle }

/// Something you can walk up to and use.
pub struct Spot {
    pub id: &'static str,
    /// Someone in the scene, who may move about.
    pub who: Option<usize>,
    pub x: f32, pub z: f32, pub reach: f32,
    pub label: String,
    pub hidden: Option<Box<dyn Fn() -> bool>>,
    pub run: Box<dyn Fn() -> Task>,
}
impl Spot {
    pub fn new(id: &'static str, x: f32, z: f32, reach: f32, label: &str, run: impl Fn() -> Task + 'static) -> Spot { Spot { id, who: None, x, z, reach, label: label.into(), hidden: None, run: Box::new(run) } }
    pub(crate) fn at(&self) -> (f32, f32) { self.who.map_or((self.x, self.z), |i| scene(|s| (s.actors[i].at.x, s.actors[i].at.z))) }
}
/// Where the camera is and what it looks at, for this shape of screen and lens.
pub type Shot = Box<dyn Fn(f32, f32) -> (V3, V3)>;
pub(crate) struct Heading { pub path: Vec<(f32, f32)>, pub spot: Option<Rc<Spot>>, pub stuck: f32 }
#[derive(Clone, Copy)]
pub(crate) struct Drag { id: i32, x: f32, y: f32, pub way: Option<(f32, f32)>, at: f64 }

pub struct Game {
    pub ui: Ui, pub sound: Sound, pub stage: RefCell<Stage>, pub town: RefCell<Town>,
    pub hero: RefCell<Actor>, pub kit: RefCell<Option<Rc<Kit>>>, pub fight: RefCell<Option<Fight>>,
    pub touch: bool, pub flash: Cell<f32>, pub closed: Cell<bool>,
    ground: Ground, spots: Vec<Rc<Spot>>,
    pub(crate) mode: Cell<Mode>, wipe: Cell<f32>, ending: Cell<bool>,
    /// The front page has handed over the screen.
    live: Cell<bool>,
    pub(crate) lead: Cell<V3>, view: Cell<(V3, V3)>, shot: RefCell<Option<Shot>>, glide: Cell<Option<(V3, V3, f32)>>, sink: Cell<f32>, pub moves: Moves,
    /// Where a conversation or the menu has just sent us.
    trip: Cell<Option<&'static str>>,
    been: RefCell<Vec<&'static str>>, won: Cell<bool>, met: Cell<bool>, told: Cell<bool>,
    pub(crate) near: RefCell<Option<Rc<Spot>>>, pub(crate) heading: RefCell<Option<Heading>>, pub(crate) keys: RefCell<Vec<String>>, pub(crate) drag: Cell<Option<Drag>>, stick: HtmlElement,
    /// On a phone, where the thumb goes to jump.
    leap: Option<HtmlElement>,
    rested: Cell<f64>,
}
thread_local! { static GAME: Cell<Option<&'static Game>> = const { Cell::new(None) } }
/// There is one game on the page at a time, and it lives as long as the page does.
pub fn g() -> &'static Game { GAME.get().expect("the game is open") }
pub fn running() -> Option<&'static Game> { GAME.get().filter(|g| !g.closed.get()) }

/// The scene the visitor is in.
pub fn scene<R>(f: impl FnOnce(&mut Scene) -> R) -> R {
    match here() { Some(k) => f(&mut k.scene.borrow_mut()), None => f(&mut g().town.borrow_mut().scene) }
}
pub fn here() -> Option<Rc<Kit>> { g().kit.borrow().clone() }
pub(crate) fn ground<R>(f: impl FnOnce(&Ground) -> R) -> R { match here() { Some(k) => f(&k.ground), None => f(&g().ground) } }
pub fn fight<R>(f: impl FnOnce(&mut Fight) -> R) -> R { f(g().fight.borrow_mut().as_mut().expect("a fight is on")) }
pub fn hero<R>(f: impl FnOnce(&mut Actor) -> R) -> R { f(&mut g().hero.borrow_mut()) }
pub fn place_hero(x: f32, z: f32) { let y = ground(|g| g.height(x, z)); hero(|h| h.at = v3(x, y, z)); }
fn person<R>(i: usize, f: impl FnOnce(&mut Actor) -> R) -> R { f(&mut g().town.borrow_mut().scene.actors[i]) }

const SAVE: &str = "gc-town";
fn remember() {
    let g = g();
    let mut words: Vec<&str> = g.been.borrow().clone();
    for (on, w) in [(&g.won, "won"), (&g.met, "met"), (&g.told, "told")] { if on.get() { words.push(w); } }
    save(SAVE, &words.join(" "));
}

/// Wire everything up and start the clock.
pub fn start(ui: Ui, stage: Stage, mut town: Town, touch: bool) -> &'static Game {
    let memory = saved(SAVE).unwrap_or_default();
    let knows = |w: &str| memory.split(' ').any(|m| m == w);
    let been: Vec<&'static str> = PLACES.iter().map(|p| p.slug).filter(|s| knows(s)).collect();
    town.set_marks(been.len());
    town.set_lit(knows("won") as u8 as f32);
    let ground = crate::town::ground();
    let at = v3(0.0, 0.0, 3.2);
    let stick = node("<div class=\"vq-stick\" hidden><i></i></div>");
    let _ = ui.root.append_child(&stick);
    let leap = touch.then(|| {
        let b = node("<button type=\"button\" class=\"vq-panel\" aria-label=\"Jump\" hidden style=\"position:absolute;right:max(16px,env(safe-area-inset-right));bottom:calc(max(28px,env(safe-area-inset-bottom)) + 84px);width:76px;height:76px;padding:0;display:grid;place-items:center\"><svg width=\"34\" height=\"30\" viewBox=\"0 0 17 15\" fill=\"#ffcb6b\" shape-rendering=\"crispEdges\"><path d=\"M8 0h1v1h1v1h1v1h1v1h1v1h1v1h1v1h-4v4h-5v-4h-4v-1h1v-1h1v-1h1v-1h1v-1h1v-1h1zM4 13h9v2h-9z\"/></svg></button>");
        let _ = ui.layer.append_child(&b);
        on(&b, "pointerdown", |e: PointerEvent| { e.prevent_default(); crate::game::g().sound.unlock(); moves::press(); });
        for end in ["pointerup", "pointercancel", "pointerleave"] { on(&b, end, |_: PointerEvent| moves::release()); }
        b
    });
    let moves = Moves::new(&ground);
    (town.scene.birds, town.scene.motes) = (moves::gulls(), moves::motes());
    let g: &'static Game = Box::leak(Box::new(Game {
        ui, sound: Sound::default(), stage: RefCell::new(stage), town: RefCell::new(town), hero: RefCell::new(Actor::new(Who::Wayfarer, at, Facing::Up)), kit: RefCell::default(), fight: RefCell::default(),
        touch, flash: Cell::new(0.0), closed: Cell::new(false), ground, spots: town_spots(), mode: Cell::new(Mode::Busy), wipe: Cell::new(0.0), ending: Cell::new(false), live: Cell::new(false),
        lead: Cell::new(at), view: Cell::new((at, at)), shot: RefCell::default(), glide: Cell::new(None), sink: Cell::new(0.0), moves, trip: Cell::new(None),
        been: RefCell::new(been), won: Cell::new(knows("won")), met: Cell::new(knows("met")), told: Cell::new(knows("told")),
        near: RefCell::default(), heading: RefCell::default(), keys: RefCell::default(), drag: Cell::new(None), stick, leap, rested: Cell::new(0.0),
    }));
    let first = GAME.replace(Some(g)).is_none();
    play_home();
    listen(g, first);
    spawn(async {
        crate::game::g().ui.open().await;
        crate::game::g().live.set(true);
        resume();
    });
    g
}
/// The town's own music, which the lamp makes brighter.
fn play_home() { let g = g(); g.sound.play(Some(if g.won.get() { Song::Lit } else { Song::Town })); }
/// The signs over the stalls, once their lettering is ready.
pub fn hang_signs() {
    let g = g();
    let mut words: Vec<_> = VENDORS.iter().map(|v| crate::signs::name(&mut g.stage.borrow_mut(), v.project, v.kind.color(), v3(v.x, 2.5, v.z))).collect();
    for (x, z, i) in SETS { words.push(crate::signs::name(&mut g.stage.borrow_mut(), &format!("{} {}", if GAMES[i].2 { "Play" } else { "Watch" }, GAMES[i].1), "#ffcb6b", v3(x, 2.15, z))); }
    g.town.borrow_mut().scene.words = words;
}

// ---------------------------------------------------------------- talking
/// Someone speaks. Returns which reply was picked.
pub async fn talk(who: impl Into<Option<Who>>, name: &str, text: &str, choices: &[&str]) -> usize {
    let choices: Vec<String> = choices.iter().map(|c| c.to_string()).collect();
    g().ui.say(who.into(), name, text, &choices).await
}
async fn grant(text: &str, choices: &[&str]) -> usize { talk(Who::Grant, "Grant", text, choices).await }
fn left() -> bool { g().trip.get().is_some() }
fn set_goal() {
    let g = g();
    let n = g.been.borrow().len();
    let t = if let Some(k) = here() { k.goal.borrow().clone() }
        else if !g.won.get() { if g.met.get() { "Face Scope Creep at the top of the stairs." } else { "The Great Lamp is out. Find Grant by the basin." }.into() }
        else if n == 0 { "The lamp is lit. Every stall is a project. Scope Creep is back for a rematch.".into() }
        else if g.told.get() { "Every lamp is lit. The town is yours.".into() }
        else { format!("{n} of {} places finished. {}", PLACES.len(), if n < PLACES.len() { "Ask a keeper where to go next." } else { "Go and tell Grant." }) };
    g.ui.set_goal(&t);
}
pub fn refresh_goal() { set_goal() }

async fn meet_grant() {
    let g = g();
    if g.been.borrow().len() == PLACES.len() && !g.told.get() {
        g.told.set(true);
        remember();
        grant("All of them? I don't think I've visited every place in one evening, and I live here.", &[]).await;
        grant("Look up at the terrace wall. One lamp for each place you finished. That's you, that is.", &[]).await;
        if !g.ui.still.get() { spawn(async {
            for i in 0..6usize {
                g.sound.chime(i + 2);
                let colors: [&[u32]; 3] = [&[0xffcb6b, 0xfff1c4], &[0x6fe0cf, 0xe8fffb], &[0xf28a6a, 0xffd9b0]];
                g.town.borrow_mut().scene.burst(v3(-5.0 + i as f32 * 2.0, 5.0 + (i % 3) as f32 * 1.2, -7.0), colors[i % 3], 40, 6.0, 3.0, 0.16, 0.0);
                run::wait(0.25).await;
            }
        }); }
        if grant("If one of them stuck with you, tell me which. It helps me choose what to work on next.", &["Write to Grant", "Stay a while"]).await == 0 { g.ui.menu("contact", "").await; }
        return;
    }
    if g.won.get() { grant("You lit it! From here you can see everything I'm working on, and most of what I'm avoiding.", &[]).await; }
    else if !g.met.get() {
        grant("Oh good, a visitor. Hi, I'm Grant. This whole quay is stuff I've built, and normally you could see it better.", &[]).await;
        grant("See that thing by the lamp? That's Scope Creep. It started as one small extra feature. Then it ate the light.", &[]).await;
        g.met.set(true);
        remember();
    } else { grant("Still there. Still growing. I keep hearing it say \"while we're at it.\"", &[]).await; }
    loop {
        let (ask, first, last) = if g.won.get() { ("What can I do for you?", "Fight Scope Creep again", "See you around") } else { ("Pip and I will back you up. Ready?", "Let's go fight it", "I'll look around first") };
        match grant(ask, &[first, "Who are you, really?", "How do I reach you?", last]).await {
            0 => return battle().await,
            1 => {
                grant("One developer. I make the games, the creative tools I wanted and couldn't find, and the platforms that hold them up.", &[]).await;
                if grant("It runs less like a studio and more like a save file with a lot of active quests.", &["Read the whole story", "Got it"]).await == 0 { g.ui.menu("story", "").await; }
            }
            2 => if grant(&format!("Write to me at {EMAIL}. Telling me what to build next is encouraged."), &["Open contact page", "Got it"]).await == 0 { g.ui.menu("contact", "").await; },
            _ => return,
        }
        if left() { return; }
    }
}

/// Someone who looks after one kind of project: who they are in `PEOPLE`, then what they say.
struct Keeper { at: usize, name: &'static str, lane: Lane, hello: &'static str, after: &'static str, more: &'static str }
const KEEPERS: [Keeper; 4] = [
    Keeper { at: 2, name: "Inka, the Workshop", lane: Lane::Tool, hello: "Mind the ink. Every tool on this bench exists because Grant wanted it and couldn't find it. Which one shall I hand you?",
        after: "I can finally see my own bench again! Go on, pick one up.", more: "Anything else off the bench?" },
    Keeper { at: 1, name: "Pip, the Great Oak", lane: Lane::Game, hello: "You're new! Smell like boat. The games live in my tree. Rules are simple: play one, then tell everyone I'm the top sqwirl.",
        after: "Did you SEE my acorns? Did you see them? Pick a game. Winners pick games.", more: "One more? There's always one more. That's how trees work." },
    Keeper { at: 3, name: "Tock, the Engine House", lane: Lane::Infra, hello: "Greetings. I am Tock. Beneath this floor are the systems nobody thanks. I thank them hourly. Select one for inspection.",
        after: "Lamp output: nominal. Morale: also nominal. For me this is joy. Select a system.", more: "Further inspection is permitted." },
    Keeper { at: 4, name: "Captain Odile, the Sky Dock", lane: Lane::Platform, hello: "These are the far-off ones: prototypes and drawings, mostly. I fly toward them so they'll be nearer by the time you arrive. Care to see a chart?",
        after: "With the lamp lit I could fly to any of them blindfolded. Which chart?", more: "Another heading?" },
];
async fn keeper(k: &'static Keeper) {
    let who = PEOPLE[k.at].0;
    let list: Vec<&Project> = PROJECTS.iter().filter(|p| p.lane == k.lane).collect();
    let mut names: Vec<&str> = list.iter().map(|p| p.name).collect();
    names.push("Goodbye");
    let mut line = if g().won.get() { k.after } else { k.hello };
    loop {
        let i = talk(who, k.name, line, &names).await;
        let Some(p) = list.get(i) else { return };
        match talk(who, k.name, p.tagline, &["Take me there", "Read about it", "Something else"]).await {
            0 => return g().trip.set(Some(p.slug)),
            1 => g().ui.menu("roster", p.slug).await,
            _ => {}
        }
        if left() { return; }
        line = k.more;
    }
}
async fn vendor(v: &'static Vendor) {
    let mut line = v.pitch;
    let board = g().ui.has_board();
    let extra = if let Some(t) = GAMES.iter().find(|g| g.0 == v.slug) { Some(if t.2 { "Watch and play it" } else { "Watch the trailer" }) } else if v.slug == "upfund" { Some("How does it work?") } else { None };
    let mut choices = vec!["Show me", "Read about it"];
    choices.extend(extra);
    if v.slug == "upfund" { choices.push("Show me the quest log"); }
    if board { choices.push("Suggest what's next"); }
    choices.push("Goodbye");
    loop {
        match choices[talk(v.who, v.name, line, &choices).await] {
            "Show me" => return g().trip.set(Some(v.slug)),
            "Read about it" => g().ui.menu("roster", v.slug).await,
            "Watch and play it" | "Watch the trailer" => g().ui.watch(v.slug).await,
            "How does it work?" => g().ui.menu("fund", "").await,
            "Show me the quest log" => g().ui.menu("quests", "").await,
            "Suggest what's next" => g().ui.menu("ideas", v.slug).await,
            _ => return,
        }
        if left() { return; }
        line = "Anything else?";
    }
}

fn town_spots() -> Vec<Rc<Spot>> {
    let mut all = vec![];
    let mut meet = |who: usize, id, label: String, run: Box<dyn Fn() -> Task>| all.push(Spot { id, who: Some(who), x: 0.0, z: 0.0, reach: 1.75, label, hidden: None, run });
    meet(0, "grant", "Talk to Grant".into(), Box::new(|| Box::pin(meet_grant())));
    for k in &KEEPERS { meet(k.at, "keeper", format!("Talk to {}", k.name.split(',').next().unwrap_or("").trim_start_matches("Captain ")), Box::new(move || Box::pin(keeper(k)))); }
    for (i, v) in VENDORS.iter().enumerate() { meet(PEOPLE.len() + i, v.slug, format!("Talk to {}", v.name), Box::new(move || Box::pin(vendor(v)))); }
    meet(5, "bit", "Talk to Bit".into(), Box::new(|| Box::pin(async {
        talk(Who::Bit, "Bit", if g().won.get() { "I can see my house from here. I could before, but now it's shiny." } else { "I'm going to be a developer when I grow up. Grant says you don't have to do them in that order." }, &[]).await;
    })));
    meet(6, "merge", "Talk to Old Merge".into(), Box::new(|| Box::pin(async {
        let won = g().won.get();
        talk(Who::Merge, "Old Merge", if won { "Light's back. Now the fish can see me coming. Mixed blessing." } else { "Evening. Mind the third plank. I've resolved it twice and it keeps coming back." }, &[]).await;
        if !won { talk(Who::Merge, "Old Merge", "Square's just up the pier. Folk there will show you what's been built. If you'd sooner read than walk, press Menu.", &[]).await; }
    })));
    for (x, z, i) in SETS {
        let (slug, name, play) = GAMES[i];
        all.push(Spot::new("tv", x, z, 1.7, &if play { format!("Watch and play {name}") } else { format!("Watch the {name} trailer") }, move || Box::pin(async move { g().ui.watch(slug).await; })));
    }
    all.push(Spot::new("board", -4.1, -3.6, 1.6, "Read the notice board", || Box::pin(async {
        let (says, choices, tabs): (_, &[&str], &[&str]) = if g().ui.has_board() { ("WANTED: one lamp, lit. ALSO: what should get built next? Votes welcome.", &["All projects", "The ship list", "Vote on ideas", "Step away"], &["roster", "ships", "ideas"]) }
            else { ("WANTED: one lamp, lit. ALSO: quests, many, various. Apply within.", &["All projects", "The ship list", "The quest log", "Step away"], &["roster", "ships", "quests"]) };
        if let Some(tab) = tabs.get(talk(None, "Notice board", says, choices).await) { g().ui.menu(tab, "").await; }
    })));
    all.push(Spot { hidden: Some(Box::new(|| !g().town.borrow().scene.monsters[0].shown)), ..Spot::new("creep", 0.0, -10.0, 2.5, "Face Scope Creep", || Box::pin(async {
        let g = g();
        let line = if g.won.get() { "\"You're back! Great, because I've had some thoughts since the launch. Just small ones. Forty small ones.\"" } else if g.met.get() { "\"Oh, you're here! Quick question. Two quick questions. Do you have a minute? It's just a small change.\"" } else { "\"New person! Perfect. Could you also just...\"" };
        if talk(None, "Scope Creep", line, &["Fight", "Back away slowly"]).await == 0 { battle().await; }
    })) });
    all.into_iter().map(Rc::new).collect()
}

// ---------------------------------------------------------------- the places
pub fn can_visit(slug: &str) -> bool { let g = g(); g.mode.get() != Mode::Battle && g.live.get() && !g.ending.get() && here().is_none_or(|k| k.project.slug != slug) }
pub fn has_been(slug: &str) -> bool { g().been.borrow().contains(&slug) }
pub fn go_to(slug: &'static str) {
    let g = g();
    if g.mode.get() == Mode::Walk { g.mode.set(Mode::Busy); g.heading.take(); spawn(visit(slug)); } else { g.trip.set(Some(slug)); }
}
/// The visitor has done what there is to do in this place.
pub fn finish(slug: &'static str) {
    let g = g();
    g.sound.sfx(Sfx::Heal);
    if g.been.borrow().contains(&slug) { return; }
    g.been.borrow_mut().push(slug);
    remember();
    let n = g.been.borrow().len();
    g.town.borrow_mut().set_marks(n);
    g.ui.place_card("Place finished", &format!("{n} of {}", PLACES.len()), true);
}
async fn cover(secs: f32) { tween(secs, |t| g().wipe.set(t)).await }
async fn uncover(secs: f32) { tween(secs, |t| g().wipe.set(1.0 - t)).await }
fn arrive(x: f32, z: f32, f: Facing) {
    place_hero(x, z);
    g().near.take(); // it was in the scene we've just left
    g().moves.reset();
    hero(|h| { h.facing = f; h.pose = Pose::Stand; });
    g().lead.set(hero(|h| h.at));
}
async fn visit(slug: &'static str) {
    let g = g();
    g.mode.set(Mode::Busy);
    g.ui.walking(false);
    g.sound.sfx(Sfx::Cast);
    cover(0.55).await;
    clear_place();
    let place = PLACES.iter().find(|p| p.slug == slug).unwrap();
    let k = Rc::new(Kit::build(place));
    let start = k.start;
    *g.kit.borrow_mut() = Some(k);
    g.sound.play(Some(Song::Place(project(slug).lane as usize)));
    arrive(0.0, start, Facing::Up);
    uncover(0.6).await;
    g.ui.place_card(project(slug).name, place.sub, false);
    resume();
}
fn clear_place() {
    let g = g();
    run::end_visit(); // anything still going on over there stops with the visit
    g.shot.take();
    g.glide.set(None);
    g.ui.bars(false);
    if g.kit.take().is_some() {
        g.stage.borrow_mut().wipe_words();
        g.town.borrow_mut().scene.stale = true;
        hero(|h| h.shown = true);
    }
}
async fn leave() {
    let g = g();
    let lane = here().map_or(Lane::Tool, |k| k.project.lane);
    g.sound.sfx(Sfx::Back);
    cover(0.45).await;
    clear_place();
    let k = KEEPERS.iter().find(|k| k.lane == lane).map_or(v3(0.0, 0.0, 2.0), |k| person(k.at, |a| a.at));
    let crowd = solids();
    let (x, z) = [(0.2, 1.4), (-1.3, 0.5), (1.3, 0.5), (0.0, 1.9)].map(|(x, z)| (k.x + x, k.z + z)).into_iter().find(|p| g.ground.can_stand(p.0, p.1, &crowd)).unwrap_or((0.0, 3.4));
    arrive(x, z, Facing::Down);
    play_home();
    uncover(0.6).await;
}

/// Take the camera, or hand it back with `None`.
pub fn aim_camera(s: Option<Shot>) {
    let g = g();
    if s.is_none() && g.shot.borrow().is_some() { let (eye, at) = g.view.get(); g.glide.set(Some((eye, at, 0.0))); }
    *g.shot.borrow_mut() = s;
}
pub fn view() -> (V3, V3) { g().view.get() }

// ---------------------------------------------------------------- the fight
async fn battle() {
    let g = g();
    g.mode.set(Mode::Battle);
    g.ui.walking(false);
    g.sound.play(None);
    g.sound.sfx(Sfx::Wipe);
    cover(if g.ui.still.get() { 0.3 } else { 0.95 }).await;
    let f = Fight::new(&mut g.stage.borrow_mut());
    *g.fight.borrow_mut() = Some(f);
    g.sound.play(Some(Song::Battle));
    spawn(uncover(0.7));
    let end = crate::fight::run().await;
    cover(0.6).await;
    g.fight.take();
    run::end_visit(); // flinches and the like
    g.flash.set(0.0);
    g.town.borrow_mut().scene.stale = true;
    g.mode.set(Mode::Busy);
    if end == End::Won { return ending().await; }
    arrive(0.0, 3.4, Facing::Up);
    play_home();
    uncover(0.7).await;
    if end == End::Lost { grant("We've all said yes to too much. When it swells up, tell it no. Then hit it. Come find me when you're ready.", &[]).await; }
}
async fn ending() {
    let g = g();
    g.ending.set(true);
    g.won.set(true);
    g.met.set(true);
    remember();
    {
        let mut t = g.town.borrow_mut();
        t.scene.monsters[0].shown = false;
        t.set_lit(0.0); // a rematch puts the light out again
        let y = g.ground.height(0.0, -8.7);
        for (i, x) in [(0, 1.5), (1, -1.5)] { let a = &mut t.scene.actors[i]; a.at = v3(x, y, -8.7); a.facing = Facing::Up; }
    }
    arrive(0.0, -8.9, Facing::Up);
    let k = Rc::new(Cell::new(0.0f32));
    let seen = k.clone();
    aim_camera(Some(Box::new(move |_, _| { let k = seen.get(); (v3(0.0, 3.4, -0.5).lerp(v3(0.0, 5.4, 9.0), k), v3(0.0, 4.4 + k * 0.6, -13.0)) })));
    g.sound.play(None); // only the harbour, until it lights
    uncover(0.9).await;
    run::wait(0.7).await;
    g.sound.play(Some(Song::Lamp));
    spawn(tween(5.0, move |t| k.set(smooth(t))));
    tween(2.6, |t| { g.town.borrow_mut().set_lit(t * t); if !g.ui.still.get() { g.flash.set((t * std::f32::consts::PI).sin() * 0.12); } }).await;
    g.flash.set(0.0);
    run::wait(2.2).await;
    talk(Who::Pip, "Pip", "WE DID IT. I did most of it. But WE did it.", &[]).await;
    grant("There. That's the view I wanted you to have. Everything down there is real, and you're welcome to poke at all of it.", &[]).await;
    let pick = grant("Thanks for the help. Where to?", &["See the projects", "Get in touch", "Walk around town"]).await;
    if pick < 2 { g.ui.menu(["roster", "contact"][pick], "").await; }
    cover(0.5).await;
    g.shot.take();
    for i in 0..2 { let (_, x, z, f) = PEOPLE[i]; person(i, |a| { a.at = v3(x, 0.0, z); a.facing = f; }); }
    g.town.borrow_mut().scene.monsters[0].shown = true; // it always comes back
    arrive(0.0, 3.4, Facing::Down);
    uncover(0.6).await;
    g.ending.set(false);
}

// ---------------------------------------------------------------- walking up to things
pub(crate) fn spots() -> Vec<Rc<Spot>> {
    let all = match here() { Some(k) => k.spots.borrow().clone(), None => g().spots.clone() };
    all.into_iter().filter(|s| !s.hidden.as_ref().is_some_and(|h| h())).collect()
}
pub(crate) fn solids() -> Vec<Solid> {
    let mut all: Vec<Solid> = scene(|s| s.actors.iter().filter(|a| a.shown && !a.going).map(|a| Solid { x: a.at.x, z: a.at.z, r: 0.35 * a.scale }).collect());
    if here().is_none() && g().town.borrow().scene.monsters[0].shown { all.push(Solid { x: 0.0, z: -10.0, r: 1.5 }); }
    all
}
pub fn interact(s: Option<Rc<Spot>>) {
    let g = g();
    let Some(s) = s.or_else(|| g.near.borrow().clone()) else { return };
    if g.mode.get() != Mode::Walk || g.ui.menu_open() { return; }
    busy(async move {
        let (x, z) = s.at();
        let h = hero(|h| { h.look(x - h.at.x, z - h.at.z); h.at });
        let was = s.who.map(|i| scene(|sc| { let a = &mut sc.actors[i]; let f = a.facing; a.look(h.x - x, h.z - z); f }));
        if s.id == "exit" { return leave().await; }
        let town = here().is_none();
        (s.run)().await;
        if town && let (Some(i), Some(f)) = (s.who, was) { person(i, |a| a.facing = f); }
    });
}
/// Hold the visitor still while something happens, then hand control back.
fn busy(scene: impl Future<Output = ()> + 'static) {
    let g = g();
    g.mode.set(Mode::Busy);
    g.heading.take();
    g.ui.walking(false);
    moves::halt(0.0);
    spawn(async move {
        scene.await;
        match g.trip.take() { Some(to) => visit(to).await, None => resume() }
    });
}
/// Play a scene as soon as the visitor is free.
pub fn act(scene: impl Future<Output = ()> + 'static) {
    run::spawn_here(async move {
        let g = g();
        run::until(|| g.mode.get() == Mode::Walk && !g.ui.menu_open()).await;
        busy(scene);
    });
}
fn resume() {
    let g = g();
    g.mode.set(Mode::Walk);
    set_goal();
    g.ui.walking(true);
    focus(&g.ui.root);
}

// ---------------------------------------------------------------- input
pub(crate) fn way(code: &str) -> Option<(f32, f32)> {
    Some(match code { "ArrowUp" | "KeyW" => (0.0, -1.0), "ArrowDown" | "KeyS" => (0.0, 1.0), "ArrowLeft" | "KeyA" => (-1.0, 0.0), "ArrowRight" | "KeyD" => (1.0, 0.0), _ => return None })
}
fn end_drag() { let g = g(); g.drag.set(None); g.stick.set_hidden(true); }
fn key_down(g: &'static Game, e: KeyboardEvent) {
    if !g.live.get() { return; }
    g.sound.unlock(); // browsers keep a page silent until its first key or tap
    if e.ctrl_key() || e.meta_key() || e.alt_key() || g.ui.arrows(&e) { return; }
    if g.ui.menu_open() { return g.ui.menu_keys(&e); }
    let (code, key, walk) = (e.code(), e.key(), g.mode.get() == Mode::Walk);
    if walk && way(&code).is_some() {
        let mut k = g.keys.borrow_mut();
        if !k.contains(&code) { k.push(code); }
        g.heading.take();
        return e.prevent_default();
    }
    if key == "Escape" && let Some(h) = g.fight.borrow().as_ref().map(|f| f.hud.clone()) { return h.back(); }
    let on_button = document().active_element().filter(|a| a.tag_name() == "BUTTON");
    if key == " " && walk && on_button.is_none() { e.prevent_default(); if !e.repeat() { moves::press(); } return; }
    if (key == "Enter" || key == " " || code == "KeyE") && !e.repeat() {
        let choice = focused("vq-choice");
        if g.ui.talking() && choice.is_none() { e.prevent_default(); g.ui.advance(); }
        else if code == "KeyE" && let Some(c) = choice { c.click(); }
        else if walk && on_button.is_none() { e.prevent_default(); interact(None); }
    }
    if walk && (key == "Escape" || code == "KeyM") { e.prevent_default(); g.ui.open_menu("roster", ""); }
}
fn pointer_up(g: &'static Game, e: PointerEvent) {
    if g.live.get() { g.sound.unlock(); } // iPhones count the lift of the finger, not the touch
    let Some(d) = g.drag.get().filter(|d| d.id == e.pointer_id()) else { return };
    end_drag();
    if d.way.is_some() || now() - d.at > 0.5 || g.mode.get() != Mode::Walk { return; }
    let r = g.ui.stage.get_bounding_client_rect();
    let p = ((e.client_x() as f32 - r.left() as f32) / r.width() as f32 * 2.0 - 1.0, 1.0 - (e.client_y() as f32 - r.top() as f32) / r.height() as f32 * 2.0);
    // Did they tap a person? People are cards, so test in screen space.
    let (aspect, fov) = lens();
    let (mut best, mut close) = (None, 0.13);
    for s in spots() {
        let (x, z) = s.at();
        let (vx, vy) = project_point(v3(x, ground(|g| g.height(x, z)) + 1.0, z));
        let d = ((vx - p.0) * aspect * 0.5).hypot((vy - p.1) * 0.5);
        if d < if s.id == "creep" { 0.2 } else { close } { best = Some(s); close = d; }
    }
    if let Some(s) = best {
        // a television can be watched from anywhere
        if s.id == "tv" || g.near.borrow().as_ref().is_some_and(|n| Rc::ptr_eq(n, &s)) { return interact(Some(s)); }
        let to = beside(&s);
        return head_for(to, Some(s));
    }
    // Where does that line of sight meet the floor?
    let (eye, at) = g.view.get();
    let (right, up, back) = axes(eye, at);
    let tan = (fov.to_radians() / 2.0).tan();
    let dir = right * (p.0 * tan * aspect) + up * (p.1 * tan) - back;
    let t = (hero(|h| h.at.y) - eye.y) / dir.y;
    if t > 0.0 && t.is_finite() { let to = eye + dir * t; head_for((to.x, to.z), None); }
}
fn listen(g: &'static Game, first: bool) {
    let st = &g.ui.stage;
    on(st, "pointerdown", |e: PointerEvent| {
        let g = crate::game::g();
        if g.live.get() { g.sound.unlock(); }
        if g.ui.talking() { return g.ui.advance(); }
        if g.mode.get() != Mode::Walk || g.drag.get().is_some() { return; }
        let _ = g.ui.stage.set_pointer_capture(e.pointer_id());
        g.drag.set(Some(Drag { id: e.pointer_id(), x: e.client_x() as f32, y: e.client_y() as f32, way: None, at: now() }));
    });
    on(st, "pointermove", |e: PointerEvent| {
        let g = crate::game::g();
        let Some(d) = g.drag.get().filter(|d| d.id == e.pointer_id()) else { return };
        let (dx, dy) = (e.client_x() as f32 - d.x, e.client_y() as f32 - d.y);
        let len = dx.hypot(dy);
        if d.way.is_none() && len < 12.0 { return; }
        let k = (46.0 / len.max(1.0)).min(1.0);
        g.drag.set(Some(Drag { way: Some((dx * k / 46.0, dy * k / 46.0)), ..d }));
        g.heading.take();
        let r = g.ui.layer.get_bounding_client_rect();
        g.stick.set_hidden(false);
        let _ = g.stick.set_attribute("style", &format!("left:{}px;top:{}px", d.x - r.left() as f32, d.y - r.top() as f32));
        if let Some(i) = find(&g.stick, "i") { let _ = i.set_attribute("style", &format!("transform:translate({}px,{}px)", dx * k, dy * k)); }
    });
    on(st, "pointerup", |e: PointerEvent| pointer_up(crate::game::g(), e));
    on(st, "pointercancel", |_: PointerEvent| end_drag());
    if !first { return; } // the window keeps its listeners when the game is opened again
    let w = window();
    on(&w, "keydown", |e: KeyboardEvent| if let Some(g) = running() { key_down(g, e) });
    on(&w, "keyup", |e: KeyboardEvent| if let Some(g) = running() { g.keys.borrow_mut().retain(|k| *k != e.code()); if e.key() == " " { moves::release(); } });
    on(&document(), "visibilitychange", |_: web_sys::Event| if let Some(g) = running() { g.sound.away(document().hidden()); });
    on(&w, "blur", |_: web_sys::Event| if let Some(g) = running() { g.keys.take(); end_drag(); moves::release(); });
}

pub(crate) fn head_for(to: (f32, f32), spot: Option<Rc<Spot>>) {
    let h = hero(|h| h.at);
    let crowd = solids();
    let down = moves::way_down(h, to);
    let from = down.unwrap_or((h.x, h.z));
    let path = down.into_iter().chain(ground(|g| g.route(from.0, from.1, to.0, to.1, &crowd))).collect();
    *g().heading.borrow_mut() = Some(Heading { path, spot, stuck: 0.0 });
}
/// Where to stand to talk to someone: next to them if there's room, so nobody hides behind your back.
fn beside(s: &Spot) -> (f32, f32) {
    let (x, z) = s.at();
    if s.who.is_none() { return (x, z + if here().is_some() { 0.0 } else { 0.9 }); }
    let side = if hero(|h| h.at.x) < x { -1.15 } else { 1.15 };
    let crowd = solids();
    [(side, 0.3), (-side, 0.3), (0.0, 0.9)].map(|(dx, dz)| (x + dx, z + dz)).into_iter().find(|p| ground(|g| g.can_stand(p.0, p.1, &crowd))).unwrap_or((x, z + 0.9))
}

fn find_near() {
    let g = g();
    let h = hero(|h| h.at);
    let near = spots().into_iter().map(|s| { let (x, z) = s.at(); ((x - h.x).hypot(z - h.z), s) }).filter(|(d, s)| *d < s.reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1);
    g.ui.prompt(near.as_deref().filter(|_| !g.ui.menu_open()));
    *g.near.borrow_mut() = near;
}

// ---------------------------------------------------------------- frame
/// Shape of the screen, and how wide the lens is.
pub fn lens() -> (f32, f32) { let s = g().stage.borrow(); (s.aspect(), s.fov()) }
/// Where a point lands on the screen, from -1 to 1 each way.
pub fn project_point(p: V3) -> (f32, f32) {
    let (eye, at) = g().view.get();
    let (aspect, fov) = lens();
    let (r, u, b) = axes(eye, at);
    let (d, tan) = (p - eye, (fov.to_radians() / 2.0).tan());
    let deep = -d.dot(b);
    if deep < 0.1 { return (9.0, 9.0); }
    (d.dot(r) / deep / tan / aspect, d.dot(u) / deep / tan)
}
fn follow(dt: f32, aspect: f32) -> (V3, V3) {
    let g = g();
    // on tall screens, lift the scene clear of the replies
    let sink = lerp(g.sink.get(), if aspect < 0.8 && g.ui.talking() { 2.0 } else { 0.0 }, (dt * 5.0).min(1.0));
    g.sink.set(sink);
    let to = moves::follow(dt, aspect < 0.8, sink);
    let Some((eye, at, t)) = g.glide.get() else { return to };
    let t = t + dt / 0.7;
    g.glide.set((t < 1.0).then_some((eye, at, t)));
    (eye.lerp(to.0, smooth(t)), at.lerp(to.1, smooth(t)))
}
pub fn frame(raw: f32) {
    let g = g();
    let dt = raw.min(0.05);
    g.sound.pump();
    g.ui.animate();
    if g.ui.menu_open() {
        // Nothing moves behind the menu, so there is little to redraw: a phone can cool down while you read.
        run::step(0.0);
        if now() - g.rested.get() < 0.25 { return; }
        g.rested.set(now());
    } else { run::step(dt); }
    if g.closed.get() { return; }
    // Nobody can see the town while they read further down the front page: one picture is enough.
    if g.ui.unseen() { if g.rested.get() > 0.0 { return; } g.rested.set(now()); }
    let walking = g.mode.get() == Mode::Walk && !g.ui.menu_open();
    if let Some(b) = g.leap.as_ref().filter(|b| b.hidden() == walking) { b.set_hidden(!walking); }
    let (aspect, fov) = lens();
    let finish = Finish { lens: 1.0, wipe: g.wipe.get(), flash: g.flash.get() };
    if let Some(f) = &mut *g.fight.borrow_mut() {
        let (eye, target) = f.update(dt, aspect);
        g.view.set((eye, target));
        g.flash.set(g.flash.get() * (-dt * 7.0).exp());
        return g.stage.borrow_mut().draw(&mut f.scene, &Camera { eye, target, fov }, Finish { lens: 0.45, ..finish }, |_, _, _| ());
    }
    if let Some(k) = here() { k.update(if g.ui.menu_open() { 0.0 } else { dt }, walking); } else { g.town.borrow_mut().update(dt); }
    let shot = g.shot.borrow().as_ref().map(|s| s(aspect, fov));
    if shot.is_none() && g.mode.get() == Mode::Walk { moves::walk_hero(dt); } else { moves::halt(dt); }
    let staged = shot.is_some();
    let (eye, target) = shot.unwrap_or_else(|| follow(dt, aspect));
    g.view.set((eye, target));
    if g.mode.get() == Mode::Walk { find_near(); }
    if here().is_none() {
        let near = g.near.borrow().as_ref().map(|s| s.at());
        crate::signs::part(&mut g.town.borrow_mut().scene, walking, near, dt);
    }
    let (cam, finish) = (Camera { eye, target, fov }, Finish { lens: if staged { 0.6 } else { 1.0 }, ..finish });
    let guest = Some(g.hero.borrow().clone());
    let mut stage = g.stage.borrow_mut();
    if let Some(k) = here() {
        let mut s = k.scene.borrow_mut();
        s.guest = guest;
        return stage.draw(&mut s, &cam, finish, |_, _, _| ());
    }
    let s = &mut g.town.borrow_mut().scene;
    s.guest = guest;
    s.mood.focus = v3(g.lead.get().x, 0.0, g.lead.get().z - 2.0);
    let (t, lit) = (s.time, s.mood.lit);
    stage.draw(s, &cam, finish, |m, r, u| Town::air(m, r, u, t, lit));
}
/// The graphics card went away mid-scene: start again from the square, keeping what's been done.
pub fn regroup() {
    let g = g();
    run::end_all();
    if let Some(t) = find(&g.ui.layer, ".vq-talk") { t.remove(); }
    g.fight.take();
    clear_place();
    g.wipe.set(0.0);
    g.flash.set(0.0);
    g.ending.set(false);
    {
        let mut t = g.town.borrow_mut();
        t.scene.stale = true;
        t.scene.monsters[0].shown = true;
        t.set_lit(g.won.get() as u8 as f32);
        for i in 0..2 { let (_, x, z, f) = PEOPLE[i]; let a = &mut t.scene.actors[i]; a.at = v3(x, 0.0, z); a.facing = f; }
    }
    play_home();
    if g.live.get() { resume(); } else { spawn(async { let g = crate::game::g(); g.ui.open().await; g.live.set(true); resume(); }); }
}
