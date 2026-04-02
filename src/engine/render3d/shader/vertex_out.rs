use crate::mafs::{Vec2, Vec3, Vec4};


#[derive(Debug, Copy, Clone, PartialEq)]
pub struct VertexOut {
    pub position: Vec4, // clip space position

    // varyings (interpolated across triangle)
    pub world_position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
}
