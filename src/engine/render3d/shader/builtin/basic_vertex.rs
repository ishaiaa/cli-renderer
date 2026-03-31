use crate::engine::render3d::{
    Vertex, 
    VertexShader, 
    shader::{Uniforms, VertexOut}
};

pub struct BasicVertexShader;

impl VertexShader for BasicVertexShader {
    fn run(&self, v: &Vertex, u: &Uniforms) -> VertexOut {
        // Convert position to vec4
        let local_pos = v.position.to_vec4(1.0);

        // world position (model space → world space)
        let world_pos = (u.model * local_pos).to_vec3();

        // Clip space position
        let clip_pos = u.mvp * local_pos;

        // Transform normal (model space → world space)
        let world_normal = (u.model * v.normal.to_vec4(0.0)).to_vec3().normalize();

        VertexOut {
            position: clip_pos,
            world_position: world_pos,
            normal: world_normal,
            uv: v.uv,
        }
    }
}