use std::ops::{Add, Sub, Mul, Div, Neg};
use crate::mafs::{Vec2, Vec3};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    #[inline(always)]
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self {x,y,z,w}
    }

    #[inline(always)]
    pub fn zero() -> Self {
        Self {x:0.0, y:0.0, z:0.0, w:0.0}
    }

    #[inline(always)]
    pub fn from_vec3(v: Vec3, w: f32) -> Self {
        Self {x:v.x, y:v.y, z:v.z, w}
    }

    #[inline(always)]
    pub fn to_vec3(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    #[inline(always)]
    pub fn from_vec2(v: Vec2, z: f32, w: f32) -> Self {
        Self {x:v.x, y:v.y, z, w}
    }

    #[inline(always)]
    pub fn to_vec2(self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    #[inline(always)]
    pub fn min(a: Vec4, b: Vec4) -> Vec4 {
        Vec4::new(
            a.x.min(b.x),
            a.y.min(b.y),
            a.z.min(b.z),
            a.w.min(b.w)
        )
    }

    #[inline(always)]
    pub fn max(a: Vec4, b: Vec4) -> Vec4 {
        Vec4::new(
            a.x.max(b.x),
            a.y.max(b.y),
            a.z.max(b.z),
            a.w.max(b.w)
        )
    }

    #[inline(always)]
    pub fn dot(self, other: Vec4) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    #[inline(always)]
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt()
    }

    #[inline(always)]
    pub fn normalize(self) -> Vec4 {
        let len = self.length();

        if len < 1e-6 {
            return Vec4::zero();
        }
        self / len
    }

    #[inline(always)]
    pub fn lerp(self, other: Vec4, t: f32) -> Vec4 {
        self * (1.0 - t) + other * t
    }
}

// v1 + v2
impl Add for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w,
        }
    }
}

// v1 - v2
impl Sub for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
            w: self.w - other.w,
        }
    }
}

impl Mul<f32> for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn mul(self, scalar: f32) -> Self {
        Self {
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
            w: self.w * scalar,
        }
    }
}

// Vec4 * Vec4 (component-wise)
impl Mul for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
            w: self.w * other.w,
        }
    }
}

impl Div<f32> for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn div(self, scalar: f32) -> Self {
        Self {
            x: self.x / scalar,
            y: self.y / scalar,
            z: self.z / scalar,
            w: self.w / scalar,
        }
    }
}

impl Div for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self {
            x: self.x / other.x,
            y: self.y / other.y,
            z: self.z / other.z,
            w: self.w / other.w,
        }
    }
}

impl Neg for Vec4 {
    type Output = Self;

    #[inline(always)]
    fn neg(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }
}