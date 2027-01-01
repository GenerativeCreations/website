//! The painted surfaces the town is built from: 64 by 64 pixels each, 20 pixels to a world unit.
use crate::pixels::*;

pub const TILE: i32 = 64;
pub const TILE_UNITS: f32 = 3.2;

pub const LAYERS: usize = 14;

fn jitter(c: Rgb, r: &mut Rng, n: f32) -> Rgb {
    let d = (r.next() - 0.5) * n;
    std::array::from_fn(|i| round(c[i] as f32 + d).clamp(0, 255) as u8)
}
fn each(mut f: impl FnMut(i32, i32) -> Rgb) -> Grid {
    let mut g = Grid::new(TILE, TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let c = f(x, y);
            g.put(x, y, c);
        }
    }
    g
}

/// Blocks laid in courses; `bond` offsets every other row.
fn blocks(base: u32, bw: i32, bh: i32, seed: u32, vary: f32, bond: bool) -> Grid {
    let (mut g, mut r, t) = (Grid::new(TILE, TILE), Rng(seed), ramp(base));
    for row in 0..TILE / bh {
        for col in 0..TILE / bw {
            let x0 = col * bw + if bond && row % 2 == 1 { bw / 2 } else { 0 };
            let c = jitter(t[2], &mut r, vary);
            for y in 0..bh {
                for x in 0..bw {
                    let chip = r.next() < 0.05;
                    let p = if x == bw - 1 || y == bh - 1 { t[1] }
                        else if x == 0 || y == 0 { jitter(t[3], &mut r, vary * 0.6) }
                        else if chip { jitter(t[1], &mut r, 8.0) }
                        else { jitter(c, &mut r, 5.0) };
                    g.put((x0 + x) % TILE, row * bh + y, p);
                }
            }
        }
    }
    g
}
fn planks(base: u32, width: i32, seed: u32) -> Grid {
    let (mut g, mut r, t) = (Grid::new(TILE, TILE), Rng(seed), ramp(base));
    for p in 0..TILE / width {
        let c = jitter(t[2], &mut r, 26.0);
        let joint = (r.next() * TILE as f32) as i32;
        for y in 0..TILE {
            for x in 0..width {
                let grain = r.next() < 0.12;
                let k = if x == width - 1 || y == joint { t[0] } else if x == 0 { t[3] } else if grain { jitter(t[1], &mut r, 12.0) } else { c };
                g.put(p * width + x, y, k);
            }
        }
        g.put(p * width + 2, (joint + 2) % TILE, t[0]);
        g.put(p * width + width - 3, (joint + 2) % TILE, t[0]);
    }
    g
}
fn shingles(base: u32, seed: u32) -> Grid {
    let (mut g, mut r, t) = (Grid::new(TILE, TILE), Rng(seed), ramp(base));
    for row in 0..8 {
        for col in 0..8 {
            let c = jitter(t[2], &mut r, 30.0);
            for y in 0..8 {
                for x in 0..8 {
                    let cut = y > 5 && (x < y - 5 || x > 12 - y);
                    let k = if cut { t[0] } else if y == 0 { t[1] } else if y > 5 { jitter(t[3], &mut r, 12.0) } else if x == 7 { t[1] } else { c };
                    g.put((col * 8 + x + (row % 2) * 4) % TILE, row * 8 + y, k);
                }
            }
        }
    }
    g
}
/// Irregular setts, tightly packed, each with a lit shoulder.
fn cobbles() -> Grid {
    let (mut r, t) = (Rng(11), ramp(0x8d8a86));
    let mut pts = vec![];
    for y in 0..8 {
        for x in 0..8 {
            let px = (x * 8 + 1) as f32 + r.next() * 6.0 + ((y % 2) * 4) as f32;
            let py = (y * 8 + 1) as f32 + r.next() * 6.0;
            let c = if r.next() < 0.18 { hex(0xa08874) } else { t[2] };
            pts.push((px, py, jitter(c, &mut r, 30.0)));
        }
    }
    each(|x, y| {
        let (mut a, mut b, mut best, mut lean) = (1e9f32, 1e9f32, 0, 0.0);
        let full = TILE as f32;
        for (i, p) in pts.iter().enumerate() {
            let (rx, ry) = (x as f32 - p.0, y as f32 - p.1);
            let (wx, wy) = (rx.abs() > full / 2.0, ry.abs() > full / 2.0);
            let dx = if wx { full - rx.abs() } else { rx.abs() };
            let dy = if wy { full - ry.abs() } else { ry.abs() };
            let d = dx * dx + dy * dy;
            if d < a {
                (b, a, best) = (a, d, i);
                lean = if wx { -rx } else { rx } + if wy { -ry } else { ry };
            } else if d < b {
                b = d;
            }
        }
        let gap = b.sqrt() - a.sqrt();
        if gap < 1.1 { jitter(t[0], &mut r, 10.0) }
        else if gap < 2.4 && lean < 0.0 { jitter(t[3], &mut r, 10.0) }
        else if gap < 2.2 { t[1] }
        else { jitter(pts[best].2, &mut r, 6.0) }
    })
}
fn plaster(base: u32, seed: u32) -> Grid {
    let (mut r, t, beam) = (Rng(seed), ramp(base), ramp(0x5b3b2a));
    let mut g = each(|_, _| {
        let k = if r.next() < 0.03 { t[1] } else if r.next() < 0.05 { t[3] } else { t[2] };
        jitter(k, &mut r, 8.0)
    });
    for i in 0..TILE {
        for k in 0..5 {
            let c = beam[match k { 0 => 3, 4 => 0, _ => 2 }];
            g.put(k, i, c);
            g.put(i, k, c);
        }
        if i < 32 {
            for k in 0..5 {
                g.put(i + 5 + k, 63 - round(i as f32 * 1.8), beam[match k { 0 => 3, 4 => 0, _ => 1 }]);
            }
        }
    }
    g
}
fn turf(base: u32, seed: u32) -> Grid {
    let (mut r, t) = (Rng(seed), ramp(base));
    let mut g = each(|_, _| jitter(t[2], &mut r, 9.0));
    let spot = |r: &mut Rng| ((r.next() * 64.0) as i32, (r.next() * 64.0) as i32);
    for _ in 0..90 {
        let (x, y) = spot(&mut r);
        for (dx, dy, k) in [(0, 0, 3), (0, 1, 3), (1, 1, 1), (2, 0, 4), (2, 1, 3)] {
            let c = jitter(t[k], &mut r, 8.0);
            g.put((x + dx) % TILE, (y + dy) % TILE, c);
        }
    }
    for i in 0..7 {
        let (x, y) = spot(&mut r);
        g.put(x, y, hex([0xfff1c4, 0xffcb6b][i % 2]));
    }
    g
}
fn metal(base: u32, seed: u32) -> Grid {
    let (mut r, t) = (Rng(seed), ramp(base));
    each(|x, y| {
        let (px, py) = (x % 32, y % 32);
        let rivet = (px == 3 || px == 28) && py % 7 == 3;
        let streak = r.next() < 0.03;
        if px == 31 || py == 31 { t[0] } else if px == 0 || py == 0 || rivet { t[4] }
        else if streak { jitter(hex(0x5aa391), &mut r, 14.0) } else { jitter(t[2], &mut r, 8.0) }
    })
}
/// A clump of leaves in grey, tinted where it's used.
pub fn leaf_clump() -> Grid {
    let (mut g, mut r) = (Grid::new(40, 40), Rng(5));
    for _ in 0..230 {
        let a = r.next() * std::f32::consts::TAU;
        let d = r.next().sqrt() * 15.0;
        let (x, y) = (20.0 + a.cos() * d, 20.0 + a.sin() * d * 0.9);
        let v = (160.0 - (y - 20.0) * 6.0 - (x - 20.0) * 2.0 + (r.next() - 0.5) * 50.0).clamp(70.0, 255.0);
        let (c, dark) = ([v as u8; 3], [(v * 0.7) as u8, (v * 0.72) as u8, (v * 0.78) as u8]);
        g.rect(x, y, 3, 2, c);
        g.set(x + 3.0, y + 1.0, dark);
        g.rect(x + 1.0, y + 2.0, 2, 1, dark);
    }
    g
}

/// Every surface, in the order `mesh` numbers them.
pub fn paint_all() -> [Grid; LAYERS] {
    [
        cobbles(), blocks(0x7d8288, 32, 16, 3, 22.0, true), blocks(0xcfc4ae, 32, 16, 21, 16.0, true), blocks(0xa45b45, 16, 8, 4, 34.0, true),
        plaster(0xdcc7a0, 8), planks(0x8e623f, 8, 6), planks(0x59402f, 8, 16), shingles(0xb4493c, 9), shingles(0x39607c, 10),
        metal(0xb8703f, 12), planks(0xe2d2ab, 16, 13), turf(0x5c7f4a, 31), planks(0x77523a, 16, 44), blocks(0x7c7f9e, 32, 32, 17, 14.0, false),
    ]
}
/// Smaller copies for the distance, largest first.
pub fn mips(g: &Grid) -> Vec<Vec<u8>> {
    let mut out = vec![g.data.clone()];
    let mut n = TILE as usize;
    while n > 1 {
        let (src, half) = (out.last().unwrap(), n / 2);
        let mut d = vec![255u8; half * half * 4];
        for y in 0..half {
            for x in 0..half {
                for c in 0..3 {
                    let s = |dx: usize, dy: usize| (src[((y * 2 + dy) * n + x * 2 + dx) * 4 + c] as f32).powi(2);
                    d[(y * half + x) * 4 + c] = ((s(0, 0) + s(1, 0) + s(0, 1) + s(1, 1)) / 4.0).sqrt() as u8;
                }
            }
        }
        out.push(d);
        n = half;
    }
    out
}
