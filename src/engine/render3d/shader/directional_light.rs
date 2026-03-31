use crate::mafs::Vec3;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct DirectionalLight {
    pub direction: Vec3, // normalized
    pub color: Vec3,
    pub intensity: f32,
}
