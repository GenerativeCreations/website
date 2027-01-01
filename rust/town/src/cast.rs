//! Everyone in the game, painted pixel by pixel. Side views face left; right is left, mirrored.
use crate::pixels::*;
use std::f32::consts::{PI, TAU};

pub const FRAME_W: i32 = 40;
pub const FRAME_H: i32 = 44;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Facing { Down, Up, Left, Right }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    Stand, Step1, Step2, Ready, Strike, Cast, Hurt, Cheer,
    /** Eighths of a full stride. */ Walk(u8), Run(u8),
    Crouch, Rise, Fall, Skid, Blink, Wave(u8),
}
impl Pose {
    /// Comes and goes with how someone is moving, where the rest are struck on purpose.
    pub fn passing(self) -> bool { !matches!(self, Pose::Ready | Pose::Strike | Pose::Cast | Pose::Hurt | Pose::Cheer) }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Person, Sqwirl, Automaton, Sloth, Fox, Otter }
#[derive(Clone, Copy, PartialEq)]
enum Hair { Short, Swept, Bun, Long, Bald }
#[derive(Clone, Copy, PartialEq)]
enum Hat { Tricorn, Leaf, Cap }
#[derive(Clone, Copy, PartialEq)]
enum Tool { Lantern, Pencil, Acorn }

/// Colours are 0xRRGGBB; 0 means "doesn't have one".
#[derive(Clone, Copy)]
pub struct Look {
    pub kind: Kind,
    skin: u32, hair: u32, style: Hair,
    beard: u32, glasses: u32, goggles: u32, hat: Option<(Hat, u32)>,
    top: u32, coat: u32, apron: u32, scarf: u32, legs: u32, boots: u32,
    tool: Option<Tool>,
}
const NOBODY: Look = Look { kind: Kind::Person, skin: 0, hair: 0, style: Hair::Short, beard: 0, glasses: 0, goggles: 0, hat: None, top: 0, coat: 0, apron: 0, scarf: 0, legs: 0, boots: 0, tool: None };

macro_rules! cast {
    ($($name:ident { $($field:ident : $value:expr),* $(,)? })*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u8)]
        pub enum Who { $($name),* }
        pub const CAST: usize = [$(Who::$name),*].len();
        impl Who {
            pub const ALL: [Who; CAST] = [$(Who::$name),*];
            pub fn look(self) -> Look { match self { $(Who::$name => Look { $($field: $value,)* ..NOBODY }),* } }
        }
    };
}
cast! {
    Wayfarer { skin: 0xd9a07a, hair: 0xbfc3c6, top: 0x2f7f86, coat: 0x1f5a68, scarf: 0xf2a63c, legs: 0x5b4a3f, boots: 0x8a5a34, tool: Some(Tool::Lantern) }
    Grant { skin: 0xefbe9c, hair: 0xd9ab5e, style: Hair::Swept, beard: 0xc97b40, glasses: 0x6b4022, top: 0x23262f, coat: 0x5d6b3c, legs: 0x3e4a63, boots: 0x6b4630, tool: Some(Tool::Pencil) }
    Pip { kind: Kind::Sqwirl, skin: 0xc9713a, hair: 0xf3dcb4, hat: Some((Hat::Leaf, 0x5fa052)), top: 0x3f7f58, legs: 0xc9713a, boots: 0x9a4f28, scarf: 0xe5d14c, tool: Some(Tool::Acorn) }
    Inka { skin: 0xa86f4c, hair: 0x8f97a8, style: Hair::Bun, goggles: 0xe0a63f, top: 0xb8443f, apron: 0xd8c39a, legs: 0x4a4250, boots: 0x4b3426 }
    Tock { kind: Kind::Automaton, skin: 0xc78a4a, hair: 0x7fe3d2, top: 0xa96d38, legs: 0x7d5a3c, boots: 0x59422f }
    Odile { skin: 0x7a4a33, hair: 0x2b2430, style: Hair::Long, hat: Some((Hat::Tricorn, 0x28407a)), top: 0xe9dfc8, coat: 0x2d4a8a, scarf: 0xd9534a, legs: 0xe0d6c0, boots: 0x2f2a33 }
    Bit { skin: 0xe8b48c, hair: 0xd0603a, hat: Some((Hat::Cap, 0xe8c24a)), top: 0x5a93c4, legs: 0x6d5a48, boots: 0x8a5a34 }
    Merge { skin: 0xe0ae8c, hair: 0xe6e6ea, style: Hair::Bald, beard: 0xe6e6ea, hat: Some((Hat::Cap, 0x3f6f78)), top: 0xd9b13c, coat: 0xc99a2c, legs: 0x4d5a66, boots: 0x39424c }

    Wren { skin: 0xf0c8a4, hair: 0x3a2c38, style: Hair::Bun, glasses: 0xc99a4a, top: 0x7a5a8c, scarf: 0xe8dcc0, legs: 0x3d3a55, boots: 0x5a4034 }
    Dex { skin: 0x8a5a3c, hair: 0x241e26, goggles: 0x63c7c0, top: 0xe0dccb, coat: 0xc2643a, legs: 0x38485c, boots: 0x33302f }
    Fenn { skin: 0xe6b088, hair: 0xa8442c, style: Hair::Swept, top: 0xefe4c8, coat: 0x4a3c58, scarf: 0xb8443f, legs: 0x33303e, boots: 0x52382c }
    Marlowe { skin: 0xc88a62, hair: 0x4a4a55, style: Hair::Long, beard: 0x5a5a66, top: 0x6b2430, coat: 0x8c3440, legs: 0x2e2a38, boots: 0x241f26 }
    Tilda { skin: 0xf3cfb0, hair: 0xe8d48a, style: Hair::Long, top: 0x4f8a86, coat: 0x2f5f66, legs: 0xd8ccb0, boots: 0x6a4a38 }
    Viv { skin: 0x6f4630, hair: 0x1f1a22, style: Hair::Bun, glasses: 0xe0a63f, hat: Some((Hat::Cap, 0x3a3f4c)), top: 0xd8b04a, coat: 0x2e323e, legs: 0x4a4e5a, boots: 0x26232a }
    Burr { kind: Kind::Sqwirl, skin: 0x7d7f8c, hair: 0xe8e4dc, hat: Some((Hat::Leaf, 0xc9703a)), top: 0x8c3f4a, legs: 0x7d7f8c, boots: 0x5a5a66, scarf: 0xf0e6c8, tool: Some(Tool::Acorn) }
    Roe { skin: 0xdba27c, hair: 0xd8d8de, beard: 0xd8d8de, hat: Some((Hat::Tricorn, 0x5a2f3a)), top: 0xd8c08a, coat: 0x7a3440, legs: 0x3e3440, boots: 0x2f2628 }
    Tansy { kind: Kind::Fox, skin: 0xd9702e, hair: 0xf7ead2, top: 0x2f6fc0, legs: 0xf0ece0, boots: 0x3a2a2e, scarf: 0xffd95a }
    Holt { kind: Kind::Otter, skin: 0x7a5238, hair: 0xe6cfa6, top: 0x3f9a5a, legs: 0x2c3a34, boots: 0x4a3024, scarf: 0xf0ece0 }
    Knight { kind: Kind::Automaton, skin: 0x8f9db0, hair: 0xff8a5c, top: 0x8f9db0, legs: 0x4c5870, boots: 0x39424c }
    Lento { kind: Kind::Sloth, skin: 0x9a8468, hair: 0xefe2c4, top: 0x4f8a72, legs: 0x9a8468, boots: 0x6f5c46 }
    Florin { skin: 0xb87a52, hair: 0x6a3a28, style: Hair::Swept, top: 0xf0e2b8, coat: 0x2f7a5c, scarf: 0xe8c24a, legs: 0x5a4a3c, boots: 0x7a4a2c }
    Reeve { skin: 0xecc0a0, hair: 0x7a8290, style: Hair::Bun, hat: Some((Hat::Cap, 0x2f4468)), top: 0xe6e0d0, coat: 0x34507c, legs: 0x2c3850, boots: 0x22242c }
    Relay { kind: Kind::Automaton, skin: 0x5f6aa0, hair: 0xb8a4ff, top: 0x5f6aa0, legs: 0x3c4270, boots: 0x2c3050 }
    Hollis { skin: 0xa8704a, hair: 0xefe9dc, style: Hair::Long, top: 0x8c5a34, coat: 0x5a6b46, scarf: 0xd98a3c, legs: 0x4a3f38, boots: 0x3a2c24 }
    Moss { skin: 0xe8b898, hair: 0x8a5a34, style: Hair::Bun, top: 0x6f8f54, apron: 0xf0e6d0, legs: 0x54483e, boots: 0x4a342a }
    Yara { skin: 0x7f5238, hair: 0xc04a34, goggles: 0xd8b04a, top: 0x46708c, apron: 0x8a6238, legs: 0x38404c, boots: 0x54382a }
    Juno { skin: 0xe2a884, hair: 0x4c5fb0, style: Hair::Swept, glasses: 0x4fe3cf, top: 0x26303c, coat: 0x4a4470, legs: 0x2c3040, boots: 0x5c5c78 }
    Sable { skin: 0xe4c4b0, hair: 0xd8dce8, style: Hair::Long, top: 0x3a2f44, coat: 0x23202e, scarf: 0xb8343f, legs: 0x2a2734, boots: 0x1f1c26 }
    Comet { skin: 0x9a6244, hair: 0xf0b84a, style: Hair::Swept, goggles: 0x7fb8ff, top: 0xf0ece0, coat: 0x3a4fa8, scarf: 0xffcb6b, legs: 0x2c3460, boots: 0x3c3a50 }
    Agent { kind: Kind::Automaton, skin: 0x4f9a9c, hair: 0xffe08a, top: 0x4f9a9c, legs: 0x2f5f68, boots: 0x24444c }
}

/// The grid's shapes by colour number. A number is one thing to hand over where a colour's three bytes need a place
/// in memory first, and there are hundreds of these calls.
pub trait Ink {
    fn bar(&mut self, x: f32, y: f32, w: i32, h: i32, c: u32);
    fn dot(&mut self, x: f32, y: f32, c: u32);
    fn stroke(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: u32, width: i32);
    /// A ball in five tones, and one in a single tone.
    fn orb(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32);
    fn disc(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32);
    /// `carve`, with one copy of it for everyone.
    fn cut(&mut self, x: f32, y: f32, rx: f32, ry: f32, r: Ramp, keep: &dyn Fn(f32, f32) -> bool);
}
impl Ink for Grid {
    fn bar(&mut self, x: f32, y: f32, w: i32, h: i32, c: u32) { self.rect(x, y, w, h, hex(c)) }
    fn dot(&mut self, x: f32, y: f32, c: u32) { self.set(x, y, hex(c)) }
    fn stroke(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: u32, width: i32) { self.line(x0, y0, x1, y1, hex(c), width) }
    fn orb(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) { self.ball(x, y, rx, ry, ramp(c)) }
    fn disc(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) { self.ball(x, y, rx, ry, flat(c)) }
    fn cut(&mut self, x: f32, y: f32, rx: f32, ry: f32, r: Ramp, keep: &dyn Fn(f32, f32) -> bool) { self.carve(x, y, rx, ry, r, keep) }
}

/// Tones for the far side of something: one step darker.
fn far(r: &Ramp) -> Ramp {
    [r[0], r[0], r[1], r[1], r[2]]
}
fn swing_of(p: Pose) -> f32 {
    match p { Pose::Step1 => 1.0, Pose::Step2 => -1.0, Pose::Walk(n) | Pose::Run(n) => (n as f32 / 8.0 * TAU).cos().round(), _ => 0.0 }
}

/// How a person holds themselves, in pixels. Near limb first; each is how far forward it is and how far up.
#[derive(Default)]
struct Stance {
    feet: [(f32, f32); 2], hands: [(f32, f32); 2],
    /// How far the body has dropped.
    sink: f32,
    /// How far loose cloth streams out behind, and how far it flies up.
    wind: f32, float: f32,
}
fn stance(p: Pose) -> Stance {
    // A foot goes back along the ground for half of the stride, then swings through the air to the front.
    let gait = |n: u8, step: f32, lift: f32, reach: f32| {
        let a = n as f32 / 8.0 * TAU;
        let foot = |a: f32| (a.cos() * step, (-a.sin()).max(0.0) * lift);
        let hand = |a: f32| (-a.cos() * reach, a.cos().abs() * reach * 0.4);
        Stance { feet: [foot(a), foot(a + PI)], hands: [hand(a), hand(a + PI)], ..Stance::default() }
    };
    match p {
        Pose::Walk(n) => Stance { sink: -(n as f32 / 8.0 * TAU).sin().abs(), wind: 0.4, ..gait(n, 4.0, 3.0, 4.0) },
        Pose::Run(n) => Stance { sink: 1.0 - 2.4 * (n as f32 / 8.0 * TAU).cos().abs(), wind: 1.0, ..gait(n, 6.5, 5.0, 6.5) },
        Pose::Step1 => gait(0, 3.0, 0.0, 4.0),
        Pose::Step2 => gait(4, 3.0, 0.0, 4.0),
        Pose::Crouch => Stance { feet: [(2.5, 0.0), (-2.5, 0.0)], hands: [(-4.0, 1.0), (-3.0, 1.0)], sink: 4.0, ..Stance::default() },
        Pose::Rise => Stance { feet: [(3.5, 5.0), (-3.0, 1.0)], hands: [(8.0, 13.0), (-4.0, 1.0)], sink: -1.0, wind: 0.2, ..Stance::default() },
        Pose::Fall => Stance { feet: [(2.5, 1.0), (-3.0, 3.0)], hands: [(7.0, 10.0), (-6.0, 9.0)], wind: 0.6, float: 1.0, ..Stance::default() },
        Pose::Skid => Stance { feet: [(6.0, 0.0), (-1.0, 0.0)], hands: [(-5.0, 3.0), (6.0, 5.0)], sink: 2.0, wind: 0.3, ..Stance::default() },
        Pose::Wave(n) => Stance { hands: [(3.0 + n as f32 * 3.0, 15.0), (0.0, 0.0)], ..Stance::default() },
        Pose::Ready => Stance { feet: [(3.0, 0.0), (-3.0, 0.0)], sink: 1.0, ..Stance::default() },
        Pose::Strike => Stance { feet: [(3.0, 0.0), (-3.0, 0.0)], ..Stance::default() },
        Pose::Hurt => Stance { sink: 2.0, ..Stance::default() },
        _ => Stance::default(),
    }
}

/// An arm from the shoulder; returns where the hand ends up.
fn arm(g: &mut Grid, sleeve: &Ramp, skin: &Ramp, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
    for i in 0..8 {
        let (px, py) = (round(x + dx * i as f32 / 8.0) as f32, round(y + dy * i as f32 / 8.0) as f32);
        let hand = i > 5;
        let t = if hand { skin } else { sleeve };
        g.rect(px, py, 3, 1, t[2]);
        g.set(px, py, t[3]);
        g.set(px + 2.0, py, t[1]);
        if dx.abs() > dy.abs() { g.rect(px, py + 1.0, 3, 2, if hand { skin[2] } else { sleeve[1] }); }
    }
    (round(x + dx) as f32, round(y + dy) as f32)
}

fn person(l: &Look, face: Facing, pose: Pose) -> Grid {
    let mut grid = Grid::new(FRAME_W, FRAME_H);
    let g = &mut grid;
    let (skin, hair, top, legs, boots) = (ramp(l.skin), ramp(l.hair), ramp(l.top), ramp(l.legs), ramp(l.boots));
    let has_coat = l.coat != 0;
    let coat = if has_coat { ramp(l.coat) } else { top };
    let (side, back) = (face == Facing::Left, face == Facing::Up);
    let st = stance(pose);
    let cx = 20.0 + match pose { Pose::Strike => -2.0, Pose::Hurt | Pose::Skid => 2.0, _ => 0.0 };
    let (head_y, body_y, floor) = (16.0 + st.sink * 1.2, 23.0 + st.sink, 42.0);
    let leg_top = body_y + 10.0;
    let hips = |g: &mut Grid, x: f32, y: f32, top: f32, r: Ramp| for k in 0..=6 { let t = k as f32 / 6.0; g.slab(top + (x - top) * t, leg_top + (y - leg_top).max(0.0) * t, 4, 1, r); };

    // the far arm, swinging behind everything
    if side && pose.passing() && st.hands[1] != (0.0, 0.0) { arm(g, &far(&coat), &far(&skin), cx - 1.0, body_y + 2.0, -st.hands[1].0, 7.0 - st.hands[1].1); }
    // legs
    if side {
        for (i, legs, boots) in [(1, far(&legs), far(&boots)), (0, legs, boots)] {
            let (fwd, up) = st.feet[i];
            let (x, y) = (cx - 2.0 - fwd, floor - 4.0 - up);
            hips(g, x, y, cx - 2.0, legs);
            if up > 2.0 && fwd < 1.0 { g.slab(x, y - 1.0, 4, 5, boots); } else { g.slab(x - 1.0, y, 5, 4, boots); }
        }
    } else {
        for (i, x) in [(0, cx - 5.0), (1, cx + 1.0)] {
            // whichever foot is further from the viewer sits a little higher
            let (fwd, up) = st.feet[i];
            let y = floor - 4.0 - up - (if back { fwd } else { -fwd }).max(0.0) * 0.4;
            hips(g, x, y, x, legs);
            g.slab(x, y, 4, 4, boots);
        }
    }
    // coat tail
    if has_coat && side {
        for y in 0..13 {
            let k = y as f32;
            g.rect(cx + 1.0, body_y + 1.0 + k * (1.0 - st.float * 0.3), 4 + round(k * (0.28 + st.wind * 0.35)), 1, coat[if y > 10 { 0 } else { 1 }]);
        }
    }
    // torso
    let half = if side { 4 } else { 6 };
    for y in 0..12 {
        let flare = (has_coat && y > 6) as i32 + (has_coat && !side && st.float > 0.0 && y > 8) as i32 * 2;
        let narrow = (y == 0) as i32;
        let w = (half + flare - narrow) * 2;
        let x0 = cx - (half + flare - narrow) as f32;
        for i in 0..w {
            let t = i as f32 / (w - 1) as f32;
            let tone = if t < 0.18 { 3 } else if t > 0.72 { 1 } else { 2 };
            let open = has_coat && !back && if side { i < 3 } else { (i as f32 - (w - 1) as f32 / 2.0).abs() < 2.6 + y as f32 * 0.05 };
            let c = if open { top[2] } else { coat[tone] };
            g.set(x0 + i as f32, body_y + y as f32, c);
        }
    }
    if has_coat && !back && !side {
        for y in 1..12 {
            g.set(cx - 3.0, body_y + y as f32, coat[4]);
            g.set(cx + 2.0, body_y + y as f32, coat[0]);
        }
    }
    if l.apron == 0 {
        g.bar(cx - half as f32, body_y + 8.0, half * 2, 1, 0x3a2a22);
        if !back { g.dot(if side { cx - 3.0 } else { cx }, body_y + 8.0, 0xf0c860); }
    } else if !back {
        let a = ramp(l.apron);
        let w = if side { 4 } else { 8 };
        g.rect(cx - 4.0, body_y + 3.0, w, 11, a[2]);
        g.rect(cx - 4.0, body_y + 3.0, 1, 11, a[4]);
        g.rect(cx - 2.0, body_y + 8.0, w / 2, 1, a[0]);
        g.dot(cx - 1.0, body_y + 11.0, 0x2b3c66); // ink stain
        g.dot(cx, body_y + 10.0, 0x2b3c66);
    }

    // head
    let hx = if side { cx - 1.0 } else { cx };
    let hy = head_y;
    let eye = hex(0x1c2036);
    let white = hex(0xffffff);
    if l.style == Hair::Long { g.ball(if side { cx + 2.0 } else { cx }, hy + 4.0, if side { 6.0 } else { 9.0 }, 10.0, if back { hair } else { far(&hair) }); }
    if l.style == Hair::Bun { g.ball(if side { cx + 6.0 } else { cx }, hy - 8.0, 4.0, 3.6, hair); }
    g.ball(hx, hy, 8.0, 7.6, if back { hair } else { skin });
    let (shut, glad) = (matches!(pose, Pose::Blink | Pose::Crouch), matches!(pose, Pose::Rise | Pose::Fall | Pose::Wave(_)));
    let mouth = hex(0x8c3a3c);
    if side {
        if shut { g.rect(hx - 7.0, hy + 2.0, 3, 1, eye); } else { g.rect(hx - 6.0, hy, 2, 3, eye); g.set(hx - 6.0, hy, white); }
        g.set(hx - 8.0, hy + 2.0, skin[3]); // nose
        if glad { g.rect(hx - 6.0, hy + 4.0, 2, 2, mouth); } else { g.set(hx - 5.0, hy + 5.0, skin[0]); }
        g.rect(hx + 1.0, hy, 2, 3, skin[1]); // ear
        g.dot(hx - 4.0, hy + 4.0, 0xe08a78);
    } else if !back {
        for ex in [hx - 5.0, hx + 3.0] {
            if shut { g.rect(ex - 0.5, hy + 2.0, 3, 1, eye); } else { g.rect(ex, hy, 2, 4, eye); g.set(ex, hy, white); }
        }
        g.dot(hx - 6.0, hy + 4.0, 0xe8967f);
        g.dot(hx + 5.0, hy + 4.0, 0xe8967f);
        if glad { g.rect(hx - 1.0, hy + 4.0, 2, 2, mouth); } else { g.rect(hx - 1.0, hy + 5.0, 2, 1, skin[0]); }
    }
    if l.beard != 0 && !back {
        let r = ramp(l.beard);
        let b = [r[1], r[2], r[2], r[3], r[4]]; // a beard sits under the chin, so keep it out of full shade
        g.cut(hx, hy, 8.2, 8.4, b, &|x, y| {
            if side { (y > hy + 3.0 && x < hx + 2.0) || (y > hy && x >= hx - 1.0 && x < hx + 1.0) }
            else { y > hy + 4.0 || (y > hy + 1.0 && (x + 0.5 - hx).abs() > 6.0) }
        });
        g.rect(if side { hx - 7.0 } else { hx - 3.0 }, hy + 4.0, if side { 4 } else { 6 }, 1, b[1]);
        g.bar(if side { hx - 6.0 } else { hx - 1.0 }, hy + 5.0, 2, 1, 0xa8584e);
    }
    // hair
    if l.style != Hair::Bald && !back {
        g.cut(hx + if side { 1.0 } else { 0.0 }, hy - 1.0, 8.8, 8.2, hair, &|x, y| {
            if side { return y < hy - 3.0 || (x > hx + 2.0 && y < hy + if l.style == Hair::Long { 9.0 } else { 4.0 }) || (x > hx - 1.0 && y < hy - 1.0); }
            let fringe = if l.style == Hair::Swept { if x < hx { 0.0 } else { -1.0 } } else if x as i32 % 3 == 0 { 1.0 } else { 0.0 };
            y < hy - 3.0 + fringe || ((x + 0.5 - hx).abs() > 6.6 && y < hy + 2.0)
        });
    }
    if back && l.style == Hair::Bald { g.ball(hx, hy - 2.0, 8.0, 6.0, skin); }
    if l.style == Hair::Swept {
        // a tall, windblown quiff
        for (x, y, n) in [(-6.0, -9.0, 5), (-3.0, -11.0, 6), (1.0, -11.0, 6), (4.0, -9.0, 5), (6.0, -7.0, 3)] {
            g.rect(hx + x, hy + y, n, 3, hair[if y < -9.0 { 3 } else { 2 }]);
            g.set(hx + x + 1.0, hy + y, hair[4]);
        }
    }
    if l.style == Hair::Short {
        let up = round(st.float * 2.0); // stands on end in a fall
        for x in [-6.0, -2.0, 2.0, 5.0] {
            let (x, y) = (hx + x + st.wind, hy - 9.0 - up as f32);
            g.rect(x, y, 3, 2 + up, hair[3]);
            g.set(x + 1.0, y - 1.0, hair[4]);
        }
    }
    if l.glasses != 0 && !back {
        let f = hex(l.glasses);
        for x in if side { &[-7.0][..] } else { &[-7.0, 2.0][..] } {
            let x = hx + x;
            g.rect(x, hy - 1.0, 5, 1, f);
            g.rect(x, hy + 4.0, 5, 1, f);
            g.rect(x - 1.0, hy, 1, 4, f);
            g.rect(x + 5.0, hy, 1, 4, f);
        }
        g.rect(hx - 1.0, hy, if side { 4 } else { 2 }, 1, f);
    }
    if l.goggles != 0 {
        let f = ramp(l.goggles);
        g.bar(hx - 8.0, hy - 5.0, 16, 2, 0x4a3226);
        if !back {
            for x in if side { &[-7.0][..] } else { &[-6.0, 2.0][..] } {
                g.rect(hx + x, hy - 6.0, 4, 4, f[2]);
                g.bar(hx + x + 1.0, hy - 5.0, 2, 2, 0xa5ecef);
            }
        }
    }
    match l.hat {
        Some((Hat::Cap, c)) => {
            let h = ramp(c);
            g.cut(hx, hy - 4.0, 8.8, 6.0, h, &|_, y| y < hy - 3.0);
            if !back { g.rect(if side { hx - 11.0 } else { hx - 8.0 }, hy - 4.0, if side { 10 } else { 16 }, 2, h[1]); }
        }
        Some((Hat::Tricorn, c)) => {
            let h = ramp(c);
            g.cut(hx, hy - 5.0, 8.0, 6.0, h, &|_, y| y < hy - 4.0);
            let brim = |i: i32| hy - 5.0 - round((i as f32 + 0.5).abs() * 0.35) as f32;
            for i in -11..=10 { g.rect(hx + i as f32, brim(i), 1, 3, h[if i.abs() > 6 { 3 } else { 2 }]); }
            for i in -11..=10 { g.dot(hx + i as f32, brim(i) - 1.0, 0xf0c860); }
            if !side { g.orb(hx + 7.0, hy - 11.0, 2.0, 5.0, 0xe9dfc8); }
        }
        _ => {}
    }
    if l.scarf != 0 {
        let s = ramp(l.scarf);
        g.rect(cx - half as f32, body_y - 1.0, half * 2, 3, s[2]);
        g.rect(cx - half as f32, body_y - 1.0, half * 2, 1, s[4]);
        // the loose end hangs, streams out behind, or flies up
        let (beat, air) = (match pose { Pose::Walk(n) | Pose::Run(n) => n as f32 / 8.0 * TAU, _ => 0.0 }, st.wind.max(st.float));
        let (x, dir) = if side { (cx + 3.0, 1.0) } else if back { (cx, 0.3) } else { (cx + 3.0, 0.3) };
        for k in 0..if air > 0.5 { 11 } else { 8 } {
            let t = k as f32;
            let fall = (1.0 - air) * t * if side { 0.55 } else { 0.9 } - st.float * t * 0.8 + (t * 0.8 - beat * 2.0).sin() * air * t * 0.16;
            g.rect(x + t * if side { dir } else { dir + st.float * 0.5 }, body_y + fall, if side { 1 } else { 2 }, 3, s[if k > 5 { 1 } else { 2 }]);
        }
    }

    // arms in front, and what they carry
    let hand = if side {
        let (x, dx, dy) = match pose {
            Pose::Strike => (-2.0, -9.0, 1.0),
            Pose::Cast | Pose::Cheer => (-2.0, -4.0, -9.0),
            Pose::Ready => (-1.0, -5.0, 5.0),
            Pose::Hurt => (0.0, 3.0, 6.0),
            _ => (-1.0, -st.hands[0].0, 7.0 - st.hands[0].1),
        };
        arm(g, &coat, &skin, cx + x, body_y + 2.0, dx, dy)
    } else {
        let [near, other] = st.hands.map(|(fwd, up)| (1.0 + up * 0.4, 7.0 - up - fwd.abs() * 0.3));
        arm(g, &coat, &skin, cx + 6.0, body_y + 1.0, other.0, other.1);
        arm(g, &coat, &skin, cx - 9.0, body_y + 1.0, -near.0, near.1)
    };
    if let Some(t) = l.tool { carry(g, t, hand.0 + 1.0, hand.1, pose, side); }
    grid.outline()
}

fn carry(g: &mut Grid, tool: Tool, x: f32, y: f32, pose: Pose, side: bool) {
    let battle = side && !pose.passing();
    let raised = matches!(pose, Pose::Cast | Pose::Cheer);
    match tool {
        Tool::Lantern if battle => {
            let (dx, dy) = if pose == Pose::Strike { (-9.0, -3.0) } else if raised { (-2.0, -7.0) } else { (-5.0, -10.0) };
            g.stroke(x - dx * 0.5, y - dy * 0.5, x + dx, y + dy, 0x8a6238, 2);
            lamp(g, x + dx, y + dy);
        }
        Tool::Lantern => lamp(g, x, y + 3.0),
        Tool::Pencil if battle => {
            let (dx, dy) = if pose == Pose::Strike { (-12.0, 1.0) } else if raised { (-3.0, -11.0) } else { (-7.0, -13.0) };
            let at = |k: f32| (x + dx * k, y + dy * k);
            for (a, b, c, w) in [(-0.4, 0.8, 0xe8b23a, 3), (-0.4, 0.8, 0xffe08a, 1), (-0.4, -0.3, 0xe2807a, 3), (0.8, 1.0, 0xf0d9b0, 2)] {
                let (p, q) = (at(a), at(b));
                g.stroke(p.0, p.1, q.0, q.1, c, w);
            }
            g.dot(x + dx, y + dy, 0x20222c);
        }
        Tool::Acorn if battle => {
            g.orb(x, y - 1.0, 2.6, 3.0, 0xb87a3c);
            g.bar(x - 3.0, y - 4.0, 6, 2, 0x5a3c26);
        }
        _ => {}
    }
}
fn lamp(g: &mut Grid, x: f32, y: f32) {
    g.bar(x - 2.0, y - 3.0, 5, 1, 0x6b4a2a);
    g.bar(x - 2.0, y - 2.0, 5, 4, 0xffcf5e);
    g.bar(x - 1.0, y - 1.0, 3, 2, 0xfff6d0);
    g.bar(x - 2.0, y + 2.0, 5, 1, 0x6b4a2a);
}

fn sqwirl(l: &Look, face: Facing, pose: Pose) -> Grid {
    let mut grid = Grid::new(FRAME_W, FRAME_H);
    let g = &mut grid;
    let (fur, cream, top) = (ramp(l.skin), ramp(l.hair), ramp(l.top));
    let (side, back) = (face == Facing::Left, face == Facing::Up);
    let swing = swing_of(pose);
    let cx = 19.0 + match pose { Pose::Strike => -3.0, Pose::Hurt => 2.0, _ => 0.0 };
    let bob = if swing != 0.0 { -1.0 } else { match pose { Pose::Cheer => -3.0, Pose::Ready => 1.0, _ => 0.0 } };
    let hy = 23.0 + bob;
    let (eye, white, ink) = (hex(0x1c2036), hex(0xffffff), hex(0x3a2430));
    let tail = |g: &mut Grid| {
        if side {
            g.ball(cx + 9.0, 32.0 + bob, 5.0, 7.0, fur);
            g.ball(cx + 12.0, 24.0 + bob - swing, 5.5, 7.5, fur);
            g.ball(cx + 9.5, 18.0 + bob - swing, 4.5, 4.5, fur);
            g.ball(cx + 12.0, 23.0 + bob - swing, 2.4, 5.0, cream);
        } else {
            g.ball(cx + 7.0, 30.0 + bob, 5.0, 8.0, fur);
            g.ball(cx + 10.0, 21.0 + bob + swing, 5.5, 8.0, fur);
            g.ball(cx + 10.0, 21.0 + bob + swing, 2.4, 5.0, cream);
        }
    };
    if !back { tail(g); }
    if side {
        g.slab(cx - 4.0 - swing * 3.0, 39.0, 6, 3, fur);
        g.slab(cx + swing * 3.0, 39.0, 5, 3, far(&fur));
    } else {
        g.slab(cx - 5.0, if swing < 0.0 { 37.0 } else { 39.0 }, 4, 3, fur);
        g.slab(cx + 1.0, if swing > 0.0 { 37.0 } else { 39.0 }, 4, 3, fur);
    }
    g.ball(cx, 35.0 + bob, if side { 5.0 } else { 6.0 }, 5.5, top);
    if !back { g.ball(if side { cx - 3.0 } else { cx }, 36.0 + bob, if side { 2.0 } else { 2.6 }, 4.0, cream); }
    for e in if side { [1.0, 4.0] } else { [-6.0, 4.0] } {
        g.rect(cx + e, hy - 11.0, 3, 5, fur[2]);
        g.set(cx + e + 1.0, hy - 12.0, fur[3]);
        if !back { g.bar(cx + e + 1.0, hy - 9.0, 1, 3, 0xf0a890); }
    }
    g.ball(cx, hy, 8.5, 7.2, fur);
    if side {
        g.ball(cx - 6.0, hy + 3.0, 3.4, 2.8, cream);
        g.rect(cx - 5.0, hy - 2.0, 2, 4, eye);
        g.set(cx - 5.0, hy - 2.0, white);
        g.rect(cx - 9.0, hy + 1.0, 2, 1, ink);
    } else if !back {
        g.ball(cx, hy + 4.0, 4.6, 3.0, cream);
        for x in [cx - 6.0, cx + 4.0] {
            g.rect(x, hy - 1.0, 2, 4, eye);
            g.set(x, hy - 1.0, white);
        }
        g.rect(cx - 1.0, hy + 2.0, 2, 1, ink);
        g.rect(cx - 1.0, hy + 5.0, 2, 1, white);
    }
    let leaf = ramp(l.hat.map_or(0x5fa052, |h| h.1));
    g.ball(cx + 1.0, hy - 7.0, 6.0, 2.6, leaf);
    g.line(cx + 2.0, hy - 9.0, cx + 5.0, hy - 12.0, leaf[1], 2);
    let s = ramp(l.scarf);
    g.rect(cx - 5.0, hy + 6.0, 10, 2, s[2]);
    g.rect(cx - 5.0, hy + 6.0, 10, 1, s[4]);
    if side {
        let (dx, dy) = match pose { Pose::Strike => (-9.0, -1.0), Pose::Cast | Pose::Cheer => (-6.0, -7.0), _ => (-5.0, 2.0) };
        g.line(cx - 3.0, 33.0 + bob, cx - 3.0 + dx * 0.7, 33.0 + bob + dy, fur[3], 3);
        g.line(cx - 3.0, 34.0 + bob, cx - 3.0 + dx * 0.7, 34.0 + bob + dy, fur[1], 3);
        carry(g, Tool::Acorn, cx - 3.0 + dx, 33.0 + bob + dy, pose, true);
    } else if !back {
        g.rect(cx - 7.0, 33.0 + bob, 3, 4, fur[3]);
        g.rect(cx + 4.0, 33.0 + bob, 3, 4, fur[1]);
    }
    if back { tail(g); }
    grid.outline()
}

fn automaton(l: &Look, face: Facing, pose: Pose) -> Grid {
    let mut grid = Grid::new(FRAME_W, FRAME_H);
    let g = &mut grid;
    let (m, d, eye, white) = (ramp(l.skin), ramp(l.legs), hex(l.hair), hex(0xffffff));
    let cx = 20.0;
    let swing = swing_of(pose);
    let bob = if swing != 0.0 { -1.0 } else { 0.0 };
    let left = if face == Facing::Left { 4.0 } else { 0.0 };
    for s in [-1.0, 1.0] {
        let lift = if swing == s { 2 } else { 0 };
        g.slab(cx + if s < 0.0 { -5.0 } else { 2.0 }, 35.0 + bob, 3, 5 - lift, d);
        g.slab(cx + if s < 0.0 { -7.0 } else { 1.0 }, 39.0 - lift as f32, 6, 3, m);
    }
    g.ball(cx, 29.0 + bob, 9.5, 8.5, m); // boiler belly
    g.rect(cx - 9.0, 28.0 + bob, 18, 1, m[0]);
    for x in 0..5 { g.set(cx - 7.0 + x as f32 * 3.0, 27.0 + bob, m[4]); }
    if face != Facing::Up {
        g.ball(cx - left, 32.0 + bob, 3.2, 3.2, [eye, eye, eye, white, white]); // pilot light
        g.rect(cx - left - 3.0, 32.0 + bob, 6, 1, m[0]);
    }
    g.slab(cx - 12.0, 25.0 + bob, 3, 9 + swing as i32, d);
    g.slab(cx + 9.0, 25.0 + bob, 3, 9 - swing as i32, d);
    g.slab(cx - 13.0, 33.0 + bob + swing, 5, 3, m);
    g.slab(cx + 8.0, 33.0 + bob - swing, 5, 3, m);
    g.ball(cx, 15.0 + bob, 8.5, 7.0, m); // dome head
    g.rect(cx - 8.0, 17.0 + bob, 16, 3, m[1]);
    g.rect(cx - 8.0, 17.0 + bob, 16, 1, m[4]);
    let eyes: &[f32] = match face { Facing::Up => &[], Facing::Left => &[-7.0], _ => &[-6.0, 2.0] };
    for x in eyes {
        g.bar(cx + x, 12.0 + bob, 4, 4, 0x1b2b38);
        g.rect(cx + x + 1.0, 13.0 + bob, 2, 2, eye);
    }
    g.rect(cx - 1.0, 5.0 + bob, 2, 4, d[3]);
    g.ball(cx, 4.0 + bob, 2.4, 2.4, [eye, eye, eye, eye, white]);
    grid.outline()
}

fn sloth(l: &Look, face: Facing, pose: Pose) -> Grid {
    let mut grid = Grid::new(FRAME_W, FRAME_H);
    let g = &mut grid;
    let (fur, pale, vest, claw, dark) = (ramp(l.skin), ramp(l.hair), ramp(l.top), hex(0xf0e8d8), ramp(l.boots));
    let (side, back) = (face == Facing::Left, face == Facing::Up);
    let swing = swing_of(pose);
    let cx = 20.0;
    let up = matches!(pose, Pose::Cheer | Pose::Cast);
    let both: &[f32] = if side { &[-1.0] } else { &[-1.0, 1.0] };
    for s in [-1.0, 1.0] {
        g.slab(cx + if s < 0.0 { -7.0 } else { 2.0 } + if side { swing * s * 2.0 } else { 0.0 }, 38.0 - if swing == s { 1.0 } else { 0.0 }, 5, 4, fur);
    }
    g.ball(cx, 31.0, if side { 7.5 } else { 8.5 }, 8.5, fur);
    g.ball(cx, 31.0, if side { 7.0 } else { 7.8 }, 6.4, vest);
    if !back { g.ball(if side { cx - 4.0 } else { cx }, 32.0, if side { 2.4 } else { 3.6 }, 5.4, pale); }
    // arms nearly as long as the rest of them
    for &s in both {
        let (x, dx) = if side { (cx - 1.0, -5.0) } else { (cx + s * 8.0, s * 3.0) };
        let y1 = if up { 12.0 } else { 38.0 + swing * s };
        let mid = (27.0 + y1) / 2.0;
        g.line(x, 27.0, x + dx, mid, fur[2], 5);
        g.line(x + dx, mid, x + dx, y1, fur[if s < 0.0 { 3 } else { 1 }], 4);
        for k in [-1.0, 1.0] { g.rect(x + dx + k, if up { y1 - 3.0 } else { y1 + 1.0 }, 1, 3, claw); }
    }
    g.ball(cx, 16.0, 10.0, 8.6, fur);
    for x in [-6.0, -1.0, 4.0] { g.rect(cx + x, 7.0, 3, 2, fur[3]); }
    if !back {
        let fx = if side { cx - 4.0 } else { cx };
        g.ball(fx, 17.5, if side { 5.6 } else { 7.6 }, 5.8, pale);
        let ink = hex(0x1c2036);
        for &s in both {
            let ex = fx + if side { -1.0 } else { s * 4.0 };
            g.line(ex, 16.0, ex + s * if side { -5.0 } else { 3.0 }, 19.0, dark[1], 3);
            g.rect(ex - 1.0, 16.0, 3, 1, ink); // eyes only ever half open
            g.bar(ex - 1.0, 17.0, 3, 1, 0xffffff);
            g.set(ex, 17.0, ink);
        }
        g.bar(fx - 2.0, 18.0, if side { 3 } else { 4 }, 2, 0x3a2a26);
        g.rect(fx - 3.0, 21.0, 6, 1, dark[0]);
        g.set(fx - 4.0, 20.0, dark[0]);
        g.set(fx + 3.0, 20.0, dark[0]);
    }
    grid.outline()
}

/// A four-legged footballer up on two: a fox striker or an otter in goal.
fn player(l: &Look, face: Facing, pose: Pose) -> Grid {
    let mut grid = Grid::new(FRAME_W, FRAME_H);
    let g = &mut grid;
    let fox = l.kind == Kind::Fox;
    let (fur, pale, kit, shorts, paw, trim) = (ramp(l.skin), ramp(l.hair), ramp(l.top), ramp(l.legs), ramp(l.boots), ramp(l.scarf));
    let (side, back) = (face == Facing::Left, face == Facing::Up);
    let swing = swing_of(pose);
    let (eye, white) = (hex(0x1c2036), hex(0xffffff));
    let cx = 20.0 + match pose { Pose::Strike => -2.0, Pose::Hurt => 2.0, _ => 0.0 };
    let bob = if swing != 0.0 { -1.0 } else { match pose { Pose::Cheer => -3.0, Pose::Ready => 1.0, _ => 0.0 } };
    let hy = 17.0 + bob;
    let tail = |g: &mut Grid| {
        let (x, s) = if side { (cx + 7.0, 1.0) } else { (cx + 6.0, 0.8) };
        if fox {
            g.ball(x + 2.0 * s, 33.0 + bob, 4.5, 3.6, fur);
            g.ball(x + 6.0 * s, 29.0 + bob + swing, 5.0, 5.0, fur);
            g.ball(x + 8.0 * s, 24.0 + bob + swing, 3.4, 4.2, pale);
        } else {
            g.line(x - 2.0, 35.0 + bob, x + 7.0 * s, 39.0 + swing, fur[2], 4);
            g.line(x + 1.0, 38.0 + bob, x + 9.0 * s, 40.0 + swing, fur[1], 3);
        }
    };
    if !back { tail(g); }
    // legs and boots
    for s in [-1.0f32, 1.0] {
        let kick = side && pose == Pose::Strike && s < 0.0;
        let lift = if swing == s { 2.0 } else { 0.0 };
        let x = if side { cx - 2.0 + s * if swing != 0.0 { 3.0 * swing } else { 1.0 } } else { cx + if s < 0.0 { -5.0 } else { 1.0 } };
        if kick { g.line(x, 36.0, x - 7.0, 38.0, fur[2], 3); g.slab(x - 10.0, 36.0, 4, 4, paw); continue; }
        g.slab(x, 35.0 + bob, 4, 5 - lift as i32, fur);
        g.slab(x - side as i32 as f32, 39.0 - lift, 4 + side as i32, 3, paw);
    }
    // shirt and shorts
    g.ball(cx, 29.0 + bob, if side { 5.0 } else { 6.6 }, 6.6, kit);
    g.rect(cx - if side { 4.0 } else { 6.0 }, 33.0 + bob, if side { 8 } else { 12 }, 4, shorts[2]);
    g.rect(cx - if side { 4.0 } else { 6.0 }, 33.0 + bob, if side { 8 } else { 12 }, 1, shorts[4]);
    if back { for (x, y, h) in [(-3.0, 26.0, 5), (1.0, 26.0, 5)] { g.rect(cx + x, y + bob, 2, h, trim[3]); } }
    else if !side { g.rect(cx - 1.0, 25.0 + bob, 2, 7, trim[2]); }
    // arms: a keeper's are for show until they're needed
    let up = matches!(pose, Pose::Cheer | Pose::Cast);
    for &s in if side { &[-1.0f32][..] } else { &[-1.0, 1.0][..] } {
        let (x, dx, dy) = if side { (cx - 2.0, if pose == Pose::Hurt { 3.0 } else { -5.0 + swing * 3.0 }, if up { -9.0 } else { 5.0 }) }
            else if up { (cx + s * 6.0, s * 4.0, -10.0) } else if !fox && pose == Pose::Ready { (cx + s * 6.0, s * 7.0, -3.0) } else { (cx + s * 6.0, s * 2.0, 7.0 - (swing * s).max(0.0) * 2.0) };
        g.line(x - 1.0, 26.0 + bob, x + dx * 0.5 - 1.0, 26.0 + bob + dy * 0.5, kit[if s < 0.0 { 3 } else { 1 }], 3);
        g.line(x + dx * 0.5 - 1.0, 26.0 + bob + dy * 0.5, x + dx - 1.0, 26.0 + bob + dy, fur[2], 3);
        if !fox { g.ball(x + dx, 26.0 + bob + dy, 2.8, 2.6, trim); } // gloves
    }
    // head
    let ears: &[f32] = if side { &[2.0] } else { &[-6.0, 6.0] };
    for &e in ears {
        if fox {
            for i in 0..7 { let w = 6 - i * 5 / 6; g.rect(cx + e - w as f32 / 2.0, hy - 6.0 - i as f32, w, 1, fur[if e < 0.0 { 3 } else { 2 }]); }
            if !back { for i in 0..4 { g.rect(cx + e - 1.0, hy - 6.0 - i as f32, 2 - i / 3, 1, paw[1]); } }
        } else { g.ball(cx + e * 1.1, hy - 5.0, 2.4, 2.4, fur); if !back { g.set(cx + e * 1.1, hy - 5.0, pale[1]); } }
    }
    g.ball(cx, hy, 8.6, 7.4, fur);
    if side {
        g.ball(cx - 6.0, hy + 3.0, if fox { 5.0 } else { 3.8 }, 2.8, pale);
        g.rect(cx - if fox { 11.0 } else { 10.0 }, hy + 1.0, 2, 2, eye);
        g.rect(cx - 5.0, hy - 2.0, 2, 4, eye);
        g.set(cx - 5.0, hy - 2.0, white);
    } else if !back {
        for s in [-1.0, 1.0] { g.ball(cx + s * 4.4, hy + 3.6, 3.6, 3.2, pale); }
        g.ball(cx, hy + 4.4, 3.4, 2.8, pale);
        for x in [cx - 6.0, cx + 4.0] { g.rect(x, hy - 2.0, 2, 4, eye); g.set(x, hy - 2.0, white); }
        g.rect(cx - 1.0, hy + 2.0, 3, 2, eye);
        g.rect(cx - 1.0, hy + 6.0, 2, 1, fur[0]);
        if !fox { for s in [-1.0, 1.0] { g.set(cx + s * 6.0, hy + 4.0, eye); g.set(cx + s * 7.0, hy + 5.0, eye); } }
    }
    // a captain's headband
    g.cut(cx, hy, 8.8, 7.6, trim, &|_, y| y > hy - 5.0 && y < hy - 2.0);
    if back { tail(g); }
    grid.outline()
}

/// One picture of someone. Everyone has dozens, so each is painted the first time it's needed.
pub fn frame(who: Who, f: Facing, p: Pose) -> Grid {
    let l = who.look();
    let p = if l.kind != Kind::Person && matches!(p, Pose::Wave(_) | Pose::Rise) { Pose::Cheer } else { p };
    let draw = match l.kind { Kind::Person => person, Kind::Sqwirl => sqwirl, Kind::Automaton => automaton, Kind::Sloth => sloth, Kind::Fox | Kind::Otter => player };
    draw(&l, f, p)
}

/// A puff of dust in four pictures: it swells, then breaks up. White, to be tinted.
pub fn puff(n: usize) -> Grid {
    let mut g = Grid::new(16, 14);
    let (k, r) = (n as f32, [0xc9c2c8, 0xc9c2c8, 0xe9e4e6, 0xffffff, 0xffffff].map(hex));
    for (x, y, s) in [(8.0, 8.5, 3.4), (4.8, 10.2, 2.2), (11.4, 10.0, 2.6)] {
        let s = s * (1.0 + k * 0.16);
        g.cut(8.0 + (x - 8.0) * (1.0 + k * 0.12), y - k * 0.6, s, s, r, &|x, y| n < 2 || Rng((x as u32 / 2) * 131 + y as u32 / 2 * 17 + 5).next() > k * 0.3 - 0.3);
    }
    g
}
/// A ring on water, seen from above.
pub fn ripple() -> Grid {
    let mut g = Grid::new(32, 32);
    for i in 0..120 { let (s, c) = (i as f32 / 120.0 * TAU).sin_cos(); g.dot(15.5 + s * 14.5, 15.5 + c * 14.5, 0xffffff); }
    g
}
/// A gull: standing, pecking, then three beats of its wings. Faces left.
pub fn gull(n: usize) -> Grid {
    let mut grid = Grid::new(20, 16);
    let g = &mut grid;
    let (body, wing, tip, beak) = (ramp(0xf2efe8), ramp(0x9aa4b4), hex(0x2c3140), hex(0xf0a63a));
    let (air, low) = (n > 1, (n == 1) as i32 as f32);
    if !air { for x in [9.0, 12.0] { g.rect(x, 12.0, 1, 3, beak); } }
    g.ball(11.0, 10.0, 5.0, 2.8, body);
    g.rect(15.0, 9.0, 4, 2, body[2]);
    g.rect(18.0, 9.0, 1, 2, tip);
    g.ball(6.0 - low, 7.0 + low * 4.0, 2.6, 2.4, body);
    g.rect(2.0 - low, 7.0 + low * 5.0, 2, 1, beak);
    g.set(5.0 - low, 6.0 + low * 4.0, tip);
    if air {
        let up = [-7.0, -1.0, 4.0][n - 2];
        for i in 0..8 { let t = i as f32; g.rect(9.0 + t * 0.9, 9.0 + up * t / 8.0, 4, 2, if i > 5 { tip } else { wing[3 - i / 3] }); }
    } else {
        g.ball(12.5, 9.5, 4.6, 2.0, wing);
        g.rect(16.0, 9.0, 3, 1, tip);
    }
    grid.outline()
}

/// Scope Creep: a heap of spilled ink that has swallowed everyone's sticky notes.
pub fn scope_creep(frame: usize) -> Grid {
    let mut grid = Grid::new(112, 96);
    let g = &mut grid;
    let mut r = Rng(7);
    let mut ink = ramp(0x3b2f63);
    (ink[4], ink[3]) = (hex(0x8577b8), hex(0x5f4f92));
    let mut deep = ramp(0x2a2450);
    (deep[4], deep[3]) = (hex(0x5f5596), hex(0x443a78));
    let fr = frame as f32;
    let wob = |i: f32| (fr * std::f32::consts::PI + i * 1.7).sin() * 1.2;
    // grasping limbs
    for (i, x0, x1, y1) in [(0.0, 30.0, 6.0, 52.0), (1.0, 82.0, 106.0, 46.0), (2.0, 36.0, 16.0, 78.0), (3.0, 78.0, 100.0, 80.0)] {
        for k in 0..34 {
            let t = k as f32 * 0.03;
            let s = 6.5 - t * 3.5;
            g.ball(x0 + (x1 - x0) * t, 66.0 + (y1 - 66.0) * t + (t * 5.0 + i + fr * 2.0).sin() * 4.0, s, s, deep);
        }
    }
    // the mass
    for i in 0..16 {
        let (x, y) = (26.0 + r.next() * 60.0, 70.0 + r.next() * 16.0 + wob(i as f32) * 0.5);
        let (rx, ry) = (9.0 + r.next() * 8.0, 8.0 + r.next() * 5.0);
        g.cut(x, y, rx, ry, deep, &|_, y| y < 93.0);
    }
    for (x, y, i, rx, ry) in [(56.0, 60.0, 1.0, 31.0, 30.0), (38.0, 44.0, 2.0, 16.0, 16.0), (76.0, 42.0, 3.0, 17.0, 17.0), (57.0, 32.0, 4.0, 19.0, 18.0)] {
        g.ball(x, y + wob(i), rx, ry, ink);
    }
    // horns of rolled-up plans
    let w4 = wob(4.0);
    for (x, y, dx) in [(42.0, 20.0, -5.0), (70.0, 18.0, 6.0)] {
        g.stroke(x, y + 4.0 + w4, x + dx, y - 13.0 + w4, 0xd8c8a0, 6);
        g.stroke(x, y + 4.0 + w4, x + dx, y - 13.0 + w4, 0xfff3cf, 2);
        g.bar(x - 1.0 + dx * 0.4, y - 4.0 + w4, 8, 2, 0xc4483e);
        g.bar(x + dx, y - 14.0 + w4, 6, 2, 0x7d6b4c);
    }
    // sticky notes, badly stuck
    for (i, (x, y, c)) in [(24.0, 62.0, 0xffd95a), (80.0, 60.0, 0xff9d7a), (30.0, 40.0, 0x8fe0d0), (84.0, 36.0, 0xf7f0d8), (40.0, 76.0, 0xffd95a), (70.0, 78.0, 0xa9d2ff), (60.0, 15.0, 0xff9d7a), (20.0, 80.0, 0xf7f0d8), (90.0, 76.0, 0x8fe0d0)].into_iter().enumerate() {
        let n = ramp(c);
        let yy = y + round(wob(i as f32)) as f32;
        g.rect(x, yy, 11, 10, n[2]);
        g.rect(x, yy, 11, 2, n[4]);
        g.rect(x + 8.0, yy + 8.0, 3, 2, n[1]);
        g.rect(x + 2.0, yy + 4.0, 7, 1, n[0]);
        g.rect(x + 2.0, yy + 6.0, 5, 1, n[0]);
    }
    // too many eyes
    for (i, (x, y, s)) in [(46.0, 34.0, 6.0), (67.0, 33.0, 7.0), (57.0, 22.0, 3.6), (36.0, 51.0, 3.4), (80.0, 51.0, 3.8), (57.0, 45.0, 3.0)].into_iter().enumerate() {
        let yy = y + w4;
        g.ball(x, yy, s + 1.4, s + 1.4, [ink[0]; 5]);
        if frame == 1 && i % 3 == 2 { continue; }
        g.orb(x, yy, s, s, 0xffd23f);
        g.disc(x + 1.0, yy + 1.0, s * 0.45, s * 0.75, 0x160f2c);
        g.dot(x - s * 0.4, yy - s * 0.4, 0xffffff);
    }
    // a grin with room for one more thing
    for x in -17i32..=17 {
        let (fx, q) = (57.0 + x as f32, (x * x) as f32);
        let top = 59.0 + (round(-q / 40.0) + round(wob(1.0)) + round(q / 26.0)) as f32;
        let depth = round(9.0 - q / 40.0);
        if depth > 0 { g.bar(fx, top, 1, depth, 0x160f2c); }
        if depth > 3 && (x + 40) % 6 < 4 { g.bar(fx, top, 1, 3, 0xfff6df); }
        if depth > 6 && (x + 43) % 7 < 4 { g.bar(fx, top + depth as f32 - 2.0, 1, 2, 0xe6d8bd); }
    }
    grid.outline()
}

/// A bug. An actual one, and nobody's friend: segments, bristles, too many legs. Faces right, at the party.
pub fn bug(frame: usize) -> Grid {
    let mut grid = Grid::new(56, 36);
    let g = &mut grid;
    let (hide, belly, head, pus) = (ramp(0x5d6632), ramp(0x8a7a4e), ramp(0x4a3a34), ramp(0xb9b04a));
    let (dark, slime, tooth) = (hex(0x1c1720), hex(0xc6e05a), hex(0xefe2b8));
    let wag = if frame == 1 { 1.0 } else { -1.0 };
    // legs: jointed, bristled, never quite in step
    for i in 0..6 {
        let x = 10.0 + i as f32 * 6.0;
        let k = if (i + frame) % 2 == 1 { 3.0 } else { -1.0 };
        let knee = 13.0 + (i % 2) as f32 * 2.0;
        g.line(x, 23.0, x + 5.0 + k, knee, dark, 2);
        g.line(x + 5.0 + k, knee, x + 8.0 + k * 1.5, 34.0, dark, 2);
        g.dot(x + 4.0 + k, knee - 1.0, 0x8a6b4a);
        g.set(x + 9.0 + k, 27.0, dark);
        g.set(x + 6.0 + k, 24.0, dark);
    }
    // a tail of pincers
    g.line(6.0, 20.0, 1.0, 14.0 + wag, dark, 2);
    g.line(6.0, 23.0, 0.0, 27.0 - wag, dark, 2);
    // plates, each sagging over the next
    for i in 0..5 {
        let x = 9.0 + i as f32 * 7.0;
        let y = 20.0 - (i as f32 / 4.0 * std::f32::consts::PI).sin() * 4.0 + if i % 2 == 1 { wag * 0.5 } else { 0.0 };
        g.ball(x, y + 4.0, 5.5, 5.0, belly);
        g.ball(x, y, 6.5, 6.5, hide);
        g.line(x + 4.0, y - 5.0, x + 5.0, y + 5.0, hide[0], 1);
        g.line(x - 1.0, y - 6.0, x - 2.0 + wag, y - 10.0, dark, 1);
        g.line(x + 2.0, y - 6.0, x + 3.0, y - 9.0, dark, 1);
    }
    for (x, y, r) in [(14.0, 15.0, 2.4), (24.0, 13.0, 3.0), (33.0, 17.0, 2.0)] {
        g.ball(x, y, r, r, pus);
        g.dot(x, y, 0xf3efb4);
    }
    // torn wings that will never fly
    for (x, l) in [(16.0, 9), (25.0, 11)] {
        for t in (0..l).filter(|t| t % 4 != 3) {
            let k = t as f32;
            g.rect(x - k * 1.3, 11.0 - k * 0.5 + wag * 0.4, 3, 1, hex(if t % 2 == 1 { 0x7d8a86 } else { 0xa8b0a0 }));
        }
    }
    // the head: low, wet, all mouth and eyes
    g.ball(44.0, 21.0, 8.0, 7.5, head);
    for (x, y, r) in [(43.0, 15.0, 2.6), (48.0, 17.0, 3.0), (40.0, 19.0, 1.8), (46.0, 21.0, 1.6), (51.0, 21.0, 1.4)] {
        g.orb(x, y, r, r, 0xd8402e);
        g.set(x + 1.0, y, dark);
        g.dot(x, y - 1.0, 0xffd0a8);
    }
    let gape = frame as f32 * 2.0;
    g.rect(47.0, 24.0, 6, 3 + frame as i32 * 2, dark);
    for x in [47.0, 49.0, 51.0] {
        g.set(x, 24.0, tooth);
        g.set(x + 1.0, 26.0 + gape, tooth);
    }
    g.line(48.0, 28.0 + gape, 54.0, 31.0 + gape, dark, 2); // mandibles
    g.line(54.0, 30.0 + gape, 52.0, 33.0, dark, 2);
    g.line(50.0, 22.0, 55.0, 25.0 - gape, dark, 2);
    g.rect(49.0, 28.0 + gape, 1, 4 + wag as i32, slime);
    g.rect(52.0, 27.0 + gape, 1, 3, slime);
    g.line(43.0, 13.0, 47.0, 3.0 + wag, dark, 1);
    g.line(46.0, 13.0, 53.0, 6.0 - wag, dark, 1);
    g.dot(48.0, 3.0 + wag, 0x8a6b4a);
    grid.outline()
}
