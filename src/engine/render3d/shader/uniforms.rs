use crate::{
    engine::render3d::shader::DirectionalLight, 
    mafs::{Mat4, Vec3}
};


pub struct Uniforms {
    pub model: Mat4,
    pub view: Mat4,
    pub projection: Mat4,
    pub mvp: Mat4,

    pub color: Vec3,
    pub directional_light: DirectionalLight,    
}
