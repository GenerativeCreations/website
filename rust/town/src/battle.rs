//! Battle rules only: no drawing, no page, no timers. The view asks what happened and shows it.
use crate::pixels::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id { Wayfarer, Grant, Pip, Creep, Bug1, Bug2 }
impl Id {
    pub const ALL: [Id; 6] = [Id::Wayfarer, Id::Grant, Id::Pip, Id::Creep, Id::Bug1, Id::Bug2];
    pub fn party(self) -> bool { (self as usize) < 3 }
}
#[derive(Clone, Debug)]
pub struct Unit {
    pub id: Id, pub name: &'static str,
    pub hp: i32, pub max_hp: i32, pub mp: i32, pub max_mp: i32,
    power: f32, speed: f32,
    /// 0 to 1; acts at 1.
    pub gauge: f32,
    pub guard: bool, pub haste: u32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aim { Foe, Ally, Everyone }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move { SayNo, Kindle, Dispatch, Flow, Volley, TableRead }
pub struct Skill { pub id: Move, pub who: Id, pub name: &'static str, pub cost: i32, pub aim: Aim, pub note: &'static str }
pub const SKILLS: [Skill; 6] = [
    Skill { id: Move::SayNo, who: Id::Wayfarer, name: "Say No", cost: 4, aim: Aim::Everyone, note: "Strips every feature Scope Creep has piled on." },
    Skill { id: Move::Kindle, who: Id::Wayfarer, name: "Kindle", cost: 6, aim: Aim::Foe, note: "Lamp-fire. Big damage to one enemy." },
    Skill { id: Move::Dispatch, who: Id::Grant, name: "Dispatch Agents", cost: 8, aim: Aim::Everyone, note: "A swarm of helpers hits every enemy." },
    Skill { id: Move::Flow, who: Id::Grant, name: "Flow State", cost: 6, aim: Aim::Everyone, note: "The whole party acts faster for a while." },
    Skill { id: Move::Volley, who: Id::Pip, name: "Acorn Volley", cost: 5, aim: Aim::Everyone, note: "Four acorns, thrown with feeling." },
    Skill { id: Move::TableRead, who: Id::Pip, name: "Table Read", cost: 5, aim: Aim::Everyone, note: "A rousing performance. Heals everyone." },
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item { Coffee, Duck }
pub const ITEMS: [(Item, &str, Aim, &str); 2] = [
    (Item::Coffee, "Coffee", Aim::Ally, "Restores 90 HP. Also wakes the fallen."),
    (Item::Duck, "Rubber Duck", Aim::Foe, "Explain the problem to it. Squashes any bug."),
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command { Attack(Id), Skill(Move, Id), Item(Item, Id), Guard }
#[derive(Clone, Copy, Debug)]
pub struct Hit { pub target: Id, pub amount: i32, pub heal: bool, pub crit: bool, pub down: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style { Strike, Skill(Move), Coffee, Duck, Guard, Grow, Slam, ReplyAll, Spawn }
pub struct Report { pub actor: Id, pub title: &'static str, pub style: Style, pub hits: Vec<Hit>, pub note: String }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End { Won, Lost, Ran }

pub const MAX_SCOPE: u32 = 5;
/// What there is to boast about afterwards.
#[derive(Default)]
pub struct Tally { pub turns: u32, pub cut: u32, pub best: i32 }
pub struct Battle { pub units: Vec<Unit>, pub scope: u32, pub items: [i32; 2], pub tally: Tally, spawned: bool, turns: u32, dice: Rng }

impl Battle {
    pub fn new(seed: u32) -> Self {
        let u = |id, name, hp, mp, power, speed, gauge| Unit { id, name, hp, max_hp: hp, mp, max_mp: mp, power, speed, gauge, guard: false, haste: 0 };
        Self {
            units: vec![
                u(Id::Wayfarer, "Wayfarer", 210, 34, 46.0, 0.34, 0.75), u(Id::Grant, "Grant", 235, 40, 42.0, 0.29, 0.45),
                u(Id::Pip, "Pip", 170, 32, 36.0, 0.41, 0.6), u(Id::Creep, "Scope Creep", 980, 99, 46.0, 0.45, 0.0),
            ],
            scope: 0, items: [3, 2], tally: Tally::default(), spawned: false, turns: 0, dice: Rng(seed),
        }
    }
    fn at(&self, id: Id) -> usize { self.units.iter().position(|u| u.id == id).unwrap_or(3) }
    pub fn get(&self, id: Id) -> &Unit { &self.units[self.at(id)] }
    fn unit(&mut self, id: Id) -> &mut Unit { let i = self.at(id); &mut self.units[i] }
    pub fn alive(&self, party: bool) -> Vec<Id> { self.units.iter().filter(|u| u.id.party() == party && u.hp > 0).map(|u| u.id).collect() }
    pub fn result(&self) -> Option<End> {
        if self.get(Id::Creep).hp <= 0 { Some(End::Won) } else if self.alive(true).is_empty() { Some(End::Lost) } else { None }
    }
    /// Fill gauges until someone is ready.
    pub fn tick(&mut self, dt: f32) -> Option<Id> {
        if self.result().is_some() { return None; }
        let up = |u: &&mut Unit| u.hp > 0;
        for u in self.units.iter_mut().filter(up) { u.gauge = (u.gauge + dt * u.speed * if u.haste > 0 { 1.6 } else { 1.0 }).min(1.0); }
        self.units.iter().filter(|u| u.hp > 0 && u.gauge >= 1.0).max_by(|a, b| a.speed.total_cmp(&b.speed)).map(|u| u.id)
    }
    fn strike(&mut self, from: Id, to: Id, mult: f32) -> Hit {
        let crit = from.party() && self.dice.next() < 0.12;
        let mut n = self.get(from).power * mult * (0.9 + self.dice.next() * 0.2) * if crit { 1.6 } else { 1.0 };
        let t = self.unit(to);
        if t.guard { n *= 0.45; }
        let n = n.round().max(1.0) as i32;
        t.hp = (t.hp - n).max(0);
        if t.hp == 0 { t.gauge = 0.0; t.haste = 0; }
        let down = t.hp == 0;
        if from.party() { self.tally.best = self.tally.best.max(n); }
        Hit { target: to, amount: n, heal: false, crit, down }
    }
    fn mend(&mut self, to: Id, n: i32) -> Hit {
        let t = self.unit(to);
        let n = n.min(t.max_hp - t.hp);
        t.hp += n;
        Hit { target: to, amount: n, heal: true, crit: false, down: false }
    }
    /// If the chosen target has fallen in the meantime, aim at whoever is left.
    fn foe(&self, id: Id) -> Id { if !id.party() && self.alive(false).contains(&id) { id } else { Id::Creep } }
    fn spend(&mut self, id: Id) { let u = self.unit(id); u.gauge = 0.0; u.guard = false; u.haste = u.haste.saturating_sub(1); }

    pub fn act(&mut self, id: Id, c: Command) -> Report {
        self.spend(id);
        self.tally.turns += 1;
        let done = |title, style, hits, note: &str| Report { actor: id, title, style, hits, note: note.into() };
        match c {
            Command::Guard => {
                let u = self.unit(id);
                u.guard = true;
                u.mp = (u.mp + 4).min(u.max_mp);
                let note = format!("{} braces and catches a breath.", u.name);
                done("Guard", Style::Guard, vec![], &note)
            }
            Command::Attack(t) => { let t = self.foe(t); done("Attack", Style::Strike, vec![self.strike(id, t, 1.0)], "") }
            Command::Item(Item::Coffee, t) => {
                self.items[0] -= 1;
                let note = format!("{} feels almost human again.", self.get(t).name);
                done("Coffee", Style::Coffee, vec![self.mend(t, 90)], &note)
            }
            Command::Item(Item::Duck, t) => {
                self.items[1] -= 1;
                let t = self.foe(t);
                if t == Id::Creep { return done("Rubber Duck", Style::Duck, vec![self.strike(id, t, 1.5)], "The duck listens. Scope Creep hates being listened to."); }
                let u = self.unit(t);
                let n = std::mem::take(&mut u.hp);
                done("Rubber Duck", Style::Duck, vec![Hit { target: t, amount: n, heal: false, crit: false, down: true }], "Halfway through explaining it, the bug fixed itself.")
            }
            Command::Skill(m, t) => {
                let s = SKILLS.iter().find(|s| s.id == m).unwrap();
                let done = |hits, note: &str| done(s.name, Style::Skill(m), hits, note);
                self.unit(id).mp -= s.cost;
                match m {
                    Move::SayNo => {
                        let had = std::mem::take(&mut self.scope);
                        self.tally.cut += had;
                        let c = self.unit(Id::Creep);
                        c.gauge = (c.gauge - 0.5).max(0.0);
                        let hit = self.strike(id, Id::Creep, 0.6 + had as f32 * 0.45);
                        let note = if had > 0 { format!("\"No.\" {had} feature{} cut. Scope Creep shrinks.", if had > 1 { "s" } else { "" }) } else { "\"No.\" There was nothing to cut yet, but it felt good.".into() };
                        done(vec![hit], &note)
                    }
                    Move::Kindle => { let t = self.foe(t); done(vec![self.strike(id, t, 1.9)], "") }
                    Move::Dispatch => { let hits = self.alive(false).into_iter().map(|t| self.strike(id, t, 1.65)).collect(); done(hits, "") }
                    Move::Flow => {
                        for u in &mut self.units { if u.id.party() && u.hp > 0 { u.haste = 3; } }
                        done(vec![], "Everyone stops checking their messages. The party speeds up.")
                    }
                    Move::Volley => {
                        let mut hits = vec![];
                        for _ in 0..4 {
                            let live = self.alive(false);
                            if live.is_empty() { break; }
                            let t = live[(self.dice.next() * live.len() as f32) as usize % live.len()];
                            hits.push(self.strike(id, t, 0.62));
                        }
                        done(hits, "")
                    }
                    Move::TableRead => { let hits = self.alive(true).into_iter().map(|p| self.mend(p, 62)).collect(); done(hits, "Pip does all the voices.") }
                }
            }
        }
    }
    pub fn enemy_turn(&mut self, id: Id) -> Report {
        self.spend(id);
        let party = self.alive(true);
        let pick = party[(self.dice.next() * party.len() as f32) as usize % party.len()];
        let done = |title, style, hits, note: &str| Report { actor: id, title, style, hits, note: note.into() };
        if id != Id::Creep { return done("Nibble", Style::Strike, vec![self.strike(id, pick, 1.0)], ""); }
        self.turns += 1;
        let creep = self.get(Id::Creep);
        if !self.spawned && (creep.hp as f32) < creep.max_hp as f32 * 0.62 {
            self.spawned = true;
            for b in [Id::Bug1, Id::Bug2] {
                let gauge = self.dice.next() * 0.4;
                self.units.push(Unit { id: b, name: "Bug", hp: 95, max_hp: 95, mp: 0, max_mp: 0, power: 17.0, speed: 0.27, gauge, guard: false, haste: 0 });
            }
            return done("Works On My Machine", Style::Spawn, vec![], "Two bugs crawl out of the pile.");
        }
        if self.scope >= 4 {
            let mult = 0.55 + self.scope as f32 * 0.12;
            self.scope = 1;
            let hits = party.into_iter().map(|p| self.strike(id, p, mult)).collect();
            return done("Reply All", Style::ReplyAll, hits, "Everyone is on this thread now.");
        }
        if self.turns % 2 == 1 {
            self.scope = (self.scope + 2).min(MAX_SCOPE);
            let note = if self.scope == MAX_SCOPE { "It has a kitchen sink now. Someone should Say No, soon." } else if self.scope == 4 { "Scope Creep is enormous. Someone should Say No, soon." } else { "Scope Creep adds two features nobody asked for." };
            return done("Just One More Thing", Style::Grow, vec![self.mend(id, 14)], note);
        }
        let mult = 1.0 + self.scope as f32 * 0.14;
        done("Feature Slam", Style::Slam, vec![self.strike(id, pick, mult)], "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mash(_: &Battle, _: Id) -> Command { Command::Attack(Id::Creep) }
    fn sensible(b: &Battle, id: Id) -> Command {
        let hurt = b.alive(true).iter().any(|p| { let u = b.get(*p); (u.hp as f32) < u.max_hp as f32 * 0.45 });
        let mp = b.get(id).mp;
        match id {
            Id::Wayfarer if b.scope >= 3 && mp >= 4 => Command::Skill(Move::SayNo, Id::Creep),
            Id::Wayfarer if mp >= 6 => Command::Skill(Move::Kindle, Id::Creep),
            Id::Pip if hurt && mp >= 5 => Command::Skill(Move::TableRead, id),
            Id::Grant if mp >= 8 => Command::Skill(Move::Dispatch, id),
            _ => Command::Attack(Id::Creep),
        }
    }
    /// Share of fights won, and turns taken on average.
    fn rate(policy: fn(&Battle, Id) -> Command) -> (f32, f32) {
        let (mut won, mut turns) = (0, 0);
        for seed in 1..=400 {
            let mut b = Battle::new(seed);
            for _ in 0..20000 {
                let Some(id) = b.tick(1.0 / 30.0) else { if b.result().is_some() { break } else { continue } };
                if id.party() { turns += 1; let c = policy(&b, id); b.act(id, c); } else { b.enemy_turn(id); }
                for u in &b.units { assert!(u.hp >= 0 && u.hp <= u.max_hp && u.mp >= 0, "{u:?}"); }
            }
            assert!(b.result().is_some(), "fight {seed} never ended");
            won += (b.result() == Some(End::Won)) as i32;
        }
        (won as f32 / 400.0, turns as f32 / 400.0)
    }
    #[test]
    fn skills_nearly_always_win_and_mashing_attack_usually_does() {
        let (s, m) = (rate(sensible), rate(mash));
        println!("sensible {s:?}, mash {m:?}");
        assert!(s.0 > 0.97 && s.1 > 9.0 && s.1 < 22.0, "{s:?}");
        assert!(m.0 > 0.7 && m.1 > s.1, "{m:?}");
    }
    #[test]
    fn say_no_resets_scope_and_delays_the_boss() {
        let mut b = Battle::new(1);
        b.scope = 4;
        b.unit(Id::Creep).gauge = 0.9;
        b.act(Id::Wayfarer, Command::Skill(Move::SayNo, Id::Creep));
        assert!(b.scope == 0 && b.get(Id::Creep).gauge < 0.5);
    }
    #[test]
    fn a_duck_squashes_a_bug_and_coffee_revives() {
        let mut b = Battle::new(2);
        b.unit(Id::Creep).hp = 300;
        b.enemy_turn(Id::Creep);
        assert_eq!(b.alive(false).len(), 3);
        b.act(Id::Pip, Command::Item(Item::Duck, Id::Bug1));
        assert_eq!(b.get(Id::Bug1).hp, 0);
        b.unit(Id::Grant).hp = 0;
        b.act(Id::Pip, Command::Item(Item::Coffee, Id::Grant));
        assert_eq!(b.get(Id::Grant).hp, 90);
    }
}
