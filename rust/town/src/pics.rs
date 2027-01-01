//! Small moving pictures for the menus: one for each project, and one for each section.
use crate::cast::{self, FRAME_W, Facing, Ink, Kind, Pose, Who};
use crate::pixels::*;
use crate::town::VENDORS;
use std::f32::consts::{PI, TAU};

pub const CARD: (i32, i32) = (56, 32);
pub const ICON: (i32, i32) = (24, 24);

const INK: u32 = 0x12283a;
const PAPER: u32 = 0xf6ead2;
const LAMP: u32 = 0xffcb6b;
const TEAL: u32 = 0x6fe0cf;
const CORAL: u32 = 0xf0785a;

/// Someone from the waist up, `w` by `h`.
pub fn bust(who: Who, pose: Pose, w: i32, h: i32) -> Grid {
    let y0 = match who.look().kind { Kind::Person => 4, Kind::Sqwirl => 11, Kind::Automaton => 1, Kind::Sloth => 5, Kind::Fox | Kind::Otter => 2 };
    let from = cast::frame(who, Facing::Down, pose);
    let mut out = Grid::new(w, h);
    out.blit(&from, (w - FRAME_W) / 2, -y0);
    out
}
/// Evening light in bands, with the edges between them broken up.
fn dusk(g: &mut Grid, top: u32, low: u32) {
    let (a, b) = (top, low);
    for y in 0..g.h { for x in 0..g.w {
        let t = y as f32 / g.h as f32 * 5.0 + ((x + y) % 2) as f32 * 0.5;
        g.put(x, y, mix(hex(a), hex(b), (t.floor() / 5.0).min(1.0)));
    } }
}
fn blend(a: u32, b: u32, t: f32) -> u32 { let [r, g, b] = mix(hex(a), hex(b), t); (r as u32) << 16 | (g as u32) << 8 | b as u32 }
fn wave(t: f32, secs: f32) -> f32 { (t / secs * TAU).sin() }
/// 0 to 1, over and over.
fn turn(t: f32, secs: f32) -> f32 { (t / secs).rem_euclid(1.0) }
fn page(g: &mut Grid, x: f32, y: f32, w: i32, h: i32) { g.bar(x + 1.0, y + 1.0, w, h, INK); g.bar(x, y, w, h, PAPER); g.bar(x, y, w, 1, 0xffffff); }

/// The picture called `name` at `t` seconds. A project's slug gives its card.
pub fn draw(name: &str, t: f32) -> Grid {
    match VENDORS.iter().find(|v| v.slug == name) { Some(v) => card(v.slug, v.who, t), None => icon(name, t) }
}

fn card(slug: &str, who: Who, t: f32) -> Grid {
    let mut grid = Grid::new(CARD.0, CARD.1);
    let g = &mut grid;
    let (top, low) = match slug {
        "flowstate" => (0x4a3f6b, 0x8a6a8c), "orchestrator" => (0x1f3a4c, 0x2f6a70), "tableread" => (0x4a2436, 0x8a4048), "open-cinescript" => (0x22263a, 0x4c4a68),
        "sqwirld" => (0x5f8a6c, 0xc8c078), "fluffa" => (0x6fa8c0, 0xb8d8b0), "open-tactics" => (0x5a4a6c, 0xb88a78), "veinos" => (0x2a1420, 0x6a2438),
        "upfund" => (0x1f4a4c, 0x4c8a68), "vein" => (0x3a0c1c, 0x7c1c34), "fateblade" => (0x14162c, 0x4a2a4c), "starforge" => (0x141c48, 0x4a58b0), "nexus" => (0x1c1f44, 0x4a3f7c), "trubuvy" => (0x2a2440, 0x7c4a48), _ => (0x1c2a44, 0x3c4a7c),
    };
    dusk(g, top, low);
    let beat = turn(t, 2.4);
    match slug {
        "flowstate" => {
            page(g, 30.0, 5.0, 21, 23);
            let n = (turn(t, 5.0) * 70.0) as i32;
            for row in 0..5 { let len = (n - row * 14).clamp(0, [14, 16, 12, 15, 9][row as usize]); g.bar(32.0, 8.0 + row as f32 * 4.0, len, 1, 0x5a4a6c); }
            let row = (n / 14).min(4);
            let (x, y) = (32.0 + (n - row * 14).min(15) as f32, 8.0 + row as f32 * 4.0);
            g.stroke(x, y, x + 6.0, y - 9.0, 0xffffff, 2); // the quill
            g.stroke(x + 2.0, y - 2.0, x + 7.0, y - 8.0, 0xc9b8e0, 1);
            g.dot(x, y, INK);
        }
        "orchestrator" => for i in 0..4 {
            let y = 4.0 + i as f32 * 7.0;
            let done = turn(t + i as f32 * 1.3, 3.0 + i as f32);
            g.bar(29.0, y, 24, 5, INK);
            g.bar(34.0, y + 1.0, 18, 3, 0x2c4a58);
            g.bar(34.0, y + 1.0, (done * 18.0) as i32, 3, if done > 0.9 { LAMP } else { TEAL });
            g.bar(30.0, y + 1.0, 3, 3, if done > 0.9 { LAMP } else if (t * 3.0 + i as f32) as i32 % 2 == 0 { 0x7fd08a } else { 0x3a6a50 });
        },
        "tableread" => {
            // the page, and the voice coming off it
            page(g, 30.0, 14.0, 20, 15);
            for (i, w) in [12, 8, 14, 7].into_iter().enumerate() { g.bar(32.0 + (i % 2) as f32 * 3.0, 17.0 + i as f32 * 3.0, w, 1, if i as i32 == (t * 1.2) as i32 % 4 { CORAL } else { 0x7a5a5c }); }
            for i in 0..11 { let h = 1 + (((t * 7.0 + i as f32 * 1.7).sin() * (t * 2.3 + i as f32).cos()).abs() * 8.0) as i32; g.bar(30.0 + i as f32 * 2.0, 7.0 - h as f32 / 2.0, 1, h, LAMP); }
        }
        "open-cinescript" => {
            let open = if beat < 0.6 { 6.0 } else if beat < 0.66 { 2.0 } else { 0.0 };
            g.bar(30.0, 12.0, 22, 13, INK);
            g.bar(31.0, 13.0, 20, 11, 0x343a50);
            g.bar(33.0, 16.0, 9, 1, PAPER);
            g.bar(33.0, 19.0, 13, 1, 0x9aa4b8);
            for i in 0..22 { let y = 9.0 - open * i as f32 / 21.0; g.bar(30.0 + i as f32, y, 1, 3, if (i / 3) % 2 == 0 { PAPER } else { INK }); }
            // film running past underneath
            g.bar(28.0, 27.0, 28, 5, INK);
            for i in 0..8 { let x = 28.0 + (i as f32 * 4.0 - (t * 9.0) % 4.0); g.bar(x, 28.0, 2, 3, [TEAL, CORAL, LAMP][((i as f32 + (t * 9.0 / 4.0).floor()) as usize) % 3]); }
        }
        "sqwirld" => {
            g.slab(42.0, 6.0, 10, 26, ramp(0x7a5236));
            g.stroke(44.0, 14.0, 33.0, 10.0, 0x7a5236, 2);
            for (x, y, r) in [(33.0, 7.0, 5.0), (41.0, 3.0, 7.0), (52.0, 5.0, 7.0)] { g.orb(x + wave(t, 4.0) * 0.6, y, r, r * 0.7, 0x4a8560); }
            // an acorn comes down, bounces, and rolls off
            let (x, y) = if beat < 0.4 { (35.0, 11.0 + beat * beat * 100.0) } else { (35.0 - (beat - 0.4) * 8.0, 27.0 - ((beat - 0.4) * 9.0).sin().abs() * 6.0 * (1.0 - beat)) };
            g.bar(28.0, 30.0, 28, 2, 0x4a6a3c);
            g.orb(x, y, 2.2, 2.6, 0xd08a3c);
            g.bar(x - 2.0, y - 3.0, 5, 2, 0x5c3d2a);
        }
        "fluffa" => {
            g.bar(0.0, 24.0, 56, 8, 0x5f9a4c);
            for i in 0..4 { g.bar(i as f32 * 16.0, 24.0, 8, 8, 0x6dab56); }
            for i in 0..4 { g.bar(45.0 + i as f32 * 3.0, 9.0, 1, 17, 0xc4d4d0); g.bar(45.0, 11.0 + i as f32 * 4.0, 11, 1, 0xc4d4d0); }
            g.bar(43.0, 7.0, 2, 20, 0xffffff);
            g.bar(43.0, 7.0, 13, 2, 0xffffff);
            // off the boot and into the net
            let k = (beat * 1.4).min(1.0);
            let (x, y) = (27.0 + k * 23.0, 26.0 - (k * PI * 0.85).sin() * 17.0);
            if k == 1.0 && (t * 10.0) as i32 % 2 == 0 { for (dx, dy) in [(-5.0, -4.0), (4.0, -5.0), (-4.0, 4.0), (5.0, 3.0)] { g.bar(x + dx, y + dy, 2, 2, LAMP); } }
            g.orb(x, y, 3.2, 3.2, 0xf7f4ea);
            let a = t * 9.0 * (1.0 - k.floor());
            g.bar(x + a.cos() * 1.5 - 0.5, y + a.sin() * 1.5 - 0.5, 2, 2, INK);
        }
        "open-tactics" => {
            let tile = |i: i32, j: i32| (42.0 + (i - j) as f32 * 6.0, 13.0 + (i + j) as f32 * 3.0);
            for i in 0..3 { for j in 0..3 {
                let (x, y) = tile(i, j);
                for k in 0..4 { let w = 12 - k * 3; g.bar(x - w as f32 / 2.0, y - k as f32, w, 1 + k * 2, if (i + j) % 2 == 0 { 0xe0d4b8 } else { 0x9a8c90 }); }
            } }
            let path = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (0, 1)];
            let at = turn(t, 6.4) * 8.0;
            let (p, q, k) = (path[at as usize % 8], path[(at as usize + 1) % 8], (at.fract() * 2.0).min(1.0));
            let (a, b) = (tile(p.0, p.1), tile(q.0, q.1));
            let (x, y) = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k - (k * PI).sin() * 5.0);
            g.orb(x, y - 1.0, 3.0, 1.8, 0xb8443f);
            g.bar(x - 1.0, y - 7.0, 3, 6, 0xb8443f);
            g.orb(x, y - 8.0, 2.4, 2.4, 0xd8584e);
        }
        "veinos" => {
            // a screen that wakes, and its bar along the bottom
            g.bar(29.0, 4.0, 26, 19, INK);
            g.bar(30.0, 5.0, 24, 17, blend(0x3a1626, 0x8c2440, (t * 1.3).sin() * 0.5 + 0.5));
            let w = (wave(t, 4.0) * 3.0) as i32;
            g.bar(32.0, 7.0, 10 + w, 9, PAPER);
            g.bar(44.0 + w as f32, 7.0, 8 - w, 9, 0xe8a0b0);
            g.bar(30.0, 19.0, 24, 3, INK);
            for i in 0..5 { g.bar(33.0 + i as f32 * 4.0, 20.0, 2, 1, if i == (t * 1.5) as i32 % 5 { LAMP } else { 0x8a6a78 }); }
            g.bar(40.0, 23.0, 4, 4, INK);
            g.bar(35.0, 27.0, 14, 2, INK);
        }
        "upfund" => {
            let n = turn(t, 6.0) * 7.0;
            for i in 0..3 {
                let x = 32.0 + i as f32 * 8.0;
                let have = ((n - i as f32 * 0.7).max(0.0) as i32).min([5, 3, 6][i]);
                for c in 0..have { g.bar(x - 2.0, 27.0 - c as f32 * 3.0, 7, 3, 0x9a6a24); g.bar(x - 2.0, 27.0 - c as f32 * 3.0, 7, 2, LAMP); g.bar(x - 1.0, 27.0 - c as f32 * 3.0, 3, 1, 0xfff1c4); }
                if have < [5, 3, 6][i] { let y = (n.fract() * (26 - have * 3) as f32).min(24.0); g.bar(x - 2.0, y, 7, 2, LAMP); }
            }
            g.bar(28.0, 30.0, 28, 2, 0x5a4030);
        }
        "vein" => {
            // one window; whatever you open slides into it
            g.bar(28.0, 4.0, 27, 24, INK);
            g.bar(29.0, 5.0, 25, 22, 0x1e2226);
            g.bar(29.0, 5.0, 25, 3, 0x9a2440);
            let n = (t / 1.6) as usize % 3;
            for i in 0..4 { g.bar(30.0, 10.0 + i as f32 * 4.0, 7, 2, if i == n { CORAL } else { 0x5a6268 }); }
            let slide = (1.0 - turn(t, 1.6) * 4.0).max(0.0) * 6.0;
            let (x, y) = (39.0 + slide, 10.0);
            let w = 14 - slide as i32;
            match n {
                0 => { g.bar(x, y, w, 14, 0xf0b070); g.bar(x, y + 9.0, w, 5, 0x5a7a4c); }
                1 => { g.bar(x, y, w, 14, PAPER); for r in 0..5 { g.bar(x + 1.0, y + 2.0 + r as f32 * 2.5, (w - 3).max(1), 1, 0x8a8090); } }
                _ => { g.bar(x, y, w, 14, 0x2c3a48); for r in 0..4 { g.bar(x + 3.0, y + 3.0 + r as f32, r + 1, 1, LAMP); g.bar(x + 3.0, y + 10.0 - r as f32, r + 1, 1, LAMP); } }
            }
        }
        "fateblade" => {
            // a sword in the ground, and lights that come to rest by it
            g.bar(26.0, 27.0, 30, 5, 0x1c1a2a);
            g.bar(41.0, 9.0, 3, 19, 0xd8dce8);
            g.bar(41.0, 9.0, 1, 19, 0xffffff);
            g.bar(37.0, 8.0, 11, 2, 0xb8343f);
            g.bar(41.0, 3.0, 3, 5, 0x6a4a3c);
            for i in 0..3 {
                let a = t * 0.9 + i as f32 * TAU / 3.0;
                let (x, y) = (42.0 + a.cos() * 11.0, 16.0 + a.sin() * 6.0);
                g.disc(x, y, 2.2, 2.2, blend(TEAL, 0xffffff, wave(t + i as f32, 1.3) * 0.5 + 0.5));
            }
        }
        "starforge" => {
            for i in 0..9 { let (x, y) = ((i * 23 % 52) as f32 + 2.0, (i * 13 % 22) as f32 + 1.0); if (t * 2.0) as i32 % 9 != i { g.dot(x, y, 0xffffff); } }
            // the anvil, and a star being beaten into shape on it
            g.bar(32.0, 22.0, 20, 4, INK);
            g.bar(37.0, 26.0, 10, 2, INK);
            g.bar(34.0, 28.0, 16, 4, INK);
            let hit = beat < 0.12;
            let r = if hit { 4.6 } else { 3.2 + wave(t, 1.2) * 0.3 };
            g.disc(42.0, 18.0, r, r * if hit { 0.6 } else { 1.0 }, if hit { 0xffffff } else { LAMP });
            if beat < 0.3 { for i in 0..6 { let (a, k) = (i as f32 * PI / 5.0, 4.0 + beat * 40.0); g.bar(42.0 - a.cos() * k, 18.0 - a.sin() * k * 0.8, 1, 1, LAMP); } }
            let y = if hit { 9.0 } else { 9.0 - (beat * 1.1).min(1.0) * 7.0 };
            g.bar(39.0, y, 8, 5, 0xb8c4d8);
        }
        "nexus" => {
            let hub = (42.0, 16.0);
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU + t * 0.25;
                let (x, y) = (hub.0 + a.cos() * 11.0, hub.1 + a.sin() * 11.0);
                g.stroke(hub.0, hub.1, x, y, 0x5a55a0, 1);
                let k = turn(t + i as f32 * 0.4, 1.4);
                let k = if i % 2 == 0 { k } else { 1.0 - k };
                g.bar(hub.0 + (x - hub.0) * k - 0.5, hub.1 + (y - hub.1) * k - 0.5, 2, 2, TEAL);
                g.orb(x, y, 2.6, 2.6, if i % 2 == 0 { 0xb8a4ff } else { 0xf0a0c8 });
            }
            g.orb(hub.0, hub.1, 4.4 + wave(t, 1.4) * 0.4, 4.4, 0xf0e8ff);
        }
        "trubuvy" => {
            // four voices round a fire
            for i in 0..3 { let h = 7.0 + wave(t + i as f32 * 0.21, 0.5) * 2.0; g.orb(42.0 + (i as f32 - 1.0) * 2.6, 24.0 - h / 2.0, 2.0, h / 2.0, [0xf0785a, 0xffcb6b, 0xf0985a][i]); }
            g.stroke(37.0, 26.0, 47.0, 28.0, 0x5a3c2c, 2);
            g.stroke(37.0, 28.0, 47.0, 26.0, 0x6b4a34, 2);
            let who = (t / 1.2) as usize % 4;
            for (i, (x, y, c)) in [(32.0, 14.0, 0xe2a884), (37.0, 9.0, 0x8a5a3c), (47.0, 9.0, 0xf0c8a4), (52.0, 14.0, 0xb87a52)].into_iter().enumerate() {
                let up = if i == who { (t * 6.0).sin().abs() * 1.5 } else { 0.0 };
                g.orb(x, y - up, 3.0, 3.0, c);
                g.orb(x, y - 1.6 - up, 3.0, 1.8, [0x3a2c38, 0xc04a34, 0xe8d48a, 0x4a4a55][i]);
                if i == who { g.bar(x - 3.0, y - 10.0, 7, 4, PAPER); g.dot(x, y - 6.0, PAPER); for d in 0..((t * 5.0) as i32 % 4) { g.dot(x - 2.0 + d as f32 * 2.0, y - 8.0, INK); } }
            }
        }
        _ => for (i, (x, y, w, h)) in [(29.0, 5.0, 13, 10), (43.0, 9.0, 12, 9), (33.0, 18.0, 15, 10)].into_iter().enumerate() {
            let y = y + wave(t + i as f32 * 0.9, 3.0) * 1.5;
            g.bar(x, y, w, h, 0x24506c);
            g.bar(x, y, w, 1, TEAL);
            for r in 0..(h - 4) / 2 { let add = (r + i as i32) % 3 != 0; g.bar(x + 2.0, y + 3.0 + r as f32 * 2.0, (w - 5).min(3 + ((t * 6.0) as i32 + r * 5 + i as i32 * 3) % 12), 1, if add { 0x8ff0b0 } else { CORAL }); }
        },
    }
    // the keeper, breathing, with a wave now and then
    let pose = if turn(t + slug.len() as f32, 7.0) > 0.88 { Pose::Cheer } else { Pose::Stand };
    let b = bust(who, pose, 28, 30);
    g.blit(&b, 0, 2 + (wave(t + slug.len() as f32, 2.0) > 0.3) as i32);
    grid
}

fn icon(name: &str, t: f32) -> Grid {
    let mut grid = Grid::new(ICON.0, ICON.1);
    let g = &mut grid;
    let walk = [Pose::Step1, Pose::Stand, Pose::Step2, Pose::Stand][(t * 6.0) as usize % 4];
    match name {
        // the lighthouse, sweeping
        "roster" => {
            dusk(g, 0x3a3560, 0xc07a70);
            let a = wave(t, 3.0);
            for i in 0..11 { let h = i / 3; g.bar(12.0 + a.signum() * i as f32, 6.0 - h as f32 + i as f32 * 0.1, 1, 1 + h * 2, blend(0xc07a70, LAMP, a.abs() * (1.0 - i as f32 / 14.0))); }
            for y in 0..13 { let w = 5 + y / 4; g.bar(12.0 - w as f32 / 2.0, 8.0 + y as f32, w, 1, if y / 3 % 2 == 0 { PAPER } else { CORAL }); }
            g.bar(9.0, 4.0, 6, 4, INK);
            g.bar(10.0, 4.0, 4, 3, blend(LAMP, 0xffffff, a.abs()));
            g.bar(8.0, 3.0, 8, 1, INK);
            for x in 0..24 { g.bar(x as f32, 21.0 + ((x as f32 * 0.8 + t * 2.0).sin() > 0.3) as i32 as f32, 1, 3, 0x2f7f86); }
        }
        // a little television
        "play" => {
            g.stroke(12.0, 6.0, 7.0, 1.0, 0x9aa4b0, 1);
            g.stroke(12.0, 6.0, 17.0, 1.0, 0x9aa4b0, 1);
            g.slab(2.0, 6.0, 20, 15, ramp(0x8a5a3c));
            g.bar(4.0, 8.0, 13, 11, INK);
            for i in 0..3 { let k = turn(t + i as f32 * 0.7, 2.1); g.bar(5.0 + k * 9.0, 10.0 + i as f32 * 3.0, 3, 2, [TEAL, LAMP, CORAL][i]); }
            g.bar(19.0, 9.0, 2, 2, LAMP);
            g.bar(19.0, 13.0, 2, 2, PAPER);
        }
        // a flag at the end of a road
        "ships" => {
            dusk(g, 0x2b7486, 0x143f55);
            for i in 0..7 { let on = i < (turn(t, 2.8) * 10.0) as i32; g.bar(2.0 + i as f32 * 2.2, 20.0 - (i / 2) as f32 * 2.0, 2, 2, if on { LAMP } else { 0x6d8a94 }); }
            g.orb(18.0, 19.0, 5.0, 2.6, 0x5f9a4c);
            g.bar(17.0, 4.0, 1, 14, PAPER);
            for i in 0..6 { g.bar(18.0 + i as f32, 5.0 + (t * 5.0 + i as f32).sin() * 0.8, 1, 5, CORAL); }
        }
        // a page of jobs, with one just ticked
        "quests" => {
            g.bar(4.0, 3.0, 16, 19, 0xb09a70);
            g.bar(5.0, 2.0, 14, 19, PAPER);
            g.bar(3.0, 2.0, 18, 2, 0xd8a659);
            g.bar(3.0, 20.0, 18, 2, 0xd8a659);
            let n = (turn(t, 4.0) * 4.0) as i32;
            for i in 0..3 { let y = 7.0 + i as f32 * 4.0; g.bar(7.0, y, 2, 2, if i < n { 0x2f9a5a } else { CORAL }); g.bar(11.0, y, [6, 5, 6][i as usize], 1, 0x7c86a0); }
        }
        // a jar, and a coin on its way in
        "fund" => {
            let n = (turn(t, 4.0) * 5.0) as i32;
            g.bar(5.0, 8.0, 14, 14, 0x2c6a78);
            g.bar(4.0, 7.0, 16, 2, 0xbfe4e4);
            for i in 0..n { g.bar(7.0, 19.0 - i as f32 * 3.0, 10, 2, LAMP); }
            g.bar(8.0, turn(t, 0.8) * 8.0 - 2.0, 8, 2, 0xfff1c4);
            g.bar(5.0, 8.0, 1, 14, 0xbfe4e4);
        }
        // home
        "site" => {
            dusk(g, 0x3a3560, 0xc07a70);
            for i in 0..9 { g.bar(12.0 - i as f32, 3.0 + i as f32, 1 + i * 2, 1, 0xb8443f); }
            g.bar(5.0, 12.0, 15, 10, PAPER);
            g.bar(10.0, 15.0, 4, 7, 0x6b4a34);
            g.bar(15.0, 14.0, 3, 3, blend(LAMP, 0xffffff, wave(t, 1.6) * 0.5 + 0.5));
        }
        // a bulb having one
        "ideas" => {
            let on = turn(t, 1.8) < 0.7;
            if on { for i in 0..8 { let a = i as f32 / 8.0 * TAU + t * 0.4; let r = 9.5 + wave(t, 0.6) * 0.8; g.bar(11.5 + a.cos() * r, 9.5 + a.sin() * r, 2, 2, LAMP); } }
            g.orb(12.0, 10.0, 6.0, 6.0, if on { 0xffd95a } else { 0x6c8088 });
            g.bar(10.0, 15.0, 5, 2, 0x9aa4b0);
            g.bar(10.0, 18.0, 5, 1, 0x9aa4b0);
            g.bar(11.0, 20.0, 3, 1, 0x6c7480);
        }
        "story" => { let y = (walk != Pose::Stand) as i32; g.blit(&bust(Who::Grant, walk, 24, 24), 0, y); }
        // a letter, opening
        "contact" => {
            let k = (wave(t, 2.6) * 1.6).clamp(-1.0, 1.0) * 0.5 + 0.5;
            let up = k * 7.0;
            if k > 0.1 { g.bar(5.0, 9.0 - up, 14, 9, 0xffffff); for i in 0..3 { g.bar(7.0, 11.0 - up + i as f32 * 2.0, [9, 7, 8][i], 1, 0x7c86a0); } }
            g.bar(3.0, 9.0, 18, 12, 0xe0cfa8);
            for i in 0..9 { g.bar(3.0 + i as f32, 9.0 + i as f32 * 0.7, 18 - i * 2, 1, PAPER); }
            g.bar(3.0, 20.0, 18, 1, 0xb09a70);
            g.orb(12.0, 15.0, 2.4, 2.4, 0xd8402e);
        }
        "settings" => for (x, y, r, way) in [(9.0, 13.0, 6.0, 1.0), (18.0, 6.0, 4.0, -1.5)] {
            for i in 0..8 { let a = i as f32 / 8.0 * TAU + t * way; g.bar(x + a.cos() * r - 1.0, y + a.sin() * r - 1.0, 3, 3, 0xb8864a); }
            g.orb(x, y, r, r, 0xd8a659);
            g.disc(x, y, r * 0.4, r * 0.4, INK);
        },
        // out for a walk
        _ => { let y = (walk != Pose::Stand) as i32; g.blit(&bust(Who::Wayfarer, walk, 24, 24), 0, y); }
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_project_and_section_has_a_picture_that_moves() {
        let names = VENDORS.iter().map(|v| v.slug).chain(["play", "ships", "quests", "fund", "site", "roster", "ideas", "story", "contact", "settings", "walk"]);
        for n in names {
            let first = draw(n, 0.0).data;
            assert!((1..40).any(|i| draw(n, i as f32 * 0.125).data != first), "{n} stands still");
        }
    }
}
