use crate::mafs::{Vec3, Vec2};

pub struct FragmentInput {
    pub normal: Vec3,
    pub uv: Vec2,
    pub position: Vec3, // optional (world or view space)
    pub depth: f32,
}