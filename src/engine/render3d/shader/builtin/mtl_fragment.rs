use crate::{
    engine::render3d::{
        FragmentShader, 
        shader::{
            DirectionalLight, FragmentInput, Uniforms
        }
    }, 
    mafs::{Vec2, Vec3}
};


pub struct MtlTexturedFragmentShader;

impl FragmentShader for MtlTexturedFragmentShader {
    fn run(&self, input: &FragmentInput, u: &Uniforms) -> Option<Vec3> {
        if input.material_texture.is_none() {
            return Some(Vec3::new(1.0, 0.0, 1.0)); // magenta for missing texture
        }
        let uv_clamped = input.uv.clamp(Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0));

        let color = input.material_texture.as_ref().unwrap().uv(uv_clamped);

        if color.w < 0.5 {
            None // discard transparent fragments
        } else {
            let model_normal = (u.normal_matrix.inverse() * input.normal.to_vec4(0.0)).to_vec3().normalize();
            if model_normal.x.abs() > 0.5 {
                return Some(color.to_vec3() * Vec3::new(0.7, 0.7, 0.7)); // red for x-facing
            }

            if model_normal.z.abs() > 0.5 {
                return Some(color.to_vec3() * Vec3::new(0.85, 0.85, 0.85)); // red for x-facing
            }

            return Some(color.to_vec3())
        }
    }
}