use crate::{
    engine::render3d::{
        FragmentShader, 
        shader::{
            FragmentInput, 
            Uniforms,
            DirectionalLight
        }
    }, 
    mafs::Vec3
};


pub struct UnlitFragmentShader;

impl FragmentShader for UnlitFragmentShader {
    fn run(&self, input: &FragmentInput, u: &Uniforms) -> Option<Vec3> {
        //model normal
        let model_normal = (u.normal_matrix.inverse() * input.normal.to_vec4(0.0)).to_vec3().normalize();

        Some(model_normal.abs()) // visualize normals as colors    
    }
}