pub mod builtin;
mod uniforms;
mod vertex_out;
mod fragment_in;
mod directional_light;

pub use uniforms::Uniforms;
pub use vertex_out::VertexOut;
pub use fragment_in::FragmentInput;
pub use directional_light::DirectionalLight;

use crate::mafs::{Vec2, Vec3, Vec4, Mat4};
use crate::engine::render3d::Vertex;

pub trait VertexShader {
    fn run(&self, v: &Vertex, u: &Uniforms) -> VertexOut;
}

pub trait FragmentShader {
    fn run(&self, input: &FragmentInput, u: &Uniforms) -> Vec3;
}
