//! The town: a stone quay in the evening sea, with a stall for every project.
use crate::cast::{Facing, Who};
use crate::harbour::*;
use crate::map::*;
use crate::math::*;
use crate::mesh::*;
use crate::pixels::{Grid, Rng, hex};
use crate::scene::*;
use std::f32::consts::{PI, TAU};

pub const SEA_Y: f32 = -1.5;

/// One person per project, at a stall in town, with the project's name over their head.
pub struct Vendor { pub slug: &'static str, pub project: &'static str, pub kind: Lane, pub who: Who, pub name: &'static str, pub x: f32, pub z: f32, pub facing: Facing, pub pitch: &'static str }
use crate::content::{GAMES, Lane};

macro_rules! stalls { ($($slug:literal $project:literal $kind:ident $who:ident $name:literal ($x:literal, $z:literal) $facing:ident $pitch:literal)*) => {
    &[$(Vendor { slug: $slug, project: $project, kind: Lane::$kind, who: Who::$who, name: $name, x: $x, z: $z, facing: Facing::$facing, pitch: $pitch }),*]
} }
pub const VENDORS: &[Vendor] = stalls! {
    // around the oak and on the upper market: games
    "sqwirld" "SQWIRLD" Game Burr "Burr" (-17.7, -2.2) Down "SQWIRLD! A free online world where everyone's a sqwirl, climbing one giant oak together. It runs in a browser tab. No download, no sign-up."
    "open-tactics" "Open Tactics" Game Roe "Roe" (-22.7, 3.1) Down "Open Tactics. A turn-based battle game across Renaissance Italy. Where you stand, how high, and who has their back turned can win it. You can play it right here."
    "fluffa" "FLUFFA" Game Tansy "Tansy" (-25.4, 3.1) Right "FLUFFA! World Cup football where every player is an animal. Send your friends a link and they're on the pitch. No download, no sign-up."
    "fateblade" "Fateblade" Game Sable "Sable" (-19.9, 3.1) Down "Fateblade. An anime action RPG where the dead don't always rest. You fight in real time, and your choices stay with you. It's still in development."
    "starforge" "Starforge" Game Comet "Comet" (-25.5, -7.3) Down "Starforge! An action RPG about a school in SPACE. You learn to bend gravity and fight with it, by spell or by sword. It's an early prototype. So am I."
    // by the workshop: tools
    "flowstate" "Flowstate" Tool Wren "Wren" (-10.5, -2.3) Down "Flowstate. A writing app with AI helpers that read your whole project. You always see which words are yours and which are AI's. Free for Mac, Windows and Linux."
    "orchestrator" "Orchestrator" Tool Dex "Dex" (-21.8, -7.3) Down "Orchestrator. One screen for all your AI coding agents. See what each one is doing, and step in when it needs you, even from your phone. It isn't public yet."
    "tableread" "TableRead" Tool Fenn "Fenn" (-5.3, 2.6) Down "TableRead! It reads your screenplay aloud, with a voice for each character. Pin a note to a line and it follows that line into the next draft. Free for Mac and Windows."
    "open-cinescript" "Open Cinescript" Tool Viv "Viv" (-9.1, 3.1) Down "Open Cinescript. It turns a screenplay into a film, shot by shot. Use your own graphics card or a cloud service you choose. It's an early beta for Windows."
    // in the square, next to the fountain
    "upfund" "upfund" Infra Florin "Florin" (-3.5, -1.6) Right "upfund. A board for your website. People vote on what you build next and pre-order it, and their card is only charged when you ship. Real pledges aren't open yet."
    // by the engine house
    "veinos" "VeinOS" Infra Lento "Lento" (10.85, -2.6) Down "VeinOS. One calm desktop... the same on every computer you own. Talk to it, and what you say never leaves the machine. It's early. No hurry."
    "vein" "Vein" Tool Reeve "Reeve" (6.4, -0.9) Down "Vein. One window that opens nearly everything: folders, films, PDFs, 3D models, web pages, side by side. Free for Windows and Mac. Next!"
    // by the sky dock
    "nexus" "Nexus" Platform Relay "Relay" (9.4, 3.0) Left "Nexus. The part of an online game that carries messages. I'd tell each player only what's near them, so crowded worlds stay fast. I'm still an idea on paper."
    "trubuvy" "Trubuvy" Platform Hollis "Hollis" (12.4, 3.1) Left "Trubuvy. A social network made of small circles you trust. About four people talk at once, and if more join, the chat splits in two. It's a prototype."
    "story-studio" "Story Studio" Tool Juno "Juno" (18.7, -1.2) Down "Story Studio. Write a story once, then film it or play it. Script, shots and game levels share one app, so a change in one shows up in the rest. In development."
};
/// A television with a console for each game you can play from here: where, and which of `GAMES`.
pub const SETS: [(f32, f32, usize); 4] = [(4.6, 3.7, 0), (-15.7, -3.3, 1), (4.8, -4.1, 2), (-17.5, 3.3, 3)];
/// Pictures on each screen, taken in turn.
const FILM: usize = 4;
const FILMS: [[&str; FILM]; SETS.len()] = [["tv00", "tv01", "tv02", "tv03"], ["tv10", "tv11", "tv12", "tv13"], ["tv20", "tv21", "tv22", "tv23"], ["tv30", "tv31", "tv32", "tv33"]];
pub fn ground() -> Ground { town_ground(VENDORS.iter().map(|v| (v.x, v.z))) }

// ---- things the places use too
pub fn lamp_post(m: &mut Mesh, x: f32, z: f32) {
    m.boxes(v3(x, 0.0, z), shapes![
        ASHLAR 0.0 0.0 0.0 0.42 0.24 0.42; DARKWOOD 0.0 0.2 0.0 0.13 2.6 0.13; DARKWOOD 0.0 2.75 0.0 0.5 0.08 0.5;
        GLOW_WARM 0.0 2.83 0.0 0.3 0.38 0.3; DARKWOOD 0.0 3.21 0.0 0.46 0.1 0.46; DARKWOOD 0.0 3.31 0.0 0.22 0.12 0.22;
    ]);
}
pub fn window_at(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32) {
    m.cube(DARKWOOD, x, y - 0.08, z, w + 0.24, h + 0.18, 0.1);
    m.cube(GLOW_WINDOW, x, y, z + 0.03, w, h, 0.1);
    m.cube(DARKWOOD, x, y, z + 0.06, 0.07, h, 0.1);
    m.cube(DARKWOOD, x, y + h / 2.0, z + 0.06, w, 0.07, 0.1);
    m.cube(PLANK, x, y - 0.2, z + 0.14, w + 0.3, 0.12, 0.3);
}
fn door(m: &mut Mesh, x: f32, z: f32, s: Surf) {
    m.cube(s, x, 0.0, z + 0.05, 1.1, 1.95, 0.16);
    m.boxes(v3(x, 0.0, z), shapes![ASHLAR 0.0 0.0 0.0 1.5 2.15 0.16; GLOW_WINDOW 0.0 1.35 0.08 0.5 0.32 0.14; ASHLAR 0.0 0.0 0.4 1.7 0.12 0.7;]);
}
pub fn crate_at(m: &mut Mesh, x: f32, y: f32, z: f32, s: f32, turn: f32) {
    m.boxy(PLANK, x, y, z, s, s, s, turn);
    for k in [0.0, s - 0.1] { m.boxy(DARKWOOD, x, y + k, z, s + 0.05, 0.1, s + 0.05, turn); }
}
pub fn barrel(m: &mut Mesh, x: f32, z: f32, y: f32) {
    m.cyls(v3(x, y, z), shapes![PLANK 0.0 0.0 0.0 0.32 0.38 0.45 8.0; PLANK 0.0 0.45 0.0 0.38 0.32 0.45 8.0; DARKWOOD 0.0 0.4 0.0 0.4 0.4 0.1 8.0; DARKWOOD 0.0 0.86 0.0 0.3 0.3 0.06 8.0;]);
}
/// A rock adrift in the sky, with a few lit houses on it.
pub fn island(m: &mut Mesh, r: &mut Rng, x: f32, y: f32, z: f32, s: f32) {
    m.with(Pose3::at(x, y - s * 0.11, z).then(Pose3::scale(1.5, 1.0, 1.0)), |m| m.cyl(ROOF_BLUE, 0.0, 0.0, 0.0, s * 0.86, s, s * 0.22, 11));
    for _ in 0..9 { // ragged roots of rock
        let k = r.next() - 0.5;
        let len = s * (1.25 - k.abs() * 1.7) * (0.6 + r.next() * 0.5);
        let wide = s * (0.28 + r.next() * 0.2);
        m.cyl(ASHLAR, x + k * s * 2.3, y - len, z + (r.next() - 0.5) * s, 0.02, wide, len, 5);
    }
    for _ in 0..7 {
        let (hx, h) = (x + (r.next() - 0.5) * s * 2.0, 0.8 + r.next() * s * 0.32);
        m.cube(PALE, hx, y, z + 2.0, 1.1 + r.next() * 0.8, h, 1.4);
        m.cyl(ROOF_RED, hx, y + h - 0.05, z + 2.0, 1.2, 0.0, 1.1, 4);
        m.cube(GLOW_WINDOW, hx, y + h * 0.4, z + 2.9, 0.34, 0.4, 0.1);
    }
}
/// A set in a wooden case on a crate, with a console and two pads on the floor before it.
fn television(m: &mut Mesh, x: f32, z: f32, case: Surf) {
    m.cube(case, x, 0.5, z - 0.05, 1.3, 0.94, 0.62);
    // crate, case, knobs; then the console: a low copper drum on a slate slab, with a slot for the game
    m.boxes(v3(x, 0.0, z), shapes![
        PLANK 0.0 0.0 -0.05 1.15 0.42 0.7; DARKWOOD 0.0 0.36 -0.05 1.25 0.08 0.8; DARKWOOD 0.0 0.44 -0.1 1.42 1.06 0.62; DARKWOOD -0.13 0.62 0.24 0.98 0.7 0.06;
        COPPER 0.51 1.22 0.26 0.12 0.1 0.06; COPPER 0.51 1.04 0.26 0.12 0.1 0.06; GLOW_WARM 0.51 0.7 0.26 0.12 0.1 0.06;
        ASHLAR -0.1 0.0 0.62 0.66 0.1 0.4; DARKWOOD 0.1 0.1 0.56 0.18 0.03 0.05; GLOW_TEAL 0.1 0.03 0.82 0.08 0.04 0.02;
    ]);
    m.cyl(COPPER, x - 0.2, 0.1, z + 0.6, 0.17, 0.15, 0.07, 10);
    for s in [-1.0, 1.0] { m.with(Pose3::at(x, 1.48, z - 0.1).then(Pose3::rot_z(s * 0.5)), |m| m.cube(COPPER, 0.0, 0.0, 0.0, 0.04, 0.62, 0.04)); }
    for &(dx, turn) in &[(-0.42, 0.4), (0.42, -0.5)] {
        m.boxy(PALE, x + dx, 0.0, z + 0.95, 0.26, 0.06, 0.13, turn);
        m.boxy(ROOF_RED, x + dx, 0.06, z + 0.95, 0.06, 0.03, 0.06, turn);
    }
}
/// A small hanging board with a picture on it, by its middle.
fn sign(m: &mut Mesh, s: &mut Sprites, name: &'static str, x: f32, y: f32, z: f32, draw: impl FnOnce(&mut Grid)) {
    let uv = s.other(name, || {
        let mut g = Grid::new(28, 22);
        for &(p, q, w, h, c) in &[(0.0, 0.0, 28, 22, 0x4a3123), (1.0, 1.0, 26, 20, 0x8a5f3c), (1.0, 1.0, 26, 1, 0xc08c5a), (3.0, 4.0, 22, 14, 0x26303c)] { g.rect(p, q, w, h, hex(c)); }
        draw(&mut g);
        g
    });
    m.cube(DARKWOOD, x, y - 0.55, z - 0.02, 1.4, 1.1, 0.08);
    m.card(v3(x, y - 0.55, z + 0.05), 1.4, 1.1, uv, [255; 3], 115, v3(0.0, 0.2, 0.98), 0);
}

const OAK: V3 = v3(-16.0, 0.0, -6.4);
/// Where chimney smoke starts.
const CHIMNEYS: [V3; 4] = [v3(-10.9, 6.1, -7.4), v3(6.9, 6.5, -7.0), v3(-26.9, 10.0, -12.4), v3(18.5, 10.0, -12.4)];

/// Everyone who isn't at a stall, in the order they appear in the scene; the vendors follow.
pub const PEOPLE: [(Who, f32, f32, Facing); 7] = [
    (Who::Grant, 3.4, 1.7, Facing::Left), (Who::Pip, -14.2, -2.9, Facing::Down), (Who::Inka, -7.4, -3.2, Facing::Down), (Who::Tock, 7.9, -3.3, Facing::Down),
    (Who::Odile, 16.4, -1.1, Facing::Down), (Who::Bit, -3.2, 3.7, Facing::Right), (Who::Merge, 1.05, 9.8, Facing::Right),
];

/// The scene, and which parts of it change as the story goes on.
pub struct Town { pub scene: Scene, marks: usize, flame: usize, beams: usize, ship: usize, prop: usize, films: usize, big_glow: usize, lamps: usize, boats: usize }

/// Boats at their moorings: where, how long, which way round, colour, masts.
const BOATS: [(f32, f32, f32, f32, u32, usize); 12] = [
    (-4.9, 7.4, 3.5, 0.06, 0xc8503c, 1), (5.1, 7.5, 3.3, 3.05, 0x4f8fa8, 0), (-10.3, 7.7, 4.4, 3.1, 0x3f8a7c, 1), (-15.4, 7.3, 3.2, 3.2, 0xe0a84c, 0), (-19.4, 7.9, 4.6, -0.1, 0xc8503c, 1), (-25.6, 7.6, 4.2, 3.2, 0x4f7ab0, 1),
    (11.4, 7.8, 4.2, -0.08, 0x4f7ab0, 1), (18.9, 3.4, 4.0, 0.25, 0x3f8a7c, 1), (-6.4, 12.2, 3.6, 0.35, 0xe0a84c, 0), (5.4, 12.2, 4.4, 2.8, 0xc8503c, 1), (26.0, -6.4, 9.5, 3.0, 0x8a4a3c, 3), (-3.4, -33.0, 7.0, 0.2, 0xc8503c, 2),
];

pub fn mood(lit: f32) -> Mood {
    Mood {
        sky: linear(0x7f92d8).lerp(linear(0xb7a0d0), lit * 0.7) * (1.7 + lit * 0.5),
        ground: linear(0x5c4a6a) * (1.4 + lit * 0.6),
        sun: linear(0xffc08a).lerp(linear(0xffd09a), lit) * (1.7 + lit * 0.5),
        fog: linear(0x4a4a78).lerp(linear(0xb8664a), lit),
        near: 24.0, far: 150.0, sun_at: v3(-15.0, 16.0, 8.5).unit(), focus: V3::default(), span: (19.0, 14.0), lit,
    }
}

impl Town {
    pub fn build(sprites: &mut Sprites, rich: bool) -> Town {
        let mut sc = Scene::new(mood(0.0));
        sc.solid.v.reserve(100_000); // a little more than the town has corners: growing on the way copies megabytes
        let mut r = Rng(77);
        let m = &mut sc.solid;

        // ---- ground: stone quay standing in the sea
        let slab = |m: &mut Mesh, s: Surf, f: Rect, y: f32| {
            let (w, d, x, z) = (f.x1 - f.x0, f.z1 - f.z0, (f.x0 + f.x1) / 2.0, (f.z0 + f.z1) / 2.0);
            m.cube(ASHLAR, x, SEA_Y - 1.5, z, w, y - SEA_Y + 1.3, d);
            m.cube(s, x, y - 0.2, z, w - 0.5, 0.2, d - 0.5);
            for k in [-1.0, 1.0] {
                m.cube(PALE, x, y - 0.22, z + k * (d / 2.0 - 0.12), w + 0.16, 0.26, 0.4);
                m.cube(PALE, x + k * (w / 2.0 - 0.12), y - 0.22, z, 0.4, 0.26, d + 0.16);
            }
        };
        slab(m, COBBLE, rect(-27.8, 13.8, -9.5, 5.7), 0.0);
        slab(m, COBBLE, rect(-27.8, -19.8, -9.6, -4.6), TERRACE_Y);
        slab(m, PALE, rect(-6.8, 6.8, -15.4, -8.0), TERRACE_Y);
        for &(f, n) in &[(STAIRS, 7), (STEPS, 6)] { for i in 0..n {
            let (d, k) = ((f.z1 - f.z0) / n as f32, i as f32);
            m.cube(PALE, (f.x0 + f.x1) / 2.0, 0.0, f.z1 - d * (k + 0.5), f.x1 - f.x0 + 0.2, (k + 1.0) / n as f32 * TERRACE_Y, d);
        } }
        // the old town climbs behind, in two rows each side of the lamp
        let mut k = 0;
        for row in [0.0, 1.0] { for s in [-1.0, 1.0] {
            slab(m, PALE, rect(s * 20.0 - 13.0, s * 20.0 + 13.0, -20.0, -9.75 - row * 5.0), TERRACE_Y + row * 1.25);
            for i in 0..6 {
                let at = v3(s * (9.0 + row * 1.5 + i as f32 * 4.25), TERRACE_Y + row * 1.25, -10.4 - row * 5.0 - (i % 2) as f32 * 0.35);
                let wide = if i == 0 { 3.5 } else { 4.0 + r.next() * 0.5 };
                house(m, sprites, &mut r, at, wide, if i % 3 == 2 { 3 } else { 2 }, k);
                k += 1;
            }
        } }
        // and a far shore beyond
        for i in 0..14 {
            let (s, k) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2) as f32);
            house(m, sprites, &mut r, v3(s * (8.5 + k * 2.0) - 2.0, k * 0.75 - 1.0, -40.0 - (i % 3) as f32 * 3.0), 3.25, 1 + i % 2, i);
            if i < 4 { m.cyl(tint(GRASS, 0xa8a8a0), s * (15.0 + k * 11.0) - 2.0, -3.0, -47.0 - k * 5.0, 9.0 + k * 6.0, 4.5 + k * 3.0, 6.5 + k * 4.0, 9); }
        }

        for s in [-1.0, 1.0] {
            m.cube(ASHLAR, s * 2.95, 0.0, -6.5, 0.5, TERRACE_Y + 0.5, 3.6);
            m.cube(PALE, s * 2.95, TERRACE_Y + 0.5, -6.5, 0.66, 0.16, 3.8);
            m.cube(ASHLAR, s * 4.95, TERRACE_Y, -8.15, 3.5, 0.55, 0.3);
            m.cube(PALE, s * 4.95, TERRACE_Y + 0.55, -8.15, 3.6, 0.12, 0.44);
        }
        // inlaid compass around the basin
        m.ring(PALE, 0.0, 0.012, 0.0, 2.6, 3.05, 32);
        m.ring(BRICK, 0.0, 0.013, 0.0, 3.05, 3.25, 32);
        for i in 0..8 {
            let (a, odd) = (i as f32 * PI / 4.0, i % 2 == 1);
            let p = |a: f32, r: f32| v3(a.sin() * r, 0.018, a.cos() * r);
            m.tri(if odd { BRICK } else { PALE }, [p(a - 0.13, 3.1), p(a, if odd { 3.7 } else { 4.6 }), p(a + 0.13, 3.1)]);
        }

        // ---- pier and dock
        for &(f, long) in &[(PIER, true), (DOCK, false)] {
            let (w, d, x, z) = (f.x1 - f.x0, f.z1 - f.z0, (f.x0 + f.x1) / 2.0, (f.z0 + f.z1) / 2.0);
            m.cube(PLANK, x, -0.16, z, w, 0.16, d);
            m.cube(DARKWOOD, x, -0.34, z, w - 0.3, 0.2, d - 0.3);
            let n = (if long { d } else { w } / 2.6).ceil() as i32;
            for i in 0..=n { for s in [-0.5, 0.5] {
                let t = i as f32 / n as f32;
                let (px, pz) = if long { (x + s * w, f.z0 + d * t) } else { (f.x0 + w * t, z + s * d) };
                m.cyl(DARKWOOD, px, SEA_Y - 1.0, pz, 0.16, 0.16, 2.75, 6);
                m.cyl(PALE, px, 0.25, pz, 0.18, 0.18, 0.1, 6);
            } }
        }

        // ---- the Great Oak (games)
        let (ox, oz) = (OAK.x, OAK.z);
        m.cyls(OAK, shapes![DARKWOOD 0.0 0.0 0.0 1.7 1.05 1.2 9.0; DARKWOOD 0.0 1.2 0.0 1.05 0.85 3.4 9.0;]);
        for i in 0..6 { let a = i as f32 * 1.05 + 0.3; m.boxy(DARKWOOD, ox + a.cos() * 1.7, 0.0, oz + a.sin() * 1.5, 1.5, 0.35, 0.45, -a); }
        m.boxy(DARKWOOD, ox - 1.4, 3.3, oz, 2.6, 0.4, 0.4, 0.3);
        m.boxy(DARKWOOD, ox + 1.5, 3.6, oz, 2.8, 0.4, 0.4, -0.3);
        // the sqwirls' front door, and a lookout on a deck with a ladder
        m.boxes(OAK, shapes![
            ASHLAR 0.0 0.0 1.32 1.35 1.75 0.3; PLANK 0.0 0.0 1.4 1.0 1.55 0.3; GLOW_WINDOW 0.0 0.95 1.45 0.34 0.34 0.26;
            PLANK 2.2 2.7 0.5 2.2 0.14 1.8; PLASTER 2.3 2.84 0.2 1.4 1.1 1.1; GLOW_WINDOW 2.3 3.15 0.76 0.4 0.4 0.06;
            DARKWOOD 2.8 0.0 1.45 0.08 2.75 0.08; DARKWOOD 3.4 0.0 1.45 0.08 2.75 0.08;
        ]);
        m.gable(ROOF_BLUE, ox + 2.3, 3.94, oz + 0.2, 1.4, 0.7, 1.1, 0.2);
        for i in 0..6 { m.cube(PLANK, ox + 3.1, 0.3 + i as f32 * 0.42, oz + 1.45, 0.6, 0.08, 0.1); }
        let mut crowns = vec![
            Crown { at: v3(ox, 6.1, oz - 0.4), r: 3.0, n: 110, low: 0x4a8560, high: 0xd0cc62, scale: 1.0 },
            Crown { at: v3(ox - 2.3, 5.0, oz), r: 1.7, n: 40, low: 0x4a8560, high: 0xb4c25c, scale: 1.0 },
            Crown { at: v3(ox + 2.8, 5.7, oz - 0.4), r: 1.6, n: 36, low: 0x4a8560, high: 0xd6c25c, scale: 1.0 },
        ];
        for &(x, z, y) in &[(-12.6, -4.6, 0.0), (-5.7, -4.6, 0.0), (5.9, -4.6, 0.0), (12.6, -4.5, 0.0), (-5.6, -9.0, TERRACE_Y), (5.6, -9.0, TERRACE_Y)] {
            m.cube(BRICK, x, y, z, 0.9, 0.5, 0.6);
            crowns.push(Crown { at: v3(x, y + 0.85, z), r: 0.32, n: 6, low: 0x4f8f62, high: 0xb4c25c, scale: 0.55 });
        }

        for (i, &x) in [-28.75, -19.25, -6.9, 6.9, 15.25, 19.5, 24.25].iter().enumerate() { cypress(&mut crowns, x, -10.0, 3.0 + (i % 3) as f32 * 0.4); }
        for &(x, y, z, r) in &[(-26.5, -0.25, 6.0, 0.5), (-12.25, -0.25, 6.0, 0.5), (-7.25, -0.25, 6.0, 0.625), (4.0, -0.25, 6.0, 0.375), (9.75, -0.25, 6.0, 0.625), (-20.25, 1.5, -5.0, 0.5), (-27.0, 1.5, -5.0, 0.5), (-12.0, 2.5, -5.25, 0.625), (-11.75, 1.375, -5.0, 0.5)] { crowns.push(bush(x, y, z, r)); }

        // ---- the Workshop (tools)
        let (wx, wz) = (-9.0, -7.0);
        m.boxes(v3(wx, 0.0, wz), shapes![
            ASHLAR 0.0 0.0 0.0 5.8 0.6 4.0; PLASTER 0.0 0.6 0.0 5.6 2.6 3.8; BRICK -1.9 3.4 -0.4 0.8 2.5 0.8; ASHLAR -1.9 5.9 -0.4 1.0 0.2 1.0; PLASTER 1.1 3.9 1.1 1.3 1.0 1.4;
            PLANK -1.5 0.0 2.5 1.9 0.8 0.7; DARKWOOD -1.5 0.8 2.5 2.1 0.1 0.85; CANVAS -1.9 0.9 2.5 0.5 0.06 0.4; COPPER -1.1 0.9 2.4 0.3 0.3 0.3;
        ]);
        m.gable(ROOF_RED, wx, 3.2, wz, 5.6, 2.0, 3.8, 0.35);
        m.gable(ROOF_RED, wx + 1.1, 4.9, wz + 1.1, 1.3, 0.5, 1.4, 0.2);
        door(m, wx + 0.9, wz + 1.95, PLANK);
        window_at(m, wx - 1.5, 1.15, wz + 1.95, 1.4, 1.1);
        window_at(m, wx + 1.1, 4.1, wz + 1.8, 0.55, 0.55);
        sign(m, sprites, "bench", wx + 0.9, 2.75, wz + 2.12, |g| { // a pencil crossing a reel
            for i in 0..12 { g.rect(8.0 + i as f32, 14.0 - i as f32 * 0.7, 2, 2, hex(0xffc94d)); }
            g.ball(19.0, 13.0, 4.0, 4.0, crate::pixels::flat(0xe6eef2));
            g.rect(18.0, 12.0, 2, 2, hex(0x26303c));
        });

        // ---- the Engine House (infrastructure and AI)
        let (ex, ez) = (9.0, -7.0);
        m.boxes(v3(ex, 0.0, ez), shapes![
            ASHLAR 0.0 0.0 0.0 5.8 3.4 4.0; PALE 0.0 3.4 0.0 6.1 0.3 4.3; COPPER 2.35 3.0 2.25 0.85 0.24 0.24; COPPER 2.0 2.4 2.25 0.85 0.24 0.24;
            GLOW_TEAL 2.48 0.5 2.42 0.32 0.12 0.12; GLOW_TEAL 2.48 0.95 2.42 0.32 0.12 0.12; GLOW_TEAL 2.48 1.4 2.42 0.32 0.12 0.12; GLOW_TEAL 2.48 1.85 2.42 0.32 0.12 0.12;
        ]);
        m.cyls(v3(ex, 0.0, ez), shapes![
            COPPER 0.6 5.5 0.0 0.4 0.3 0.6 8.0; GLOW_TEAL 0.6 6.1 0.0 0.2 0.2 0.3 8.0; COPPER -2.1 3.6 0.0 0.42 0.36 2.6 8.0; DARKWOOD -2.1 6.2 0.0 0.5 0.5 0.25 8.0;
            COPPER 2.65 0.0 2.25 0.13 0.13 3.0 6.0; COPPER 2.3 0.0 2.25 0.13 0.13 2.4 6.0;
        ]);
        m.with(Pose3::at(ex + 0.6, 3.7, ez), |m| m.ball(COPPER, 1.9, 12, 6, PI / 2.0));
        door(m, ex - 0.9, ez + 2.05, COPPER);
        window_at(m, ex - 2.25, 1.2, ez + 2.05, 0.6, 1.0);

        // ---- notice board, cargo, boat
        m.boxes(V3::default(), shapes![ // a mooring mast, and a pole for the lights
            DARKWOOD 15.2 0.0 -2.3 0.16 3.0 0.16; DARKWOOD 19.8 0.0 -2.4 0.12 3.4 0.12;
            DARKWOOD -4.75 0.0 -4.4 0.14 2.0 0.14; DARKWOOD -3.45 0.0 -4.4 0.14 2.0 0.14; PLANK -4.1 0.7 -4.4 1.5 1.05 0.1;
            CANVAS -4.5 1.2 -4.34 0.4 0.42 0.04; CANVAS -4.0 0.85 -4.34 0.44 0.34 0.04; PALE -3.7 1.3 -4.34 0.3 0.32 0.04; GLOW_WINDOW -4.05 1.32 -4.34 0.22 0.26 0.04;
            ASHLAR -25.2 0.0 -3.9 0.36 1.75 1.9; PALE -25.2 1.75 -3.9 0.5 0.14 2.0; ASHLAR -22.0 0.0 -3.9 0.36 1.75 1.9; PALE -22.0 1.75 -3.9 0.5 0.14 2.0;
        ]);
        m.gable(ROOF_RED, -4.1, 1.9, -4.4, 1.4, 0.3, 0.3, 0.12);
        for &(x, y, z, s, t) in &[(14.1, 0.0, -2.25, 0.62, 0.2), (19.5, 0.0, 0.4, 0.66, 0.0), (19.45, 0.66, 0.4, 0.44, -0.3)] { crate_at(m, x, y, z, s, t); }
        for &(x, z) in &[(-8.1, 4.8), (-8.3, 5.2), (14.9, -2.2)] { barrel(m, x, z, 0.0); }

        // ---- the face of the quay: buttresses, drains, weed at the waterline, and bollards with a rope between them
        for &x in &[-27.25, -22.5, -18.0, -13.25, -8.5, -3.0, 3.0, 8.5, 13.25] {
            m.boxes(v3(x, 0.0, 5.8), shapes![ASHLAR 0.0 -2.5 0.0 0.8 2.2 0.4; PALE 0.0 -0.34 0.04 1.0 0.16 0.5;]);
            if x != -3.0 && x < 13.0 { arch(m, sprites, x + 2.5, SEA_Y, 5.73); }
        }
        m.cube(tint(GRASS, 0x6f8f80), -7.0, SEA_Y - 0.4, 5.72, 41.4, 0.56, 0.06);
        for i in 0..16 {
            let p = v3(i as f32 * 2.5 - if i < 11 { 27.0 } else { 24.25 }, 0.34, 5.45); // none in the mouth of the pier
            m.cyls(p, shapes![DARKWOOD 0.0 -0.34 0.0 0.13 0.1 0.42 7.0; PALE 0.0 0.08 0.0 0.16 0.13 0.09 7.0;]);
            if i != 10 && i < 15 { rope(m, p, p + v3(2.5, 0.0, 0.0), 0.2); }
        }
        for (i, &(x, z)) in TUBS.iter().enumerate() { tub(m, sprites, x, z, i); }
        for &(x, y, z) in &[(-5.25, -0.5, 15.5), (6.0, -0.25, 16.5), (-10.25, -0.25, 11.25), (10.5, -0.5, 11.5), (-18.0, -0.25, 11.5), (22.5, 0.0, 2.25), (16.0, -0.5, 6.5), (-29.25, 0.0, 3.5)] { piles(m, x, y, z); }
        for (i, &(x, y, z)) in [(-8.1, 0.9, 4.9), (-7.25, 5.4, -7.0), (11.25, 3.7, -5.0), (19.5, 1.1, 0.5), (-20.5, TERRACE_Y, -5.5)].iter().enumerate() { cat(m, sprites, x, y, z, i); }
        for (i, &(x, z)) in [(-2.25, 2.5), (-1.75, 3.0), (2.5, 2.75), (-14.25, 2.0), (-13.5, 2.25), (-16.25, 2.5), (8.0, 1.0), (-1.25, -3.0), (-20.0, 0.5)].iter().enumerate() { pigeon(m, sprites, x, z, i); }
        for &(x0, x1) in &[(-27.6, STEPS.x0), (STEPS.x1, -19.9)] { rail(m, sprites, x0, x1, TERRACE_Y, -4.7); }
        for &(x, y, z) in &[(-19.0, 4.0, -10.0), (-13.25, 3.25, -5.25), (15.0, 4.25, -10.0), (-23.5, 4.5, -10.0)] { laundry(m, sprites, x, y, z); }

        // ---- tide basin
        m.with(Pose3::at(0.0, 0.25, 0.0).then(Pose3::scale(1.0, 2.2, 1.0)), |m| m.torus(PALE, 1.72, 0.2, 4, 20));
        m.cyls(V3::default(), shapes![ASHLAR 0.0 0.0 0.0 0.34 0.24 1.1 8.0; PALE 0.0 1.1 0.0 0.3 0.75 0.22 10.0;]);
        m.ring(WATER, 0.0, 0.34, 0.0, 0.0, 1.66, 20);
        m.ring(WATER, 0.0, 1.3, 0.0, 0.0, 0.66, 20);

        // ---- the Great Lamp
        let lz = -13.0;
        let ty = TERRACE_Y;
        m.cyls(v3(0.0, ty, lz), shapes![
            ASHLAR 0.0 0.0 0.0 2.5 2.3 0.7 8.0; PALE 0.0 0.7 0.0 1.8 1.25 5.2 8.0; ROOF_BLUE 0.0 2.6 0.0 1.62 1.57 0.35 8.0; ROOF_BLUE 0.0 4.3 0.0 1.43 1.38 0.35 8.0;
            ASHLAR 0.0 5.9 0.0 1.4 1.9 0.4 8.0; COPPER 0.0 8.0 0.0 1.6 0.25 1.3 8.0; COPPER 0.0 9.3 0.0 0.1 0.1 0.8 6.0;
        ]);
        m.boxes(v3(0.0, ty, lz), shapes![PLANK 0.0 0.7 1.6 1.0 1.7 0.3; ASHLAR 0.0 0.5 2.3 1.7 0.2 0.8;]);
        for &(y, r) in &[(3.05, 1.43), (4.72, 1.27)] { shutters(m, sprites, 0.0, ty + y, lz + r, 5, true); }
        for i in 0..8 {
            let (s, c) = (i as f32 * PI / 4.0 + PI / 8.0).sin_cos();
            m.cube(DARKWOOD, s * 1.2, ty + 6.3, lz + c * 1.2, 0.12, 1.7, 0.12);
            m.cube(DARKWOOD, s * 1.75, ty + 6.3, lz + c * 1.75, 0.07, 0.5, 0.07);
        }

        // ---- street lamps with lines of paper lights between them
        for &(x, z) in &POSTS { lamp_post(m, x, z); }
        for &(a, b, n) in &[(POSTS[5], POSTS[6], 12), ((-12.4, -4.6), POSTS[5], 14), (POSTS[6], (12.2, -4.6), 14), ((12.2, -4.6), POSTS[7], 10), (POSTS[7], (19.8, -2.4), 10)] {
            for i in 1..n {
                let t = i as f32 / n as f32;
                let (x, y, z) = (lerp(a.0, b.0, t), 3.1 - (t * PI).sin() * 0.6, lerp(a.1, b.1, t));
                m.cube(DARKWOOD, x, y + 0.12, z, 0.05, 0.1, 0.05);
                m.cube(if i % 3 == 0 { GLOW_TEAL } else { GLOW_WARM }, x, y - 0.06, z, 0.13, 0.18, 0.13);
            }
        }
        // far islands adrift on the horizon
        for &(x, y, z, s) in &[(-52.0, 7.0, -96.0, 6.0), (30.0, 12.0, -112.0, 8.0), (66.0, 5.0, -84.0, 5.0), (-96.0, 13.0, -110.0, 9.0), (-14.0, 15.0, -128.0, 6.0)] { island(m, &mut r, x, y, z, s); }

        // ---- a stall for every project
        let g = ground();
        for (i, v) in VENDORS.iter().enumerate() {
            stall(m, sprites, i, v.slug, v3(v.x, g.height(v.x, v.z), v.z), v.kind as usize);
        }
        for (i, &(x, z, _)) in SETS.iter().enumerate() {
            television(m, x, z, [ROOF_RED, PLANK, ROOF_BLUE, CANVAS][i]);
            if z < 0.0 { awning(m, sprites, v3(x, 0.0, z - 0.3), 4); } // the one by the water would hide what's behind it
        }
        leaves(m, sprites, &mut r, &crowns);

        // ---- things that move
        for (gx, gy, rad, speed) in [(ex + 1.05, 2.2, 0.85f32, 0.5), (ex + 2.0, 3.15, 0.45, -0.95)] {
            let part = sc.part(Pose3::at(gx, gy, ez + 2.2), |m| {
                let n = (rad * 11.0).round() as usize;
                let spoke = |m: &mut Mesh, a: f32, s: Surf, y: f32, w: f32, h: f32, d: f32| m.with(Pose3::rot_z(a), |m| m.with(Pose3::at(0.0, 0.0, 0.0), |m| m.cube(s, 0.0, y, 0.0, w, h, d)));
                m.with(Pose3::rot_x(PI / 2.0), |m| { m.cyl(COPPER, 0.0, -0.1, 0.0, rad, rad, 0.2, 16); m.cyl(DARKWOOD, 0.0, -0.15, 0.0, rad * 0.3, rad * 0.3, 0.3, 8); });
                for i in 0..n { spoke(m, i as f32 / n as f32 * TAU, COPPER, rad - 0.05, 0.22, 0.24, 0.2); }
                for i in 0..4 { spoke(m, i as f32 * PI / 4.0, DARKWOOD, -rad * 0.85, 0.1, rad * 1.7, 0.24); }
            });
            sc.spins.push(Spin { part: part as u8, axis: Axis::Z, speed });
        }
        let mut boats = 0;
        for (i, &(_, _, long, _, hull, masts)) in BOATS.iter().enumerate() {
            let p = sc.part(Pose3::ID, |m| boat(m, tint(CANVAS, hull), long, masts));
            if i == 0 { boats = p; }
        }
        // airship at the dock (platforms)
        let ship = sc.part(Pose3::at(17.2, 0.9, -4.6), |m| {
            m.with(Pose3::at(0.0, 3.1, 0.0).then(Pose3::scale(3.6, 1.35, 1.35)), |m| m.with(Pose3::rot_z(PI / 2.0), |m| m.ball(CANVAS, 1.0, 16, 12, PI)));
            for x in [-2.0f32, 0.0, 2.0] {
                let rr = 1.38 * (1.0 - (x / 3.6).powi(2)).sqrt() + 0.03;
                m.with(Pose3::at(x + 0.07, 3.1, 0.0).then(Pose3::rot_z(PI / 2.0)), |m| m.cyl(ROOF_BLUE, 0.0, 0.0, 0.0, rr, rr, 0.14, 16));
            }
            for a in 0..4 { m.with(Pose3::at(0.0, 3.1, 0.0).then(Pose3::rot_x(a as f32 * PI / 2.0)), |m| m.cube(ROOF_RED, 3.2, 0.35, 0.0, 1.1, 1.3, 0.1)); }
            m.boxes(V3::default(), shapes![
                PLANK -0.2 0.2 0.0 3.4 0.7 1.1; DARKWOOD -0.2 0.86 0.0 3.6 0.12 1.25; PLANK -2.1 0.45 0.0 0.6 0.45 0.8; GLOW_WARM -2.5 0.55 0.0 0.2 0.25 0.2;
                DARKWOOD -1.4 0.9 -0.5 0.07 1.1 0.07; DARKWOOD -1.4 0.9 0.5 0.07 1.1 0.07; DARKWOOD 1.0 0.9 -0.5 0.07 1.1 0.07; DARKWOOD 1.0 0.9 0.5 0.07 1.1 0.07;
                GLOW_WINDOW -1.1 0.42 0.53 0.32 0.28 0.08; GLOW_WINDOW -0.3 0.42 0.53 0.32 0.28 0.08; GLOW_WINDOW 0.5 0.42 0.53 0.32 0.28 0.08;
            ]);
        });
        let prop = sc.part(Pose3::ID, |m| { m.cube(DARKWOOD, 0.0, -0.8, 0.0, 0.1, 1.6, 0.2); m.cube(DARKWOOD, 0.0, -0.1, 0.0, 0.1, 0.2, 1.6); });
        let flame_at = v3(0.0, ty + 7.1, lz);
        let flame = sc.part(Pose3 { at: flame_at, ..Pose3::ID }, |m| m.gem(GLOW_WARM, 0.72));
        sc.spins.push(Spin { part: flame as u8, axis: Axis::Y, speed: 0.7 });
        // one small lamp on the terrace wall for each project's place, lit once you've been
        let mut films = 0;
        for (n, &(x, z, i)) in SETS.iter().enumerate() { for f in 0..FILM {
            let uv = sprites.other(FILMS[n][f], || crate::pics::draw(GAMES[i].0, f as f32 * 0.55 + 0.2));
            let p = sc.part(Pose3::ID, |m| m.card(v3(x - 0.13, 0.68, z + 0.28), 0.9, 0.58, uv, [255; 3], 210, v3(0.0, 0.2, 0.98), 0));
            if n + f == 0 { films = p; }
        } }
        let mut marks = 0;
        let half = VENDORS.len().div_ceil(2);
        for i in 0..VENDORS.len() {
            let x = if i < half { -1.0 } else { 1.0 } * (3.5 + (i % half) as f32 * 0.5);
            sc.solid.cube(DARKWOOD, x, ty + 0.67, -8.15, 0.3, 0.08, 0.3);
            let p = sc.part(Pose3::ID, |m| m.cube(paint(0x2b3a46), x, ty + 0.75, -8.15, 0.2, 0.28, 0.2));
            if i == 0 { marks = p; }
        }
        // sweeping beams, visible only once lit
        let beams = sc.part(Pose3 { at: flame_at, ..Pose3::ID }, |_| {});
        sc.spins.push(Spin { part: beams as u8, axis: Axis::Y, speed: 0.32 });
        for s in [-1.0, 1.0] { for i in 0..18 {
            let p = |i: usize| { let (a, c) = (i as f32 / 18.0 * TAU).sin_cos(); v3(34.0 * s, a * 3.2, c * 3.2) };
            sc.soft.corners([p(i), p(i + 1), V3::default(), V3::default()], [0.0, 1.0, 1.0, 0.0], [255, 207, 133, 14], [3, beams as u8, 0, 0], v3(0.0, 1.0, 0.0));
        } }

        // ---- light
        for &(x, z) in &POSTS { sc.glows.push(Glow { at: v3(x, 3.0, z), size: 2.6, rgb: 0xff9d45, strength: 0.42 }); }
        let big_glow = sc.glows.len();
        sc.glows.push(Glow { at: flame_at, size: 13.0, rgb: 0xffb75e, strength: 0.0 });
        let warm = linear(0xffa04d);
        let mut lamp = |x: f32, y: f32, z: f32, color: V3, power: f32, reach: f32| sc.lights.push(Light { at: v3(x, y, z), color, power, reach });
        lamp(-3.3, 2.7, -3.6, warm, 16.0, 9.0);
        lamp(3.3, 2.7, -3.6, warm, 16.0, 9.0);
        if rich {
            lamp(-13.0, 2.6, 0.5, warm, 18.0, 11.0);
            lamp(10.5, 2.6, 0.5, warm, 18.0, 11.0);
            lamp(0.0, 2.6, 5.2, warm, 18.0, 9.0);
        }
        lamp(0.0, ty + 5.4, -8.6, linear(0xffb868), 0.0, 34.0);
        let lamps = sc.lights.len() - 1;

        // ---- people
        for (who, x, z, f) in PEOPLE.into_iter().chain(VENDORS.iter().map(|v| (v.who, v.x, v.z, v.facing))) { sc.actor(Actor::new(who, v3(x, g.height(x, z), z), f)); }
        sc.monsters.push(Monster::creep(sprites, v3(0.0, ty - 0.1, -10.0), 0.78));
        let mut t = Town { scene: sc, marks, flame, beams, ship, prop, films, big_glow, lamps, boats };
        t.set_lit(0.0);
        t
    }
    pub fn set_marks(&mut self, n: usize) {
        for i in 0..VENDORS.len() { self.scene.parts[self.marks + i].tint = (i < n).then(|| linear(0xffb347) * 2.1); }
    }
    pub fn set_lit(&mut self, v: f32) {
        let s = &mut self.scene;
        s.mood = Mood { focus: s.mood.focus, ..mood(v) };
        s.lights[self.lamps].power = v * 22.0;
        s.glows[self.big_glow].strength = v * 0.6;
        s.parts[self.beams].shown = v > 0.0;
    }
    pub fn update(&mut self, dt: f32) {
        let s = &mut self.scene;
        s.update(dt);
        for a in &mut s.actors { a.update(dt, false); }
        let (t, lit) = (s.time, s.mood.lit);
        for i in 0..SETS.len() * FILM { s.parts[self.films + i].shown = i % FILM == (t / 0.55 + (i / FILM) as f32 * 0.4) as usize % FILM; }
        for (i, &(x, z, _, turn, ..)) in BOATS.iter().enumerate() {
            let k = t + i as f32 * 1.7;
            s.parts[self.boats + i].at = Pose3::at(x, SEA_Y + (k * 1.1).sin() * 0.05, z).then(Pose3::rot_y(turn)).then(Pose3::rot_z((k * 0.8).sin() * 0.02));
        }
        let ship = Pose3::at(17.2, 0.9 + (t * 0.7).sin() * 0.12, -4.6).then(Pose3::rot_z((t * 0.5).sin() * 0.015));
        s.parts[self.ship].at = ship;
        s.parts[self.prop].at = ship.then(Pose3::at(1.75, 0.55, 0.0)).then(Pose3::rot_x(t * 5.0));
        s.parts[self.flame].tint = Some(linear(0x23384a).lerp(linear(0xffc56a) * ((t * 7.0).sin() * 0.12 + 2.2), lit));
        for i in 0..self.lamps { s.lights[i].power = if i < 2 { 15.0 } else { 7.0 } * (0.94 + (t * 5.0 + i as f32 * 2.1).sin() * 0.06); }
    }
    /// Smoke, drifting motes and paper lanterns, drawn afresh each frame.
    pub fn air(soft: &mut Mesh, right: V3, up: V3, t: f32, lit: f32) {
        let die = |i: usize, k: u32| Rng(i as u32 * 7919 + k).next();
        for i in 0..28 {
            let k = (die(i, 1) + t * 0.13).fract();
            billboard(soft, CHIMNEYS[i % 4] + v3(k * 1.6 + (k * 9.0).sin() * 0.15, k * 3.6, 0.0), right, up, k * 0.35 + 0.16, k * 0.35 + 0.16, 0xb9b4c4, (1.0 - k) * 0.28, 0.0, 5);
        }
        // the basin's water, falling from the bowl
        for i in 0..26 {
            let (k, (s, c)) = ((die(i, 8) + t * 0.8).fract(), (i as f32 * 2.4).sin_cos());
            billboard(soft, v3(s * (0.55 + k * 0.8), 1.36 + k * 0.3 - k * k * 1.3, c * (0.55 + k * 0.8)), right, up, 0.05, 0.16, 0x8fe0dc, 0.55, 0.8, 6);
        }
        // gulls on the evening wind: two wings each
        for i in 0..9 {
            let (a, b, c) = (die(i, 9), die(i, 10), die(i, 11));
            let w = t * (0.22 + a * 0.14) * if b < 0.5 { 1.0 } else { -1.0 } + c * TAU;
            let at = v3(c * 60.0 - 30.0 + w.cos() * (4.0 + a * 5.0), 6.5 + b * 4.0 + (w * 3.0).sin() * 0.4, -19.0 - a * 12.0 + w.sin() * 5.0);
            let flap = (t * 6.5 + i as f32 * 2.0).sin() * (w * 2.0 + b * 9.0).sin().max(0.15) * 0.3;
            for s in [-1.0, 1.0] {
                let (mid, tip) = (at + right * (s * 0.24) + up * (0.1 + flap * 0.4), at + right * (s * 0.55) + up * flap);
                for (p, q) in [(at, mid), (mid, tip)] { soft.corners([p - up * 0.05, q - up * 0.03, q + up * 0.03, p + up * 0.05], [0.0; 4], [226, 222, 230, 240], [5, 0, 0, 0], up); }
            }
        }
        for i in 0..90 {
            let (a, b, c) = (die(i, 2), die(i, 3), die(i, 4));
            let rise = (b * 7.0 + t * (c * 0.18 + 0.08)) % 7.0;
            let at = v3(a * 40.0 - 23.0 + (t * 0.4 + b * 20.0).sin() * 0.8, rise, c * 19.0 - 13.0);
            billboard(soft, at, right, up, 0.07, 0.07, if b < 0.5 { 0x7fe8d8 } else { 0xffc56a }, (rise / 7.0 * PI).sin(), 1.4, 6);
        }
        // let go over the water, once there is something to celebrate
        if lit > 0.0 { for i in 0..70 {
            let (a, b, c) = (die(i, 5), die(i, 6), die(i, 7));
            let climb = (b + t * (c * 0.012 + 0.012)).fract();
            let k = lit * (climb / 0.08).min(1.0) * ((1.0 - climb) / 0.2).min(1.0);
            billboard(soft, v3(a * 90.0 - 45.0 + (t * 0.3 + b * 30.0).sin(), climb * 34.0 - 1.0, c * -50.0 - 18.0), right, up, 0.55, 0.75, 0xffa052, k, 1.0, 4);
        } }
    }
}
