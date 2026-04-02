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
    fn run(&self, input: &FragmentInput, u: &Uniforms) -> Option<Vec3> {
        let light = &u.directional_light;

        let normal = input.normal.normalize();

        let light_dir = -light.direction.normalize();


        //model normal
        let model_normal = (u.normal_matrix.inverse() * input.normal.to_vec4(0.0)).to_vec3().normalize();

        // Diffuse
        let diff = normal.dot(light_dir).max(0.0);
        // let base_color = u.color;
        let base_color = model_normal.abs(); // visualize normals as colors
        // let base_color = input.uv.to_vec3(0.0); // visualize normals as colors
        let diffuse = base_color * diff * light.intensity;
        
        // ambient
        let ambient_strength = 0.2;
        let ambient = base_color * ambient_strength;
        
        let color = ambient + diffuse;

        Some(color * light.color)
    }
}