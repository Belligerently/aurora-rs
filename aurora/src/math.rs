//! Vectors, matrices and the float functions `core` leaves out (the ARM9 has
//! no FPU, so these run in software: fine for the dozens a frame needs).

use crate::sys;
use core::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub const PI: f32 = core::f32::consts::PI;

/// Degrees to radians.
pub fn deg(degrees: f32) -> f32 {
    degrees * (PI / 180.0)
}
pub fn sin(x: f32) -> f32 {
    unsafe { sys::sinf(x) }
}
pub fn cos(x: f32) -> f32 {
    unsafe { sys::cosf(x) }
}
pub fn tan(x: f32) -> f32 {
    unsafe { sys::tanf(x) }
}
pub fn atan2(y: f32, x: f32) -> f32 {
    unsafe { sys::atan2f(y, x) }
}
pub fn sqrt(x: f32) -> f32 {
    unsafe { sys::sqrtf(x) }
}
pub fn pow(x: f32, y: f32) -> f32 {
    unsafe { sys::powf(x, y) }
}
pub fn floor(x: f32) -> f32 {
    unsafe { sys::floorf(x) }
}
pub fn ceil(x: f32) -> f32 {
    unsafe { sys::ceilf(x) }
}
/// The remainder of `x / y`, with the sign of `x`.
pub fn fmod(x: f32, y: f32) -> f32 {
    unsafe { sys::fmodf(x, y) }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A point or direction. +Y is up.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn vec3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub const ZERO: Vec3 = vec3(0.0, 0.0, 0.0);
    pub const ONE: Vec3 = vec3(1.0, 1.0, 1.0);
    pub const UP: Vec3 = vec3(0.0, 1.0, 0.0);

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        vec3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self + (o - self) * t
    }
    pub fn length(self) -> f32 {
        unsafe { sys::vec3_length(self) }
    }
    /// Length 1, or (0, 1, 0) for a zero vector.
    pub fn normalize(self) -> Vec3 {
        unsafe { sys::vec3_normalize(self) }
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        vec3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        vec3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        vec3(self.x * s, self.y * s, self.z * s)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        vec3(-self.x, -self.y, -self.z)
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o
    }
}
impl MulAssign<f32> for Vec3 {
    fn mul_assign(&mut self, s: f32) {
        *self = *self * s
    }
}

/// A transform. Row-major (`m[row][column]`); `a * b` applies `b` first, then `a`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mat4 {
    pub m: [[f32; 4]; 4],
}

impl Default for Mat4 {
    fn default() -> Mat4 {
        Mat4::IDENTITY
    }
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4 { m: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]] };

    pub fn translate(v: Vec3) -> Mat4 {
        unsafe { sys::mat4_translate(v.x, v.y, v.z) }
    }
    pub fn scale(v: Vec3) -> Mat4 {
        unsafe { sys::mat4_scale(v.x, v.y, v.z) }
    }
    /// Turns counterclockwise looking down the axis towards the origin.
    pub fn rotate_x(radians: f32) -> Mat4 {
        unsafe { sys::mat4_rotate_x(radians) }
    }
    pub fn rotate_y(radians: f32) -> Mat4 {
        unsafe { sys::mat4_rotate_y(radians) }
    }
    pub fn rotate_z(radians: f32) -> Mat4 {
        unsafe { sys::mat4_rotate_z(radians) }
    }
    pub fn rotate(axis: Vec3, radians: f32) -> Mat4 {
        unsafe { sys::mat4_rotate(axis, radians) }
    }
    /// Scaled, then turned by `rotation.z` (roll), `.x` (pitch) and `.y`
    /// (yaw), in radians, then moved to `position`.
    pub fn transform(position: Vec3, rotation: Vec3, scale: Vec3) -> Mat4 {
        unsafe { sys::mat4_transform(position, rotation, scale) }
    }
    /// The inverse of a transform made of moves, turns and scales.
    pub fn inverse(self) -> Mat4 {
        unsafe { sys::mat4_inverse(self) }
    }
    /// A point through the transform.
    pub fn apply(self, p: Vec3) -> Vec3 {
        unsafe { sys::mat4_apply(self, p) }
    }
    /// A direction through it, ignoring the move.
    pub fn apply_dir(self, d: Vec3) -> Vec3 {
        unsafe { sys::mat4_apply_dir(self, d) }
    }
    /// Where the transform moves the origin to.
    pub fn position(&self) -> Vec3 {
        vec3(self.m[0][3], self.m[1][3], self.m[2][3])
    }
}

impl Mul for Mat4 {
    type Output = Mat4;
    fn mul(self, o: Mat4) -> Mat4 {
        unsafe { sys::mat4_mul(self, o) }
    }
}
