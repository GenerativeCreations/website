//! What fills the town out: houses, market stalls, boats and the small painted cards on them.
use crate::map::{CART, CART_AHEAD};
use crate::math::*;
use crate::mesh::*;
use crate::pixels::*;
use crate::scene::{Crown, Sprites};
use std::f32::consts::PI;

// ---- painted cards
/// One colour for each pixel; `None` leaves a hole.
fn art(w: i32, h: i32, f: &mut dyn FnMut(i32, i32) -> Option<Rgb>) -> Grid {
    let mut g = Grid::new(w, h);
    for y in 0..h { for x in 0..w { if let Some(c) = f(x, y) { g.put(x, y, c); } } }
    g
}
/// How far a pixel is from the middle of an opening with a round top of radius `r`.
fn arched(x: i32, y: i32, r: f32) -> f32 {
    let (dx, dy) = ((x as f32 - 13.5).abs(), r - y as f32 - 0.5);
    if dy > 0.0 { dx.hypot(dy) } else { dx }
}
const STONE: u32 = 0xc4b292;
/// A window in a stone frame with its shutters open. The panes are holes, so the light comes from behind.
fn window(k: usize) -> Grid {
    let (shutter, bloom) = [(0x3f7a5a, 0xf0708a), (0x3f7a5a, 0), (0x3f6f94, 0xffc04d), (0x3f6f94, 0), (0xa84c42, 0xf4e6ee), (0x6b4a33, 0xb583e0)][k];
    let (stone, wood, green, mut r) = (ramp(STONE), ramp(shutter), ramp(0x6a9a4e), Rng(bloom));
    art(28, 29, &mut |x, y| {
        let (dx, k2) = ((x as f32 - 13.5).abs(), r.next());
        let edge = if k % 3 != 1 { arched(x, y, 7.0) } else { dx.max(7.0 - y as f32) };
        if bloom > 0 && dx < 9.0 && y > 17 && y < 28 {
            if y > 23 { return Some(hex(if y == 24 { 0xa06a44 } else { 0x6b422c })); }
            if k2 < 0.8 { return Some(if k2 < 0.2 { hex(bloom) } else { green[(k2 * 5.0) as usize] }); }
        }
        if y > 20 { return (y < 23 && dx < 9.0).then_some(stone[if y == 21 { 4 } else { 1 }]); }
        if edge < 5.0 { (dx < 1.0 || y == 12).then_some(wood[0]) }
        else if edge < 7.0 { Some(stone[if edge < 5.8 { 1 } else { 3 }]) }
        else { (dx < 13.0 && dx > 7.0 && y > 5).then(|| wood[if dx > 12.0 || y == 6 { 3 } else { 2 - (y as usize & 1) }]) }
    })
}
/// A door of planks under a fanlight.
fn doorway(k: usize) -> Grid {
    let (stone, wood) = (ramp(STONE), ramp([0x3f7a5a, 0x8a4a34, 0x3f6f94][k]));
    art(28, 44, &mut |x, y| {
        let edge = arched(x, y, 13.5);
        let bar = ((13.5 - y as f32).atan2(x as f32 - 13.5) * 2.2 + 0.2).fract() < 0.2;
        if edge > 13.0 { None }
        else if edge > 10.0 { Some(stone[if if y < 14 { bar } else { y % 6 == 0 } { 1 } else { 3 }]) }
        else if y < 13 { (edge > 9.0 || bar).then_some(wood[0]) }
        else if y < 15 || (x == 18 && y > 28 && y < 32) { Some(stone[2]) }
        else { Some(wood[[0, 3, 2, 2][x as usize % 4]]) }
    })
}
/// Something good in a basket.
fn basket(k: usize) -> Grid {
    let (a, b) = [(0xe8823c, 0xf2b04a), (0x7fa84c, 0xb0c860), (0x8fb4c8, 0x5f86a8), (0xd0a060, 0xe8c48a), (0xc8443c, 0xe06a4a), (0xc890e0, 0xf4b8cc)][k];
    let mut g = Grid::new(22, 16);
    for i in 0..9 { g.ball(4.6 + (i % 5) as f32 * 3.2 + (i / 5) as f32 * 1.6, 7.6 - (i / 5) as f32 * 2.6, 2.5, 2.5, ramp(if i % 2 == 0 { a } else { b })); }
    for y in 7..15 { for x in 2..20 { g.put(x, y, hex(if y == 7 { 0xc89a5e } else if (x / 2 + y) % 2 == 0 { 0x9a6a3e } else { 0x6e4629 })); } }
    g.outline()
}
fn rug(k: usize) -> Grid {
    let (main, trim) = [(0x9c3c3c, 0xe0b060), (0x2f5f7c, 0xd8c8a0), (0x6a4a7c, 0xd89a6a)][k];
    let (main, trim) = (ramp(main), ramp(trim));
    art(48, 30, &mut |x, y| {
        let (dx, dy) = ((x * 2 - 47).abs() / 2, (y * 2 - 29).abs() / 2);
        let k = (dx + dy * 2) % 12;
        if dx == 23 && y % 2 == 1 { None } else { Some(if dx > 20 || dy > 12 { trim[2] } else if dx == 20 || dy == 12 { main[0] } else if k < 2 { trim[3] } else if k < 4 { main[1] } else { main[2] }) }
    })
}
/// Awning cloth in the colour of what's sold under it: 28 rows of slope, then a scalloped edge. The last is for televisions.
const CLOTH: [u32; 5] = [0x3b9cc8, 0xe0607c, 0xeca02c, 0x8d72d8, 0x3f9a6c];
fn stripes(k: usize) -> Grid {
    let (main, pale) = (ramp(CLOTH[k]), ramp(0xf0dfbc));
    art(49, 36, &mut |x, y| {
        let (c, k) = (if x / 7 % 2 == 0 { main } else { pale }, x % 7);
        if y > 27 { return (y < 36 - (k - 3).abs()).then(|| c[if y == 28 { 0 } else if y < 31 { 1 } else { 2 }]); }
        Some(c[if k == 6 { 1 } else if y > 24 || y < 2 || (k == 2 && y > 14) { 3 } else if y > 7 && y < 11 { 1 } else { 2 }])
    })
}
/// Ironwork with crossed bars.
fn railing() -> Grid {
    art(40, 18, &mut |x, y| (y < 2 || y == 15 || x < 2 || (y < 15 && ((x + y) % 8 == 0 || (x - y + 40) % 8 == 0))).then_some(hex(if y == 0 { 0x8a8f9c } else { 0x2c3242 })))
}
/// An arch of cut stone with the dark behind it, and water at its foot.
fn archway() -> Grid {
    let stone = ramp(0xb3a68e);
    art(46, 24, &mut |x, y| {
        let (dx, dy) = (x as f32 - 22.5, 23.5 - y as f32);
        let (d, joint) = (dx.hypot(dy), (dy.atan2(dx) * 4.2 + 0.4).fract() < 0.13);
        if d > 22.5 { None } else if d > 17.0 { Some(stone[if joint || d < 18.0 { 1 } else if d > 21.5 { 4 } else { 3 }]) }
        else { Some(mix(hex(0x0b1420), hex(0x2a6a72), (y as f32 / 24.0).powi(3))) }
    })
}
/// The week's washing.
fn washing() -> Grid {
    let mut g = Grid::new(64, 25);
    for x in 0..64 { g.put(x, 3 - ((x - 32) * (x - 32)) / 340, hex(0x2c2632)); }
    for &(x, w, h, c) in &[(3, 13, 17, 0xe9dfc8), (21, 10, 13, 0x5f9ab8), (18, 16, 5, 0x5f9ab8), (37, 4, 16, 0xa84c42), (43, 4, 16, 0xa84c42), (37, 10, 5, 0xa84c42), (51, 10, 11, 0xe0a95a)] { g.slab(x as f32, 3.0, w, h, ramp(c)); }
    g
}
/// A little animal from rows of letters: `#` is its coat, lighter toward the top, and `o` an eye.
fn creature(rows: &str, coat: u32) -> Grid {
    let (rows, coat): (Vec<_>, _) = (rows.split('/').collect(), ramp(coat));
    let mut g = Grid::new(16, rows.len() as i32 + 2);
    for (y, row) in rows.iter().enumerate() { for (x, c) in row.bytes().enumerate() { if c != b' ' { g.put(x as i32 + 1, y as i32 + 1, if c == b'o' { hex(0xf4e27a) } else { coat[3 - y * 3 / rows.len()] }); } } }
    g.outline()
}
const CAT: &str = " #   #/ ## ##/ #####/ #o#o#/ #####/  ###/ #####/ ######/ #######   ##/ ## ####    ##/ ## ####    ##/ ## #####  ##/ ## ########";
const BIRD: &str = "  ##/ #o##/#####/  ######/  #######/   #####/    # #";

// Each card's number on the list, and its size in pixels.
const DOOR: usize = 6;
const BASKET: usize = 9;
const RUG: usize = 15;
const AWNING: usize = 18;
const RAIL: usize = 23;
const ARCH: usize = 24;
const WASH: usize = 25;
const PETS: usize = 26;
/// Where a card is on the sheet. It's painted the first time it's needed.
fn card(s: &mut Sprites, k: usize) -> [f32; 4] {
    s.other(&"ABCDEFGHIJKLMNOPQRSTUVWXYZabc"[k..k + 1], || match k {
        0..DOOR => window(k), DOOR..BASKET => doorway(k - DOOR), BASKET..RUG => basket(k - BASKET), RUG..AWNING => rug(k - RUG), AWNING..RAIL => stripes(k - AWNING),
        RAIL => railing(), ARCH => archway(), WASH => washing(), PETS => creature(CAT, 0xd98c4a), 27 => creature(CAT, 0x6f7488), _ => creature(BIRD, 0x9aa3b8),
    })
}
const FRONT: V3 = v3(0.0, 0.25, 0.97);
/// A painted card facing the viewer, by the middle of its foot.
fn pin(m: &mut Mesh, s: &mut Sprites, k: usize, at: V3, w: f32, h: f32, sway: u8) { let uv = card(s, k); m.card(at, w, h, uv, [255; 3], 40, FRONT, sway); }
/// A plain panel facing the viewer.
fn panel(m: &mut Mesh, s: Surf, x: f32, y: f32, z: f32, w: f32, h: f32) { m.quad(s, [v3(x - w / 2.0, y, z), v3(x + w / 2.0, y, z), v3(x + w / 2.0, y + h, z), v3(x - w / 2.0, y + h, z)]); }
/// A rope that sags by `drop`.
pub fn rope(m: &mut Mesh, a: V3, b: V3, drop: f32) {
    let p = |i: i32, up: f32| { let t = i as f32 / 8.0; a.lerp(b, t) + v3(0.0, up - t * (1.0 - t) * 4.0 * drop, 0.0) };
    for i in 0..8 { m.quad(paint(0x3a2f35), [p(i, 0.0), p(i + 1, 0.0), p(i + 1, 0.045), p(i, 0.045)]); }
}

pub fn shutters(m: &mut Mesh, s: &mut Sprites, x: f32, y: f32, z: f32, k: usize, lit: bool) {
    panel(m, if lit { GLOW_WINDOW } else { paint(0x22304a) }, x, y + 0.35, z + 0.02, 0.56, 0.95);
    pin(m, s, k % DOOR, v3(x, y, z + 0.06), 1.4, 1.45, 0);
}
pub fn arch(m: &mut Mesh, s: &mut Sprites, x: f32, y: f32, z: f32) { pin(m, s, ARCH, v3(x, y, z), 2.2, 1.15, 0); }
pub fn rail(m: &mut Mesh, s: &mut Sprites, x0: f32, x1: f32, y: f32, z: f32) {
    let n = ((x1 - x0) / 2.0).ceil();
    let w = (x1 - x0) / n;
    for i in 0..n as i32 { pin(m, s, RAIL, v3(x0 + (i as f32 + 0.5) * w, y, z), w, 0.9, 0); }
}
pub fn laundry(m: &mut Mesh, s: &mut Sprites, x: f32, y: f32, z: f32) {
    pin(m, s, WASH, v3(x, y, z), 3.2, 1.25, 90);
    let n = m.v.len();
    for i in [2, 4, 5] { m.v[n - i].extra[3] = 0; } // pegged at the top, loose at the foot
}
pub fn goods(m: &mut Mesh, s: &mut Sprites, x: f32, y: f32, z: f32, k: usize, size: f32) { pin(m, s, BASKET + k % 6, v3(x, y - 0.03, z), 1.1 * size, 0.8 * size, 0); }
/// Cats, and the birds they pretend not to watch.
pub fn cat(m: &mut Mesh, s: &mut Sprites, x: f32, y: f32, z: f32, k: usize) { pin(m, s, PETS + k % 2, v3(x, y - 0.04, z), 0.8, 0.75, 0); }
pub fn pigeon(m: &mut Mesh, s: &mut Sprites, x: f32, z: f32, k: usize) { pin(m, s, PETS + 2, v3(x, -0.04, z), if k % 2 == 0 { 0.8 } else { -0.8 }, 0.45, 1 + (k % 6) as u8 * 40); }

// ---- buildings
const WALLS: [Surf; 8] = [tint(PALE, 0xffdc9c), tint(CANVAS, 0x86bcb4), tint(PALE, 0xffb49a), PLASTER, tint(CANVAS, 0xe88a68), tint(PALE, 0xfff4dc), tint(BRICK, 0xffe8d8), tint(CANVAS, 0x9ab4dc)];
const ROOFS: [Surf; 3] = [tint(ROOF_RED, 0xffc09a), ROOF_BLUE, ROOF_RED];
const STOREY: f32 = 2.1;
/// A town house by the middle of its front step: stone foot, rows of windows, tiled roof. `k` picks its looks.
pub fn house(m: &mut Mesh, s: &mut Sprites, r: &mut Rng, V3 { x, y, z }: V3, w: f32, floors: usize, k: usize) {
    let (d, high) = (3.4, floors as f32 * STOREY + 0.35);
    let back = z - d / 2.0;
    m.cube(ASHLAR, x, y - 0.1, back, w + 0.2, 0.75, d + 0.2);
    m.cube(WALLS[k * 3 % 8], x, y + 0.6, back, w, high - 0.6, d);
    for f in 1..=floors { m.cube(PALE, x, y + f as f32 * STOREY + 0.22, back, w + 0.24, 0.13, d + 0.24); }
    let n = (w * 1.8) as i32; // beam ends under the eaves
    for i in 0..n { m.cube(DARKWOOD, x + ((i as f32 + 0.5) / n as f32 - 0.5) * w, y + high - 0.28, z + 0.16, 0.12, 0.22, 0.34); }
    let (rise, roof) = (1.25 + r.next() * 0.5, ROOFS[(k * 2 + k / 5) % 3]);
    match k % 3 {
        0 => m.hip(roof, x, y + high, back, w / 2.0 + 0.5, d / 2.0 + 0.5, w / 2.0 - 1.0, rise),
        1 => m.gable(roof, x, y + high, back, w, rise + 0.2, d, 0.45),
        _ => m.with(Pose3::at(x, y + high, back).then(Pose3::rot_y(PI / 2.0)), |m| m.gable(roof, 0.0, 0.0, 0.0, d, w * 0.5, w, 0.4)),
    }
    let side = x + w * if k % 2 == 0 { 0.3 } else { -0.3 };
    m.cube(BRICK, side, y + high, back - 0.3, 0.55, rise + 0.75, 0.55);
    m.cube(PALE, side, y + high + rise + 0.75, back - 0.3, 0.7, 0.12, 0.7);
    // windows, a door, and a balcony for some
    let n = ((w - 0.3) / 1.45) as usize;
    for f in 0..floors { for i in 0..n {
        let (x, y) = (x + ((i as f32 + 0.5) / n as f32 - 0.5) * (w - 0.2), y + f as f32 * STOREY);
        if f + i == k % n && f == 0 {
            panel(m, GLOW_WINDOW, x, y + 1.4, z + 0.13, 0.9, 0.6);
            pin(m, s, DOOR + k % 3, v3(x, y - 0.1, z + 0.17), 1.4, 2.2, 0);
            m.cube(PALE, x, y - 0.1, z + 0.4, 1.6, 0.14, 0.7);
        } else { shutters(m, s, x, y + 0.72, z, k + f, r.next() < 0.6); }
    } }
    if floors > 1 && k % 4 == 1 {
        m.cube(PALE, x, y + STOREY + 0.2, z + 0.45, w - 0.5, 0.16, 0.9);
        rail(m, s, x - w / 2.0 + 0.3, x + w / 2.0 - 0.3, y + STOREY + 0.36, z + 0.86);
    }
}

// ---- boats
/// A boat around its own origin on the waterline, bow to the right. Drawn four units long, then scaled.
pub fn boat(m: &mut Mesh, hull: Surf, long: f32, masts: usize) {
    let k = long / 4.0;
    m.with(Pose3::scale(k, k, k), |m| {
        // rib `i` of six from stern to bow, `t` of the way up, on side `s`
        let side = |i: usize, s: f32, t: f32| {
            let x = i as f32 * 0.2 - 0.5;
            v3(x * (3.6 + t * 0.4), lerp(-0.35, 0.56 + x * x * 1.6, t), s * (0.79 - (x + 0.12).powi(2) * 2.0) * (0.6 + t * 0.4))
        };
        for i in 0..5 {
            for s in [-1.0, 1.0] { for (skin, lo, hi) in [(hull, 0.0, 0.62), (CANVAS, 0.62, 0.78), (hull, 0.78, 1.0), (PALE, 1.0, 1.1)] {
                m.quad(skin, [side(i, s, lo), side(i + 1, s, lo), side(i + 1, s, hi), side(i, s, hi)]);
            } }
            let deck = |i, s| V3 { y: 0.36, ..side(i, s, 1.0) };
            m.quad(PLANK, [deck(i, 1.0), deck(i + 1, 1.0), deck(i + 1, -1.0), deck(i, -1.0)]);
        }
        for x in [0, 5] { m.quad(hull, [side(x, -1.0, 0.0), side(x, 1.0, 0.0), side(x, 1.0, 1.0), side(x, -1.0, 1.0)]); }
        if masts == 0 { // a rowing boat
            m.boxes(V3::default(), shapes![DARKWOOD -0.88 0.48 0.0 0.26 0.07 1.3; DARKWOOD 0.48 0.48 0.0 0.26 0.07 1.3; PALE 0.1 0.72 -0.3 3.0 0.06 0.08; PALE 0.2 0.72 0.2 3.0 0.06 0.08;]);
            return;
        }
        // a cabin aft, a crate and a lantern; then the masts with their sails rolled up
        m.boxes(V3::default(), shapes![
            CANVAS -1.2 0.36 0.0 0.96 0.9 0.9; ROOF_BLUE -1.2 1.26 0.0 1.2 0.12 1.1; GLOW_WINDOW -1.44 0.72 0.43 0.26 0.26 0.08; GLOW_WINDOW -0.96 0.72 0.43 0.26 0.26 0.08;
            PLANK 0.96 0.36 0.0 0.34 0.34 0.34; GLOW_WARM 1.72 0.9 0.0 0.15 0.2 0.15;
        ]);
        for i in 0..masts {
            let x = 0.32 + if masts > 1 { 0.96 - i as f32 * 1.08 } else { 0.0 };
            m.boxes(v3(x, 0.36, 0.0), shapes![DARKWOOD 0.0 0.0 0.0 0.1 2.5 0.1; CANVAS -0.3 0.85 0.07 1.5 0.16 0.16; ROOF_RED -0.24 2.3 0.0 0.45 0.2 0.03;]);
            for e in [-1.84, 1.84] { rope(m, v3(x, 2.76, 0.0), v3(e, 0.8, 0.0), 0.16); }
        }
    });
}
/// Three piles lashed together to moor against, with a lantern.
pub fn piles(m: &mut Mesh, x: f32, y: f32, z: f32) {
    m.cyls(v3(x, y, z), shapes![
        DARKWOOD -0.24 -3.0 0.0 0.2 0.17 3.0 7.0; DARKWOOD 0.22 -3.0 0.1 0.2 0.17 3.35 7.0; DARKWOOD 0.0 -3.0 -0.25 0.2 0.17 3.15 7.0;
        PALE -0.24 0.0 0.0 0.2 0.15 0.1 7.0; PALE 0.22 0.35 0.1 0.2 0.15 0.1 7.0; PALE 0.0 0.15 -0.25 0.2 0.15 0.1 7.0; CANVAS 0.0 -0.45 0.0 0.46 0.46 0.16 8.0;
    ]);
    m.boxes(v3(x, y, z), shapes![DARKWOOD -0.24 0.1 0.0 0.3 0.06 0.3; GLOW_WARM -0.24 0.16 0.0 0.2 0.28 0.2; DARKWOOD -0.24 0.44 0.0 0.28 0.08 0.28;]);
}

// ---- the market
/// Cloth on two poles, over someone at (x, z). `k` is a place in CLOTH.
pub fn awning(m: &mut Mesh, s: &mut Sprites, V3 { x, y, z }: V3, k: usize) {
    let [l, t, r, b] = card(s, AWNING + k);
    let fold = lerp(t, b, 28.0 / 36.0);
    for (y0, z0, y1, z1, t, b, n) in [(2.5, 0.55, 3.0, -0.75, t, fold, v3(0.0, 0.85, 0.5)), (2.1, 0.6, 2.5, 0.55, fold, b, FRONT)] {
        let p = |e: f32, y1: f32, z1: f32| v3(x + e, y + y1, z + z1);
        m.corners([p(-1.2, y0, z0), p(1.2, y0, z0), p(1.2, y1, z1), p(-1.2, y1, z1)], [l, t, r, b], [255, 255, 255, 0], [SPRITE, 0, 24, 0], n);
    }
    m.boxes(v3(x, y, z), shapes![DARKWOOD -0.72 0.0 0.42 0.08 2.52 0.08; DARKWOOD 0.72 0.0 0.42 0.08 2.52 0.08; GLOW_WARM 0.72 1.95 0.62 0.15 0.2 0.15;]);
}
/// A cart under an awning, its project's picture on the front and its wares on top.
pub fn stall(m: &mut Mesh, s: &mut Sprites, i: usize, slug: &'static str, at: V3, k: usize) {
    awning(m, s, at, k);
    let c = at + v3(0.0, 0.0, CART_AHEAD);
    m.boxes(c, shapes![DARKWOOD 0.0 0.16 0.0 1.4 0.48 0.45; PLANK 0.0 0.64 0.0 1.64 0.09 0.69;]);
    for e in [-0.55, 0.55] { m.cyl(DARKWOOD, c.x + e, c.y, c.z + 0.2, 0.13, 0.13, 0.16, 8); }
    for (e, k) in [(-0.5, i), (0.5, i + 2)] { goods(m, s, c.x + e, c.y + 0.72, c.z + 0.05, k, 0.6); }
    // the right half of the project's card in the menus shows what it is about
    let uv = s.other(slug, || crate::pics::draw(slug, 1.2));
    let front = c.z + CART.1 / 2.0;
    m.cube(tint(CANVAS, CLOTH[k]), c.x, c.y + 0.12, front - 0.02, 1.4, 0.5, 0.05);
    m.card(v3(c.x, c.y + 0.08, front + 0.03), 0.56, 0.56, [(uv[0] + uv[2]) / 2.0, uv[1], uv[2], uv[3]], [255; 3], 110, FRONT, 0);
    // a carpet underfoot
    let p = |i: f32, j: f32| v3(c.x + i * 1.2, c.y + 0.02, c.z + j * 0.75);
    let uv = card(s, RUG + i % 3);
    m.corners([p(-1.0, 1.0), p(1.0, 1.0), p(1.0, -1.0), p(-1.0, -1.0)], uv, [255, 255, 255, 0], [SPRITE, 0, 0, 0], v3(0.0, 1.0, 0.0));
    if i % 3 != 0 { for j in 0..2 { let j = j as f32; goods(m, s, c.x + 1.25 - j * 0.14, c.y, c.z - 0.22 + j * 0.5, i + j as usize * 3 + 1, 0.85); } }
}
/// A half barrel of flowers, or the day's catch, set down on the quay.
pub fn tub(m: &mut Mesh, s: &mut Sprites, x: f32, z: f32, k: usize) {
    if k % 2 == 1 { for d in [-0.2, 0.22] { goods(m, s, x + d, 0.0, z + d * 0.5, k, 0.85); } return; }
    m.cyls(v3(x, 0.0, z), shapes![PLANK 0.0 0.0 0.0 0.3 0.36 0.42 9.0; DARKWOOD 0.0 0.26 0.0 0.37 0.37 0.07 9.0;]);
    goods(m, s, x, 0.26, z + 0.2, if k % 4 == 0 { 5 } else { 1 }, 0.8);
}

// ---- greenery
pub fn bush(x: f32, y: f32, z: f32, r: f32) -> Crown { Crown { at: v3(x, y, z), r, n: (r * 18.0) as usize, low: 0x47805a, high: 0xb9c45e, scale: 0.3 + r * 0.42 } }
/// A tall dark tree, as a stack of narrowing crowns.
pub fn cypress(out: &mut Vec<Crown>, x: f32, z: f32, tall: f32) {
    for i in 0..5 { let t = i as f32 / 5.0; out.push(Crown { at: v3(x, crate::map::TERRACE_Y + 0.5 + t * tall, z), r: 0.75 - t * 0.5, n: 11, low: 0x2c5a4c, high: 0x86a052, scale: 0.72 - t * 0.28 }); }
}
