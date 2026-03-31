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


pub struct BasicFragmentShader;

impl FragmentShader for BasicFragmentShader {
    fn run(&self, input: &FragmentInput, u: &Uniforms) -> Vec3 {
        let light = &u.directional_light;

        // Ensure normalization (safe even if already normalized)
        let normal = input.normal.normalize();

        // Direction from fragment → light
        let light_dir = -light.direction.normalize();

        

        // Diffuse (Lambert)
        let diff = normal.dot(light_dir).max(0.0);

        let base_color = u.color;

        let diffuse = base_color * diff * light.intensity;
        
        // ambient (constant light)
        let ambient_strength = 0.2; // tweak this
        let ambient = base_color * ambient_strength;
        
        // combine
        let color = ambient + diffuse;

        // apply light color
        color * light.color
    }
}