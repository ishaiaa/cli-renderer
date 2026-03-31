use crate::engine::render3d::{VertexShader, FragmentShader};

pub struct Material {
    pub vertex_shader: Box<dyn VertexShader>,
    pub fragment_shader: Box<dyn FragmentShader>,
}

impl Material {
    pub fn new(vertex_shader: Box<dyn VertexShader>, fragment_shader: Box<dyn FragmentShader>) -> Self {
        Self {
            vertex_shader,
            fragment_shader,
        }
    }

    pub fn default() -> Self {
        Self {
            vertex_shader: Box::new(crate::engine::render3d::shader::builtin::basic_vertex::BasicVertexShader),
            fragment_shader: Box::new(crate::engine::render3d::shader::builtin::basic_fragment::BasicFragmentShader),
        }
    }
}