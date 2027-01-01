//! A tiny software pixel-art kit: every character and texture is painted by code onto one of
//! these grids, so the site ships no image files for the world.

pub type Rgb = [u8; 3];
pub type Ramp = [Rgb; 5];

pub const fn hex(h: u32) -> Rgb {
    [(h >> 16) as u8, (h >> 8) as u8, h as u8]
}
pub fn round(x: f32) -> i32 {
    (x + 0.5).floor() as i32
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| round(a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}
/// Five tones, dark to light, hue-shifted the way hand-made pixel palettes are: shadows lean toward
/// the evening sea, highlights toward lamplight.
pub fn ramp(base: u32) -> Ramp {
    let (c, shade, glow) = (hex(base), hex(0x12203a), hex(0xffe9c0));
    [mix(c, shade, 0.62), mix(c, shade, 0.34), c, mix(c, glow, 0.28), mix(c, glow, 0.55)]
}
pub fn flat(c: u32) -> Ramp {
    [hex(c); 5]
}

/// Repeatable noise, so the town looks the same on every visit.
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f32 / 4294967296.0
    }
    /// -1 to 1
    pub fn both(&mut self) -> f32 {
        self.next() * 2.0 - 1.0
    }
}

pub struct Grid {
    pub w: i32,
    pub h: i32,
    pub data: Vec<u8>,
}

impl Grid {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, data: vec![0; (w * h * 4) as usize] }
    }
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| ((y * self.w + x) * 4) as usize)
    }
    pub fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if let Some(i) = self.at(x, y) {
            // all four at once: copying three bytes at a time is a slow call in the browser
            *self.data[i..].first_chunk_mut().unwrap() = [c[0], c[1], c[2], 255];
        }
    }
    pub fn set(&mut self, x: f32, y: f32, c: Rgb) {
        self.put(round(x), round(y), c)
    }
    pub fn rect(&mut self, x: f32, y: f32, w: i32, h: i32, c: Rgb) {
        for j in 0..h {
            for i in 0..w {
                self.set(x + i as f32, y + j as f32, c);
            }
        }
    }
    /// Upright slab lit from the upper left: light edge, base, shaded far edge.
    pub fn slab(&mut self, x: f32, y: f32, w: i32, h: i32, r: Ramp) {
        let shade = round(w as f32 * 0.3).max(1);
        for j in 0..h {
            for i in 0..w {
                self.set(x + i as f32, y + j as f32, r[if i == 0 { 3 } else if i >= w - shade { 1 } else { 2 }]);
            }
        }
    }
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, r: Ramp) {
        self.carve(cx, cy, rx, ry, r, |_, _| true)
    }
    /// Shaded ball. `keep` can carve it into hair caps, beards and hoods.
    pub fn carve(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, r: Ramp, keep: impl Fn(f32, f32) -> bool) {
        let mut y = (cy - ry).floor();
        while y <= cy + ry {
            let mut x = (cx - rx).floor();
            while x <= cx + rx {
                let (nx, ny) = ((x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry);
                let d = nx * nx + ny * ny;
                if d <= 1.0 && keep(x, y) {
                    let light = -nx * 0.5 - ny * 0.75 + (1.0 - d).sqrt() * 0.45;
                    self.set(x, y, r[if light > 0.82 { 4 } else if light > 0.55 { 3 } else if light > 0.02 { 2 } else if light > -0.42 { 1 } else { 0 }]);
                }
                x += 1.0;
            }
            y += 1.0;
        }
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, width: i32) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1.0);
        let mut i = 0.0;
        while i <= n {
            let (x, y) = (x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n);
            for k in 0..width {
                self.set(x + k as f32, y, c);
            }
            i += 1.0;
        }
    }
    /// Coloured outline: each edge pixel takes a deep tone of whatever it borders.
    pub fn outline(mut self) -> Self {
        let mut add = vec![];
        for y in 0..self.h {
            for x in 0..self.w {
                if self.data[self.at(x, y).unwrap() + 3] > 0 {
                    continue;
                }
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    if let Some(i) = self.at(x + dx, y + dy).filter(|i| self.data[i + 3] > 0) {
                        add.push((x, y, mix([self.data[i], self.data[i + 1], self.data[i + 2]], hex(0x0b1226), 0.78)));
                        break;
                    }
                }
            }
        }
        for (x, y, c) in add {
            self.put(x, y, c);
        }
        self
    }
    pub fn blit(&mut self, src: &Grid, ox: i32, oy: i32) {
        // only the part that lands on the grid
        let (x0, x1) = ((-ox).max(0), (self.w - ox).min(src.w));
        if x0 >= x1 { return; }
        for y in (-oy).max(0)..(self.h - oy).min(src.h) {
            let from = ((y * src.w + x0) * 4) as usize;
            let to = (((oy + y) * self.w + ox + x0) * 4) as usize;
            let n = ((x1 - x0) * 4) as usize;
            for (d, s) in self.data[to..to + n].chunks_exact_mut(4).zip(src.data[from..from + n].chunks_exact(4)) {
                if s[3] > 0 { *d.first_chunk_mut().unwrap() = [s[0], s[1], s[2], 255]; }
            }
        }
    }
}
