use crate::{engine::render3d::shader::Sampler2D, mafs::{Vec2, Vec3}};

pub struct FragmentInput {
    pub normal: Vec3,
    pub uv: Vec2,
    pub position: Vec3, // optional (world or view space)
    pub depth: f32,
    pub material_texture: Option<Sampler2D>,
}