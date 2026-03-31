use crate::{
    engine::render3d::{Model, Material}, 
    mafs::Vec3
};

pub struct Object3D {
    pub model: Model,
    pub material: Material,
    pub position: Vec3,
    pub scale: Vec3,
    pub rotation: Vec3, // (x,y,z)
}

impl Object3D {
    pub fn new(model: Model, position: Vec3, material: Material) -> Self {
        Self {
            model,
            position,
            material,
            scale: Vec3::new(1.0, 1.0, 1.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
        }
    }
}