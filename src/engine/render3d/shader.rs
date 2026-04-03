pub mod builtin;
mod uniforms;
mod vertex_out;
mod fragment_in;
mod directional_light;
mod sampler2d;

pub use uniforms::Uniforms;
pub use vertex_out::VertexOut;
pub use fragment_in::FragmentInput;
pub use directional_light::DirectionalLight;
pub use sampler2d::Sampler2D;

use crate::mafs::{Vec2, Vec3, Vec4, Mat4};
use crate::engine::render3d::Vertex;

pub trait VertexShader: Send + Sync {
    fn run(&self, v: &Vertex, u: &Uniforms) -> VertexOut;
}

pub trait FragmentShader: Send + Sync {
    fn run(&self, input: &FragmentInput, u: &Uniforms) -> Option<Vec3>;
}
