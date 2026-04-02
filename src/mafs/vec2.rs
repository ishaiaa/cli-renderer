use std::ops::{Add, Sub, Mul, Div, Neg};
use crate::mafs::{Vec3, Vec4};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self {x,y}
    }

    pub fn zero() -> Self {
        Self {x:0.0, y:0.0}
    }

    pub fn from_vec3(v: Vec3) -> Self {
        Self {x:v.x, y:v.y}
    }

    pub fn to_vec3(self, z: f32) -> Vec3 {
        Vec3::new(self.x, self.y, z)
    }

    pub fn from_vec4(v: Vec4) -> Self {
        Self {x:v.x, y:v.y}
    }

    pub fn to_vec4(self, z: f32, w: f32) -> Vec4 {
        Vec4::new(self.x, self.y, z, w)
    }

    pub fn min(a: Vec2, b: Vec2) -> Vec2 {
        Vec2::new(
            a.x.min(b.x),
            a.y.min(b.y)
        )
    }

    pub fn max(a: Vec2, b: Vec2) -> Vec2 {
        Vec2::new(
            a.x.max(b.x),
            a.y.max(b.y)
        )
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn cross(self, other: Vec2) -> f32 {
        self.x*other.y - self.y*other.x
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(self) -> Vec2 {
        let len = self.length();
        if len < 1e-6 {
            return Vec2::zero();
        }
        self / len
    }

    pub fn lerp(self, other: Vec2, t: f32) -> Vec2 {
        self * (1.0 - t) + other * t
    }

    pub fn clamp(self, min: Vec2, max: Vec2) -> Vec2 {
        Vec2::new(
            self.x.max(min.x).min(max.x),
            self.y.max(min.y).min(max.y)
        )
    }
}

// v1 + v2
impl Add for Vec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y
        }
    }
}

// v1 - v2
impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y
        }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;

    fn mul(self, scalar: f32) -> Self {
        Self {
            x: self.x * scalar,
            y: self.y * scalar
        }
    }
}

// Vec2 * Vec2 (component-wise)
impl Mul for Vec2 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self {
            x: self.x * other.x,
            y: self.y * other.y
        }
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;

    fn div(self, scalar: f32) -> Self {
        Self {
            x: self.x / scalar,
            y: self.y / scalar
        }
    }
}

impl Div for Vec2 {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        Self {
            x: self.x / other.x,
            y: self.y / other.y
        }
    }
}

impl Neg for Vec2 {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y
        }
    }
}