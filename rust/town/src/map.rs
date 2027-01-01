//! Where you can walk, kept free of drawing so it can be tested on its own.
//! x runs east, z runs toward the viewer, y is up.
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Rect { pub x0: f32, pub x1: f32, pub z0: f32, pub z1: f32 }
pub const fn rect(x0: f32, x1: f32, z0: f32, z1: f32) -> Rect { Rect { x0, x1, z0, z1 } }
impl Rect {
    fn has(&self, x: f32, z: f32, pad: f32) -> bool { x >= self.x0 - pad && x <= self.x1 + pad && z >= self.z0 - pad && z <= self.z1 + pad }
}

pub const TERRACE_Y: f32 = 1.4;
pub const STAIRS: Rect = rect(-2.6, 2.6, -8.0, -4.8);
pub const QUAY: Rect = rect(-27.5, 13.5, -4.8, 5.4);
/// The upper market, west of the oak, and the steps to it.
pub const UPPER: Rect = rect(-27.3, -20.1, -9.3, -4.8);
pub const STEPS: Rect = rect(-25.0, -22.2, -4.8, -2.7);
pub const PIER: Rect = rect(-1.7, 1.7, 5.4, 13.6);
pub const DOCK: Rect = rect(13.5, 20.0, -2.6, 0.8);
pub const TERRACE: Rect = rect(-6.4, 6.4, -15.0, -8.0);
pub const POSTS: [(f32, f32); 9] = [(-23.7, 4.7), (-12.9, 4.7), (-6.2, 4.7), (6.6, 4.7), (11.1, 4.7), (-3.4, -4.2), (3.4, -4.2), (14.2, 1.2), (-26.8, 4.7)];

/// Tubs of flowers and baskets of fish along the edge.
pub const TUBS: [(f32, f32); 9] = [(-21.3, 4.9), (-15.7, 4.9), (-14.7, 4.95), (3.1, 4.9), (8.1, 4.9), (13.0, 4.9), (-26.9, 0.9), (-10.9, 4.9), (13.0, 1.3)];

/// Half the width of a walker.
const RADIUS: f32 = 0.34;

#[derive(Clone, Copy, Debug)]
pub struct Solid { pub x: f32, pub z: f32, pub r: f32 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ramp { Flat, /** Rises from x0 to x1. */ AlongX, /** Rises from z1 to z0. */ AlongZ }
/// A floor with a height, or a ramp from `y` to `to`.
#[derive(Clone, Copy, Debug)]
pub struct Floor { pub on: Rect, pub y: f32, pub to: f32, pub ramp: Ramp }
impl Floor {
    pub fn flat(on: Rect, y: f32) -> Self { Self { on, y, to: y, ramp: Ramp::Flat } }
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let r = &self.on;
        let t = match self.ramp { Ramp::Flat => return self.y, Ramp::AlongX => (x - r.x0) / (r.x1 - r.x0), Ramp::AlongZ => (r.z1 - z) / (r.z1 - r.z0) };
        self.y + (self.to - self.y) * t.clamp(0.0, 1.0)
    }
}

/// Floors to stand on, things to walk around, and the routes between.
#[derive(Clone, Default)]
pub struct Ground { pub floors: Vec<Floor>, pub blocks: Vec<Rect>, pub rounds: Vec<Solid> }

/// Someone who has walked into you mustn't pin you in place: ignore them until you've stepped clear.
fn apart(x: f32, z: f32, solids: &[Solid]) -> Vec<Solid> {
    solids.iter().copied().filter(|s| (x - s.x).hypot(z - s.z) >= s.r + RADIUS).collect()
}

impl Ground {
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let under = self.floors.iter().filter(|f| f.on.has(x, z, 0.0)).map(|f| f.height(x, z)).fold(f32::MIN, f32::max);
        if under > f32::MIN { return under; }
        // A hair past an edge: take the nearest floor and never drop to sea level.
        let (mut best, mut near) = (0.0, f32::MAX);
        for f in &self.floors {
            let (cx, cz) = (x.clamp(f.on.x0, f.on.x1), z.clamp(f.on.z0, f.on.z1));
            let d = (cx - x).hypot(cz - z);
            if d < near { (near, best) = (d, f.height(cx, cz)); }
        }
        best
    }
    pub fn can_stand(&self, x: f32, z: f32, solids: &[Solid]) -> bool {
        // Every corner of the walker's footprint has to be over some floor, with no step too tall to take.
        let y = self.height(x, z);
        for (dx, dz) in [(-RADIUS, 0.0), (RADIUS, 0.0), (0.0, -RADIUS), (0.0, RADIUS)] {
            let (px, pz) = (x + dx, z + dz);
            if !self.floors.iter().any(|f| f.on.has(px, pz, 0.0)) || (self.height(px, pz) - y).abs() > 0.42 { return false; }
        }
        !self.blocks.iter().any(|b| b.has(x, z, RADIUS)) && !self.rounds.iter().chain(solids).any(|c| (x - c.x).hypot(z - c.z) < c.r + RADIUS)
    }
    /// Move with wall-sliding, including around round obstacles.
    pub fn walk(&self, x: f32, z: f32, dx: f32, dz: f32, solids: &[Solid]) -> (f32, f32) {
        let solids = apart(x, z, solids);
        if self.can_stand(x + dx, z + dz, &solids) { return (x + dx, z + dz); }
        let (len, heading) = (dx.hypot(dz), dz.atan2(dx));
        for turn in [0.4f32, -0.4, 0.8, -0.8, 1.2, -1.2] {
            let k = len * turn.cos();
            let (nx, nz) = (x + (heading + turn).cos() * k, z + (heading + turn).sin() * k);
            if self.can_stand(nx, nz, &solids) { return (nx, nz); }
        }
        (x, z)
    }
    /// Can you stroll in a straight line from a to b?
    fn clear(&self, a: (f32, f32), b: (f32, f32), solids: &[Solid]) -> bool {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / 0.15).ceil() as i32;
        (1..=n).all(|i| { let t = i as f32 / n as f32; self.can_stand(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, solids) })
    }
    /// Waypoints from here to the closest reachable place to (tx, tz). Floods the small town on a coarse
    /// grid, then pulls the route tight so nobody walks in staircase steps.
    pub fn route(&self, x: f32, z: f32, tx: f32, tz: f32, solids: &[Solid]) -> Vec<(f32, f32)> {
        let solids = apart(x, z, solids);
        let mut seen: HashMap<(i32, i32), usize> = HashMap::from([((0, 0), 0)]);
        // where, grid cell, came from
        let mut queue = vec![((x, z), (0, 0), 0usize)];
        let (mut best, mut near, mut q) = (0, (tx - x).hypot(tz - z), 0);
        while q < queue.len() {
            let (from, (i, j), _) = queue[q];
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let k = (i + di, j + dj);
                if seen.contains_key(&k) { continue; }
                let p = (x + k.0 as f32 * 0.4, z + k.1 as f32 * 0.4);
                if !self.can_stand(p.0, p.1, &solids) || !self.clear(from, p, &solids) { continue; }
                seen.insert(k, queue.len());
                let d = (tx - p.0).hypot(tz - p.1);
                if d < near { (near, best) = (d, queue.len()); }
                queue.push((p, k, q));
            }
            q += 1;
        }
        let mut back = vec![queue[best].0];
        while best != 0 { best = queue[best].2; back.push(queue[best].0); }
        back.reverse();
        let (mut out, mut i) = (vec![], 0);
        while i + 1 < back.len() {
            let mut j = back.len() - 1;
            while j > i + 1 && !self.clear(back[i], back[j], &solids) { j -= 1; }
            out.push(back[j]);
            i = j;
        }
        out
    }
}

/// The cart stands just in front of its owner.
pub const CART: (f32, f32) = (1.5, 0.55);
pub const CART_AHEAD: f32 = 0.62;

pub fn town_ground(stalls: impl Iterator<Item = (f32, f32)>) -> Ground {
    let mut g = Ground {
        floors: vec![Floor::flat(QUAY, 0.0), Floor::flat(PIER, 0.0), Floor::flat(DOCK, 0.0), Floor { on: STAIRS, y: 0.0, to: TERRACE_Y, ramp: Ramp::AlongZ }, Floor::flat(TERRACE, TERRACE_Y),
            Floor { on: STEPS, y: 0.0, to: TERRACE_Y, ramp: Ramp::AlongZ }, Floor::flat(UPPER, TERRACE_Y)],
        blocks: vec![
            rect(-4.9, -3.3, -4.9, -4.0), // notice board
            rect(-17.6, -14.4, -4.9, -4.2), // oak roots
            rect(-8.5, -7.6, 4.6, 5.4), // barrels
            rect(13.7, 15.3, -2.6, -1.9), // cargo
        ],
        rounds: vec![Solid { x: 0.0, z: 0.0, r: 2.05 }, Solid { x: 0.0, z: -13.0, r: 2.7 }],
    };
    g.blocks.extend(stalls.map(|(x, z)| rect(x - CART.0 / 2.0, x + CART.0 / 2.0, z + CART_AHEAD - CART.1 / 2.0, z + CART_AHEAD + CART.1 / 2.0)));
    g.blocks.extend(crate::town::SETS.map(|(x, z, _)| rect(x - 0.75, x + 0.75, z - 0.45, z + 0.45)));
    g.rounds.extend(POSTS.iter().map(|&(x, z)| Solid { x, z, r: 0.14 }));
    g.rounds.extend(TUBS.iter().map(|&(x, z)| Solid { x, z, r: 0.34 }));
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::{PEOPLE, VENDORS, ground};
    use std::collections::HashSet;
    fn crowd() -> Vec<Solid> { PEOPLE.map(|p| (p.1, p.2)).into_iter().chain(VENDORS.iter().map(|v| (v.x, v.z))).map(|(x, z)| Solid { x, z, r: 0.36 }).collect() }
    #[test]
    fn every_television_can_be_walked_up_to() {
        let (g, all) = (ground(), crowd());
        for (x, z, _) in crate::town::SETS {
            let e = *g.route(0.0, 3.4, x, z + 0.9, &all).last().unwrap();
            assert!((e.0 - x).hypot(e.1 - z) < 1.6, "{x}, {z}: stopped at {e:?}");
        }
    }
    #[test]
    fn everyone_the_board_and_the_boss_can_be_reached_from_the_pier() {
        let (g, step) = (ground(), 0.25);
        let (mut seen, mut queue) = (HashSet::from([(0, 50)]), vec![(0, 50)]);
        while let Some((i, j)) = queue.pop() {
            for n in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                if g.can_stand(n.0 as f32 * step, n.1 as f32 * step, &[]) && seen.insert(n) { queue.push(n); }
            }
        }
        for (x, z) in [(2.4, 2.4), (-14.2, -1.7), (-7.4, -2.0), (7.9, -2.0), (15.2, -0.6), (-4.1, -3.2), (0.0, -8.6)] { assert!(seen.contains(&((x / step) as i32, (z / step) as i32)), "{x}, {z}"); }
    }
    #[test]
    fn you_cannot_walk_off_the_quay() {
        let (g, mut r, mut p) = (ground(), crate::pixels::Rng(9), (0.0, 12.0));
        for i in 0..20000 {
            let a = (i / 60) as f32 * 2.399;
            p = g.walk(p.0, p.1, (a + r.next() * 0.2).cos() * 0.08, a.sin() * 0.08, &[]);
            assert!(g.floors.iter().any(|f| f.on.has(p.0, p.1, 0.0)), "{p:?}");
        }
    }
    #[test]
    fn every_stall_and_person_can_be_walked_to_and_left_again() {
        let (g, all) = (ground(), crowd());
        for s in &all {
            let e = *g.route(0.0, 3.4, s.x, s.z, &all).last().unwrap_or(&(0.0, 3.4));
            assert!((e.0 - s.x).hypot(e.1 - s.z) < 1.3, "{s:?}: stopped at {e:?}");
            let b = *g.route(e.0, e.1, 0.0, 3.4, &all).last().unwrap();
            assert!(b.0.hypot(b.1 - 3.4) < 0.5, "{s:?}: stuck coming back");
        }
    }
    #[test]
    fn a_route_is_walkable_all_the_way() {
        let (g, one) = (ground(), [Solid { x: 0.0, z: 3.0, r: 0.36 }]);
        for (x, z) in [(-14.2, -2.0), (16.4, -0.2), (0.0, -8.4), (0.0, -3.0), (1.05, 10.7)] {
            let mut at = (0.0, 3.9);
            for p in g.route(0.0, 3.9, x, z, &one) { assert!(g.clear(at, p, &one)); at = p; }
            assert!((at.0 - x).hypot(at.1 - z) < 0.5, "ended {at:?} for {x}, {z}");
        }
    }
    #[test]
    fn someone_standing_on_top_of_you_cannot_pin_you_there() {
        let (g, who) = (ground(), [Solid { x: 0.1, z: 3.4, r: 0.36 }]);
        let mut p = (0.0, 3.4);
        for _ in 0..30 { p = g.walk(p.0, p.1, -0.07, 0.0, &who); }
        assert!(p.0 < -1.5, "{p:?}");
        for _ in 0..60 { p = g.walk(p.0, p.1, 0.07, 0.0, &who); }
        assert!((p.0 - 0.1).hypot(p.1 - 3.4) >= 0.69, "and they are solid again once you're clear");
    }
    #[test]
    fn every_project_has_exactly_one_stall() {
        let sorted = |mut v: Vec<&'static str>| { v.sort(); v };
        assert_eq!(sorted(VENDORS.iter().map(|v| v.slug).collect()), sorted(crate::content::PROJECTS.iter().map(|p| p.slug).collect()));
        for v in VENDORS { assert_eq!((v.project, v.kind), { let p = crate::content::project(v.slug); (p.name, p.lane) }); }
    }
}
