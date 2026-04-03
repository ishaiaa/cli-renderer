use crate::{engine::render3d::shader::VertexOut, mafs::Vec2};

#[derive(Debug, Clone)]
pub struct ScreenTriangle {
    pub v0: VertexOut,
    pub v1: VertexOut,
    pub v2: VertexOut,
    pub p0: Vec2,
    pub p1: Vec2,
    pub p2: Vec2,
    pub material_id: usize,
}