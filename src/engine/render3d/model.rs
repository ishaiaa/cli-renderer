use crate::{
    engine::render3d::{Face, Vertex, shader::Sampler2D}, 
    mafs::Vec3
};

pub struct Model {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<Face>,
    pub model_textures: Vec<Sampler2D>,
}

impl Model {
    pub fn new((vertices, indices, textures): (Vec<Vertex>, Vec<Face>, Vec<Sampler2D>)) -> Self {
        let mut self_return = Self {
            vertices,
            indices,
            model_textures: textures,
        };

        self_return.center();

        self_return
    }

    pub fn center(&mut self) {
        let mut min = self.vertices[0].position;
        let mut max = self.vertices[0].position;
    
        for v in self.vertices.iter() {
            min.x = min.x.min(v.position.x);
            min.y = min.y.min(v.position.y);
            min.z = min.z.min(v.position.z);
    
            max.x = max.x.max(v.position.x);
            max.y = max.y.max(v.position.y);
            max.z = max.z.max(v.position.z);
        }
    
        let center = (min + max) * 0.5;
    
        for v in self.vertices.iter_mut() {
            v.position = v.position - center;
        }
    }
}