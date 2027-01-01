//! Just enough vector maths.
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { self * -1.0 } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn unit(self) -> V3 { self * (1.0 / self.len().max(1e-9)) }
    pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
    pub fn arr(self) -> [f32; 3] { [self.x, self.y, self.z] }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Columns of a rotation and scale, then a position.
#[derive(Clone, Copy, Debug)]
pub struct Pose3 { pub x: V3, pub y: V3, pub z: V3, pub at: V3 }
impl Pose3 {
    pub const ID: Pose3 = Pose3 { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 1.0, 0.0), z: v3(0.0, 0.0, 1.0), at: v3(0.0, 0.0, 0.0) };
    pub fn at(x: f32, y: f32, z: f32) -> Self { Self { at: v3(x, y, z), ..Self::ID } }
    pub fn scale(x: f32, y: f32, z: f32) -> Self { Self { x: v3(x, 0.0, 0.0), y: v3(0.0, y, 0.0), z: v3(0.0, 0.0, z), at: V3::default() } }
    pub fn rot_x(a: f32) -> Self { let (s, c) = a.sin_cos(); Self { y: v3(0.0, c, s), z: v3(0.0, -s, c), ..Self::ID } }
    pub fn rot_y(a: f32) -> Self { let (s, c) = a.sin_cos(); Self { x: v3(c, 0.0, -s), z: v3(s, 0.0, c), ..Self::ID } }
    pub fn rot_z(a: f32) -> Self { let (s, c) = a.sin_cos(); Self { x: v3(c, s, 0.0), y: v3(-s, c, 0.0), ..Self::ID } }
    pub fn turn(self, v: V3) -> V3 { self.x * v.x + self.y * v.y + self.z * v.z }
    pub fn point(self, v: V3) -> V3 { self.turn(v) + self.at }
    /// Apply `o` first, then `self`.
    pub fn then(self, o: Pose3) -> Self { Self { x: self.turn(o.x), y: self.turn(o.y), z: self.turn(o.z), at: self.point(o.at) } }
}

/// Column-major, for clip space with depth from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct M4(pub [f32; 16]);
impl M4 {
    pub fn mul(&self, o: &M4) -> M4 {
        M4(std::array::from_fn(|i| (0..4).map(|k| self.0[k * 4 + i % 4] * o.0[i / 4 * 4 + k]).sum()))
    }
    pub fn perspective(fov_deg: f32, aspect: f32, near: f32, far: f32) -> M4 {
        let f = 1.0 / (fov_deg.to_radians() / 2.0).tan();
        let k = far / (near - far);
        M4([f / aspect, 0.0, 0.0, 0.0, 0.0, f, 0.0, 0.0, 0.0, 0.0, k, -1.0, 0.0, 0.0, near * k, 0.0])
    }
    pub fn ortho(w: f32, h: f32, near: f32, far: f32) -> M4 {
        let k = 1.0 / (near - far);
        M4([1.0 / w, 0.0, 0.0, 0.0, 0.0, 1.0 / h, 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, near * k, 1.0])
    }
    /// A camera at `eye` with these axes (z points backwards, out of the picture).
    pub fn view(eye: V3, x: V3, y: V3, z: V3) -> M4 {
        M4([x.x, y.x, z.x, 0.0, x.y, y.y, z.y, 0.0, x.z, y.z, z.z, 0.0, -x.dot(eye), -y.dot(eye), -z.dot(eye), 1.0])
    }
}
/// Right, up and back for someone at `eye` looking at `target`.
pub fn axes(eye: V3, target: V3) -> (V3, V3, V3) {
    let z = (eye - target).unit();
    let x = v3(0.0, 1.0, 0.0).cross(z).unit();
    (x, z.cross(x), z)
}
