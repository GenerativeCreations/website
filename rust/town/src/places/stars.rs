//! Two games set among the stars.
use super::Place;
use super::play::{frame, part, say, script, tell, tween, unless, wait, who, wrap};
use crate::cast::{Facing, Pose, Who};
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::sound::Sfx;
use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;

// ---------------------------------------------------------------- Fateblade: three lights that never went home
pub const FATEBLADE: Place = Place { slug: "fateblade", sub: "Three lights that never went home", feel: Feel { sky: 0x4a5488, ground: 0x2a2038, ambient: 1.05, key: 0xa8b8ff, power: 0.8, fog: 0x2c2a4c }, build: fateblade };
const SABLE: Voice = Voice(Some(Who::Sable), "Sable", 560.0);
/// What each light says, what you can answer, and which answer lets it rest.
const LOST: [(&str, [&str; 2], usize, &str); 3] = [
    ("Is the boat in? I said I'd wait for the boat.", ["The boat came home", "There's no boat"], 0, "Oh. Good. Then I can stop counting waves."),
    ("I had a name. It was on the tip of everyone's tongue.", ["Draw the sword", "Ask what they loved"], 1, "...Bread. Early mornings. Somebody singing badly. Yes. That was me."),
    ("I was guarding the door. Nobody told me to stop.", ["You can stand down", "Hold the line"], 0, "Relieved of duty. I've waited such a long time to hear that."),
];
const SEAT: [(f32, f32); 3] = [(-4.6, -1.6), (4.4, -2.2), (0.0, 1.5)];
struct Vigil { sable: usize, lights: [usize; 3], glows: [usize; 3], blade: usize, calm: [Cell<bool>; 3] }
impl Vigil { fn left(&self) -> usize { self.calm.iter().filter(|c| !c.get()).count() } }
fn fateblade(k: &mut Kit) {
    k.platform(ASHLAR, 7.2, -4.2, 3.6);
    let (steel, stone) = (paint(0xd8dce8), paint(0x5a5670));
    // the sword, in the stone it was left in
    k.cyl(stone, 0.0, 0.0, -2.8, 1.3, 0.9, 0.7, 7);
    k.cube(steel, 0.0, 0.7, -2.8, 0.2, 1.7, 0.07);
    k.cube(COPPER, 0.0, 2.3, -2.8, 0.9, 0.12, 0.16);
    k.cube(ROOF_RED, 0.0, 2.42, -2.8, 0.14, 0.5, 0.14);
    k.round(0.0, -2.8, 1.25);
    let blade = k.glow(0.0, 1.7, -2.6, 0xff8a9a, 4.0, 0.12);
    // old arches, and stones for people nobody remembers
    for x in [-6.2, -3.6, 3.6, 6.2] { k.cube(stone, x, 0.0, -3.8, 0.5, 3.4, 0.5); k.round(x, -3.8, 0.4); }
    for x in [-4.9, 4.9] { k.cube(stone, x, 3.4, -3.8, 3.3, 0.4, 0.6); }
    for (i, (x, z)) in [(-6.3, 0.4), (-5.9, 2.3), (6.3, 0.6), (5.8, 2.4)].into_iter().enumerate() { k.boxy(stone, x, 0.0, z, 0.7, 0.9 + (i % 2) as f32 * 0.25, 0.22, i as f32 * 0.3 - 0.4); k.round(x, z, 0.4); }
    let lights = std::array::from_fn(|i| k.prop(SEAT[i].0, 2.1, SEAT[i].1, |m| m.ball(glow_paint(0x9fe8ff, 1.6), 0.2, 8, 6, TAU / 2.0)));
    let glows = std::array::from_fn(|i| k.glow(SEAT[i].0, 2.1, SEAT[i].1, 0x9fe8ff, 2.6, 0.5));
    k.lamp(-4.0, 2.4, -0.6, 0x8ab8ff, 12.0, 9.0);
    k.lamp(4.0, 2.4, -1.0, 0xff9ab0, 9.0, 9.0);
    let sable = k.person(Who::Sable, -2.3, 2.3, Facing::Right);
    let s = Rc::new(Vigil { sable, lights, glows, blade, calm: [const { Cell::new(false) }; 3] });
    let (seen, mut c) = (s.clone(), 0.0f32);
    k.tick(move |dt| {
        c += dt;
        for i in 0..3 { if !seen.calm[i].get() {
            // restless ones circle; they can't help it
            let a = c * 1.1 + i as f32 * 2.1;
            let at = v3(SEAT[i].0 + a.cos() * 0.5, 2.15 + (a * 1.7).sin() * 0.2, SEAT[i].1 + a.sin() * 0.35);
            part(seen.lights[i], &mut |p| p.at.at = at);
            self::k().scene.borrow_mut().glows[seen.glows[i]].at = at;
        } }
    });
    for (i, id) in ["light0", "light1", "light2"].into_iter().enumerate() {
        k.spot(id, SEAT[i].0, SEAT[i].1, 1.5, "Listen to the light", unless!(s, i = i, s.calm[i].get()), script!(s, i = i, { settle(&s, i).await }));
    }
    k.aim("Restless lights: 3");
    k.meet(sable, "Talk to Sable", 1.7, None, script!(s, {
        if s.left() == 0 { return rest().await; }
        tell(&SABLE, &[
            "Keep your voice down. Three of them tonight. They aren't monsters. They're people who missed the last boat.",
            "Go and listen. Most of them only want one thing said to them. The sword is for when words run out. They haven't yet.",
        ]).await;
    }));
}
async fn settle(s: &Rc<Vigil>, i: usize) {
    let (line, answers, right, rested) = LOST[i];
    let light = Voice(None, "A restless light", 1240.0 - i as f32 * 120.0);
    let (x, z) = SEAT[i];
    frame(Look { at: v3(x, 1.7, z), dist: 6.0, up: 1.2, secs: 0.7, wide: 0.0 }).await;
    if say(&light, line, &answers).await != right {
        sfx(Sfx::Back);
        for _ in 0..3 { shine(s.glows[i], 1.1); wait(0.08).await; shine(s.glows[i], 0.3); wait(0.08).await; }
        tell(&SABLE, &["Gently. It's more frightened than you are. Try the other thing."]).await;
        say(&light, line, &[answers[right]]).await;
    }
    say(&light, rested, &[]).await;
    s.calm[i].set(true);
    sfx(Sfx::Heal);
    cheer(x, 2.2, z, &[0x9fe8ff, 0xffffff], 24);
    let from = crate::kit::part(s.lights[i], |p| p.at.at);
    tween(1.6, &mut |t| {
        let at = from + v3(0.0, t * t * 7.0, 0.0);
        part(s.lights[i], &mut |p| p.at.at = at);
        let k = k();
        let g = &mut k.scene.borrow_mut().glows[s.glows[i]];
        (g.at, g.strength) = (at, 0.5 * (1.0 - t));
    }).await;
    part(s.lights[i], &mut |p| p.shown = false);
    unframe();
    shine(s.blade, 0.12 + (3 - s.left()) as f32 * 0.2);
    chime((3 - s.left()) * 2);
    aim(if s.left() > 0 { format!("Restless lights: {}", s.left()) } else { String::new() });
    if s.left() == 0 { who(s.sable, &mut |a| a.pose = Pose::Cheer); wait(0.8).await; who(s.sable, &mut |a| a.pose = Pose::Stand); rest().await; }
}
async fn rest() { wrap(&SABLE, "Listen. Nothing. That's the sound of a job done well. That's Fateblade: an anime action RPG about the living, the dead, and the sword in between. It's in development, and there's a trailer to watch.").await; }

// ---------------------------------------------------------------- Starforge: three good blows on a young star
pub const STARFORGE: Place = Place { slug: "starforge", sub: "First lesson: making a star", feel: Feel { sky: 0x5a6cc0, ground: 0x2c2850, ambient: 1.15, key: 0xffdca0, power: 1.0, fog: 0x2e3470 }, build: starforge };
const COMET: Voice = Voice(Some(Who::Comet), "Comet", 1040.0);
/// How long the star takes to breathe in and out, and how bright it must be for a blow to count.
const BREATH: f32 = 2.2;
const READY: f32 = 0.62;
fn heat(t: f32) -> f32 { 0.5 - (t / BREATH * TAU).cos() * 0.5 }
struct Forge { star: usize, glow: usize, hammer: usize, clock: Cell<f32>, hits: Cell<usize>, tries: Cell<usize>, steel: Cell<Option<bool>> }
fn starforge(k: &mut Kit) {
    k.platform(PALE, 7.2, -4.2, 3.6);
    let (iron, blue, gold) = (paint(0x2c3044), paint(0x3a4fa8), paint(0xe0b04a));
    // the anvil
    k.cube(iron, 0.0, 0.0, -1.4, 1.2, 0.35, 0.8);
    k.cube(iron, 0.0, 0.35, -1.4, 0.7, 0.4, 0.5);
    k.cube(iron, 0.0, 0.75, -1.4, 1.7, 0.3, 0.7);
    k.round(0.0, -1.4, 0.95);
    // the two schools, one banner each
    for (x, cloth) in [(-4.6, blue), (4.6, gold)] {
        for d in [-1.1, 1.1] { k.cyl(PALE, x + d, 0.0, -3.5, 0.3, 0.24, 3.6, 10); k.round(x + d, -3.5, 0.35); }
        k.cube(PALE, x, 3.6, -3.5, 3.0, 0.35, 0.8);
        k.cube(cloth, x, 1.1, -3.45, 1.3, 2.3, 0.06);
    }
    k.label("Spellcraft", -4.6, 3.95, -3.05, 24.0);
    k.label("Steel", 4.6, 3.95, -3.05, 24.0);
    // small worlds going round overhead
    for i in 0..4 {
        let p = k.prop(0.0, 5.0, -5.0, |m| m.ball([paint(0xd98a6a), paint(0x8ac0e0), paint(0xc8b0f0), paint(0x9ad0a0)][i], 0.28 + i as f32 * 0.1, 10, 7, TAU / 2.0));
        let mut c = i as f32 * 1.7;
        k.tick(move |dt| { c += dt * (0.5 - i as f32 * 0.08); let r = 2.2 + i as f32 * 1.1; part(p, &mut |p| p.at.at = v3(c.cos() * r, 5.2 + c.sin() * 0.5, -5.0 + c.sin() * r * 0.4)); });
    }
    let star = k.prop(0.0, 2.1, -1.4, |m| m.ball(glow_paint(0xffd070, 2.0), 0.3, 10, 7, TAU / 2.0));
    let glow = k.glow(0.0, 2.1, -1.3, 0xffc860, 3.6, 0.3);
    let hammer = k.prop(1.4, 1.5, -1.4, |m| { m.cube(DARKWOOD, 0.0, 0.0, 0.0, 0.1, 0.9, 0.1); m.cube(COPPER, 0.0, 0.8, 0.0, 0.5, 0.34, 0.34); });
    k.sc().parts[hammer].shown = false;
    k.lamp(0.0, 2.2, -0.4, 0xffc070, 14.0, 9.0);
    k.lamp(-4.6, 2.6, -2.0, 0x8ab0ff, 9.0, 8.0);
    let comet = k.person(Who::Comet, -2.4, 0.9, Facing::Right);
    let s = Rc::new(Forge { star, glow, hammer, clock: Cell::new(0.0), hits: Cell::new(0), tries: Cell::new(0), steel: Cell::new(None) });
    let seen = s.clone();
    k.tick(move |dt| {
        seen.clock.set(seen.clock.get() + dt);
        let h = heat(seen.clock.get());
        let size = 0.7 + h * 0.5 + seen.hits.get() as f32 * 0.22;
        part(seen.star, &mut |p| p.at = Pose3::at(0.0, 2.1, -1.4).then(Pose3::scale(size, size, size)));
        shine(seen.glow, 0.12 + h * 0.75);
    });
    k.spot("anvil", 0.0, -0.3, 1.5, "Strike when it's brightest", unless!(s, s.hits.get() >= 3), script!(s, { strike(&s).await }));
    k.aim("Talk to Comet, or go straight to the anvil");
    k.meet(comet, "Talk to Comet", 1.7, None, script!(s, {
        if s.hits.get() >= 3 { return graduate().await; }
        tell(&COMET, &[
            "You're the new one! Lesson one is making a star. It's graded. I've made four craters.",
            "It breathes, see? Dim, bright, dim. Hit it when it's BRIGHT. Three good ones and it holds.",
        ]).await;
    }));
}
async fn strike(s: &Rc<Forge>) {
    let good = heat(s.clock.get()) > READY;
    if s.steel.get().is_none() {
        let steel = say(&COMET, "Wait, wait! Which school are you? Same physics either way. We just argue about it at lunch.", &["Spellcraft", "Steel"]).await == 1;
        s.steel.set(Some(steel));
        say(&COMET, if steel { "Steel! Hammer's yours. Now go when it's bright." } else { "Spellcraft! Use your hands, mind your sleeves. Now go when it's bright." }, &[]).await;
        return aim("Good blows: 0 of 3");
    }
    let steel = s.steel.get() == Some(true);
    who(HERO, &mut |h| { h.look(0.0, -1.0); h.pose = if steel { Pose::Strike } else { Pose::Cast }; });
    if steel { tween(0.16, &mut |t| part(s.hammer, &mut |p| { p.shown = true; p.at = Pose3::at(0.9, 1.9, -1.4).then(Pose3::rot_z(-0.5 + t * 1.9)); })).await; } else { wait(0.12).await; }
    s.tries.set(s.tries.get() + 1);
    if good {
        s.hits.set(s.hits.get() + 1);
        sfx(Sfx::Crit);
        chime(s.hits.get() * 2);
        cheer(0.0, 2.2, -1.2, if steel { &[0xffcb6b, 0xffffff] } else { &[0x8ab0ff, 0xffffff] }, 26);
    } else {
        sfx(Sfx::Hit);
        cheer(0.0, 2.1, -1.2, &[0x6a6478], 8);
    }
    wait(0.25).await;
    part(s.hammer, &mut |p| p.shown = false);
    who(HERO, &mut |h| h.pose = Pose::Stand);
    if !good && s.tries.get() == 1 { tell(&COMET, &["Too dim! It just rolled over. Watch it breathe, then go."]).await; }
    aim(if s.hits.get() < 3 { format!("Good blows: {} of 3", s.hits.get()) } else { String::new() });
    if s.hits.get() == 3 {
        sfx(Sfx::Heal);
        for i in 0..4 { chime(i + 3); cheer(0.0, 2.0, -1.2, &GOLD, 18); wait(0.16).await; }
        tell(&COMET, &["It's HOLDING. You made a star! On your first day! I'm telling everyone I taught you."]).await;
        graduate().await;
    }
}
async fn graduate() { wrap(&COMET, "That's Starforge: two schools, one physics, and a whole universe to be late for class in. There's a trial you can play in private so far, and an academy still to build.").await; }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_star_can_be_struck_well_about_half_the_time() {
        let good = (0..1000).filter(|i| heat(*i as f32 * 0.0137) > READY).count();
        assert!((300..600).contains(&good), "{good} of 1000");
    }
    #[test]
    fn every_light_has_an_answer_that_lets_it_rest() { for (_, answers, right, _) in LOST { assert!(right < answers.len()); } }
}
