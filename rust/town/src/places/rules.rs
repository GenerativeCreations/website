//! The small rules behind the places, kept apart from drawing so they can be tested.

// ---- Open Tactics: height and facing
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side { North, East, South, West }
impl Side {
    pub const ALL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];
    pub fn opposite(self) -> Side { Self::ALL[(self as usize + 2) % 4] }
    pub fn name(self) -> &'static str { ["north", "east", "south", "west"][self as usize] }
    /// Which way it lies from the knight.
    pub fn way(self) -> (f32, f32) { [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][self as usize] }
    /// How much higher than the knight you stand there.
    pub fn climb(self) -> i32 { let (x, z) = self.way(); BOARD[(2.0 + z) as usize][(2.0 + x) as usize] - 1 }
}
/// Damage for a blow from `from`, given where the target is facing and how much higher you stand.
pub fn blow(from: Side, facing: Side, climb: i32) -> (i32, &'static str) {
    let (k, part) = if from == facing { (1.0, "front") } else if from == facing.opposite() { (2.0, "back") } else { (1.4, "side") };
    ((20.0 * k * (1.0 + 0.25 * climb.signum() as f32)).round() as i32, part)
}
pub const KNIGHT_HP: i32 = 100;
pub const KNIGHT_TURNS: i32 = 3;
/// Tile heights in steps, north row first. The knight stands in the middle.
pub const BOARD: [[i32; 5]; 5] = [[0, 1, 1, 1, 0], [1, 1, 1, 1, 1], [1, 2, 1, 1, 0], [0, 1, 0, 0, 0], [0, 0, 0, 0, 0]];

// ---- Vein: who comes to the window, and what each of them needs
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Help { Open, Undo }
pub struct Caller { pub ask: &'static str, pub need: Help, pub slip: &'static str, pub thanks: &'static str, pub log: &'static str }
pub const CALLERS: [Caller; 4] = [
    Caller { ask: "I have a photograph of a sunset. I was told photographs are three counters down.", need: Help::Open, slip: "that's a picture, and pictures open here", thanks: "It is larger than I remembered. So is the sun.", log: "Photo: opened" },
    Caller { ask: "A film, and the folder it lives in. I want to see both. I know I can't have both.", need: Help::Open, slip: "they can have both, side by side", thanks: "Both. At the same time. I may sit down.", log: "Film + folder: side by side" },
    Caller { ask: "I threw away the lighthouse plans. The only copy. I have been standing here since noon.", need: Help::Undo, slip: "there's nothing to open until we undo it", thanks: "The plans! I will never tidy again.", log: "Plans: un-thrown-away" },
    Caller { ask: "I have a web page. It isn't even a file. I'm sorry.", need: Help::Open, slip: "web pages come through this window too", thanks: "Nobody has ever said yes to me before.", log: "Web page: opened" },
];

// ---- Trubuvy: weighted votes, most first
pub fn tally(votes: &[(&'static str, i32)]) -> Vec<(&'static str, i32)> {
    let mut sum: Vec<(&str, i32)> = vec![];
    for (c, w) in votes { match sum.iter_mut().find(|s| s.0 == *c) { Some(s) => s.1 += w, None => sum.push((c, *w)) } }
    // a handful at most, and the library's sort is a big download
    for i in 1..sum.len() { for j in (1..=i).rev() { if sum[j].1 > sum[j - 1].1 { sum.swap(j, j - 1); } } }
    sum
}

// ---- Open Cinescript: shots and what they cost
pub struct Shot { pub name: &'static str, pub cost: i32, pub dist: f32, pub to: f32, pub up: f32, pub rise: f32 }
pub const SHOTS: [Shot; 3] = [
    Shot { name: "Wide and still", cost: 2, dist: 11.0, to: 11.0, up: 2.4, rise: 2.4 },
    Shot { name: "Slow push in", cost: 4, dist: 10.0, to: 5.0, up: 1.6, rise: 1.0 },
    Shot { name: "Crane up", cost: 6, dist: 7.0, to: 10.0, up: 0.4, rise: 6.0 },
];
pub const SHOT_BUDGET: i32 = 12;

// ---- FLUFFA: three corners of a goal, and an otter who can't be everywhere
pub const CORNERS: [(&str, f32); 3] = [("left", -2.1), ("middle", 0.0), ("right", 2.1)];
/// How far the keeper paces from the middle, how fast, and how far a dive covers.
pub const PACE: (f32, f32) = (1.9, 1.5);
pub const DIVE: f32 = 1.25;
pub fn keeper_at(t: f32) -> f32 { (t * PACE.1).sin() * PACE.0 }
pub fn saved(keeper: f32, shot: f32) -> bool { (keeper - shot).abs() < DIVE }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_knight_falls_only_if_you_keep_getting_behind_him() {
        use Side::*;
        let play = |order: [Side; 3]| { let (mut hp, mut facing) = (KNIGHT_HP, South); for s in order { hp -= blow(s, facing, s.climb()).0; facing = s; } hp <= 0 };
        let mut wins = 0;
        for a in Side::ALL { for b in Side::ALL { for c in Side::ALL { wins += play([a, b, c]) as i32; } } }
        assert!(play([North, South, North]) && !play([South, South, South]));
        assert!((3..=21).contains(&wins), "{wins} of 64 orders win");
    }
    #[test]
    fn the_window_gets_both_kinds_of_caller() { for h in [Help::Open, Help::Undo] { assert!(CALLERS.iter().any(|c| c.need == h)); } }
    #[test]
    fn every_corner_is_open_some_of_the_time_and_never_always() {
        for (name, x) in CORNERS {
            let open = (0..1000).filter(|i| !saved(keeper_at(*i as f32 * 0.05), x)).count();
            assert!((300..900).contains(&open), "{name}: open {open} of 1000");
        }
    }
    #[test]
    fn a_boatbuilder_outvotes_tar() { assert_eq!(tally(&[("tar", 1), ("tar", 1), ("plank", 3)]), [("plank", 3), ("tar", 2)]); }
    #[test]
    fn the_film_budget_can_be_met_and_can_be_blown() { assert!(SHOTS[0].cost * 3 <= SHOT_BUDGET && SHOTS[2].cost * 3 > SHOT_BUDGET); }
}
