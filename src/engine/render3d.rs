mod camera;
mod edge;
mod material;
mod model;
mod object3d;
pub mod shader;
mod vertex;
mod face;
mod mtl;

use std::collections::HashMap;
use std::hash::Hash;

pub use camera::Camera;
pub use edge::Edge;
pub use material::Material;
pub use model::Model;
pub use object3d::Object3D;
pub use shader::{FragmentShader, VertexShader};
pub use vertex::Vertex;
pub use face::Face;
pub use mtl::Mtl;

use crate::engine::Color;
use crate::engine::Display;
use crate::engine::GameObject;
use crate::engine::Scene3D;
use crate::engine::render3d::shader::DirectionalLight;
use crate::engine::render3d::shader::Sampler2D;
use crate::engine::render3d::shader::VertexOut;
use crate::mafs::Mat4;
use crate::mafs::Vec4;
use crate::mafs::{Vec2, Vec3};

enum Plane {
    Left,
    Right,
    Bottom,
    Top,
    Near,
    Far,
}

impl Plane {
    fn distance(&self, p: &Vec4) -> f32 {
        match self {
            Plane::Left => p.x + p.w,
            Plane::Right => p.w - p.x,
            Plane::Bottom => p.y + p.w,
            Plane::Top => p.w - p.y,
            Plane::Near => p.z + p.w,
            Plane::Far => p.w - p.z,
        }
    }

    fn inside(&self, p: &Vec4) -> bool {
        self.distance(p) >= 0.0
    }
}

pub struct Render3D {
    pixel_buffer: Vec<Vec3>,
    depth_buffer: Vec<f32>,
    sample_scale: usize,
}

impl Render3D {
    pub fn new() -> Self {
        Self {
            pixel_buffer: Vec::new(),
            depth_buffer: Vec::new(),
            sample_scale: 2,
        }
    }

    fn calculate_model_normals(vertices: &mut Vec<Vertex>, indices: &Vec<Face>) {
        for index in indices.iter() {
            let v0 = vertices[index.indices[0]];
            let v1 = vertices[index.indices[1]];
            let v2 = vertices[index.indices[2]];

            let edge1 = v1.position - v0.position;
            let edge2 = v2.position - v0.position;

            let normal = edge1.cross(edge2).normalize();

            vertices[index.indices[0]].normal = vertices[index.indices[0]].normal + normal;
            vertices[index.indices[1]].normal = vertices[index.indices[1]].normal + normal;
            vertices[index.indices[2]].normal = vertices[index.indices[2]].normal + normal;
        }

        for vertex in vertices.iter_mut() {
            vertex.normal = vertex.normal.normalize();
        }
    }

    pub fn load_obj(path: &str) -> (Vec<Vertex>, Vec<Face>, Vec<Sampler2D>) {
        let (models, materials) = tobj::load_obj(
            path,
            &tobj::LoadOptions {
                triangulate: true,
                single_index: true,
                ..Default::default()
            },
        )
        .expect("Failed to load OBJ");

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let mut material_map: HashMap<String, usize> = HashMap::new();
        let mut textures: Vec<Sampler2D> = Vec::new();


        for (i, mtl) in materials.unwrap().iter().enumerate() {
            textures.push(if let Some(diffuse_map) = &mtl.diffuse_texture {
                Sampler2D::from_tga(&format!("assets/{diffuse_map}")).expect("Failed to load texture")
            } else {
                Sampler2D {
                    data: vec![Vec4::new(1.0, 1.0, 1.0, 1.0)],
                    width: 1,
                    height: 1,
                }
            });
            material_map.insert(mtl.name.clone(), i);
        }



        for m in models {
            let mesh = &m.mesh;

            let has_normals = !mesh.normals.is_empty();
            let has_uvs = !mesh.texcoords.is_empty();

            let base_vertex_index = vertices.len(); // <-- IMPORTANT

            let vertex_count = mesh.positions.len() / 3;

            for i in 0..vertex_count {
                let position = Vec3::new(
                    mesh.positions[i * 3],
                    mesh.positions[i * 3 + 1],
                    mesh.positions[i * 3 + 2],
                );

                let normal = if has_normals {
                    Vec3::new(
                        mesh.normals[i * 3],
                        mesh.normals[i * 3 + 1],
                        mesh.normals[i * 3 + 2],
                    )
                } else {
                    Vec3::zero()
                };

                let uv = if has_uvs {
                    Vec2::new(mesh.texcoords[i * 2], mesh.texcoords[i * 2 + 1])
                } else {
                    Vec2::zero()
                };

                let color = Vec3::new(1.0, 1.0, 1.0);

                vertices.push(Vertex::new(position, normal, color, uv));
            }

            // Offset indices by base_vertex_index
            for i in 0..mesh.indices.len() / 3 {
                indices.push(Face{
                    indices: [
                        mesh.indices[i * 3] as usize + base_vertex_index,
                        mesh.indices[i * 3 + 1] as usize + base_vertex_index,
                        mesh.indices[i * 3 + 2] as usize + base_vertex_index,
                    ], 
                    material_id: mesh.material_id.unwrap_or(0) as usize
                });
            }

            if !has_normals {
                Render3D::calculate_model_normals(&mut vertices, &indices);
            }
        }

        (vertices, indices, textures)
    }

    fn lerp_vertex(a: &VertexOut, b: &VertexOut, t: f32) -> VertexOut {
        VertexOut {
            position: a.position.lerp(b.position, t),
            world_position: a.world_position.lerp(b.world_position, t),
            normal: a.normal.lerp(b.normal, t),
            uv: a.uv.lerp(b.uv, t),
        }
    }

    fn intersect(a: &VertexOut, b: &VertexOut, plane: &Plane) -> VertexOut {
        let da = plane.distance(&a.position);
        let db = plane.distance(&b.position);

        let t = da / (da - db);

        Render3D::lerp_vertex(a, b, t)
    }

    fn clip_polygon_against_plane(input: Vec<VertexOut>, plane: Plane) -> Vec<VertexOut> {
        let mut output = Vec::new();

        if input.is_empty() {
            return output;
        }

        let mut prev = input.last().unwrap();
        let mut prev_inside = plane.inside(&prev.position);

        for curr in &input {
            let curr_inside = plane.inside(&curr.position);

            match (prev_inside, curr_inside) {
                // inside → inside
                (true, true) => {
                    output.push(curr.clone());
                }

                // inside → outside
                (true, false) => {
                    let i = Render3D::intersect(prev, curr, &plane);
                    output.push(i);
                }

                // outside → inside
                (false, true) => {
                    let i = Render3D::intersect(prev, curr, &plane);
                    output.push(i);
                    output.push(curr.clone());
                }

                // outside → outside
                (false, false) => {}
            }

            prev = curr;
            prev_inside = curr_inside;
        }

        output
    }

    fn to_ndc(v: &VertexOut) -> Vec3 {
        Vec3::new(
            v.position.x / v.position.w,
            v.position.y / v.position.w,
            v.position.z / v.position.w,
        )
    }

    fn in_ndc(v: &Vec3) -> bool {
        v.x >= -1.0 && v.x <= 1.0 && v.y >= -1.0 && v.y <= 1.0 && v.z >= -1.0 && v.z <= 1.0
    }

    fn to_screen(ndc: Vec3, width: f32, height: f32) -> Vec2 {
        Vec2::new((ndc.x + 1.0) * 0.5 * width, (1.0 - ndc.y) * 0.5 * height)
    }

    fn is_top_left(p0: &Vec2, p1: &Vec2) -> bool {
        let dy = p1.y - p0.y;
        let dx = p1.x - p0.x;

        (dy > 0.0) || (dy == 0.0 && dx < 0.0)
    }

    pub fn draw_object(
        &mut self,
        (width, height): (usize, usize),
        object: &Object3D,
        scene: &Scene3D,
    ) {
        let model_matrix =
            Mat4::translation(object.position.x, object.position.y, object.position.z)
                * Mat4::rotation_x(object.rotation.x.to_radians())
                * Mat4::rotation_y(object.rotation.y.to_radians())
                * Mat4::rotation_z(object.rotation.z.to_radians())
                * Mat4::scale(object.scale.x, object.scale.y, object.scale.z);

        let view_matrix = Mat4::look_at(
            scene.camera.position,
            scene.camera.position + scene.camera.forward(),
            scene.camera.up,
        );

        let aspect_ratio = width as f32 / height as f32;

        let projection_matrix = Mat4::perspective(
            scene.camera.fov.to_radians(),
            aspect_ratio,
            scene.camera.near,
            scene.camera.far,
        );

        let uniforms = shader::Uniforms {
            model: model_matrix,
            normal_matrix: model_matrix.normal_matrix(),
            view: view_matrix,
            projection: projection_matrix,
            mvp: projection_matrix * view_matrix * model_matrix,

            color: Vec3::new(1.0, 1.0, 1.0),
            directional_light: scene.directional_light,
            samplers: object.material.textures.clone(),
        };

        //VERTEX SHADER
        let vertex_outs: Vec<VertexOut> = object
            .model
            .vertices
            .iter()
            .map(|v| object.material.vertex_shader.run(v, &uniforms))
            .collect();

        //RASTERIZATION + FRAGMENT SHADER
        for tri in object.model.indices.iter() {
            let v0 = &vertex_outs[tri.indices[0]];
            let v1 = &vertex_outs[tri.indices[1]];
            let v2 = &vertex_outs[tri.indices[2]];

            //CLIPPING
            let mut poly = vec![v0.clone(), v1.clone(), v2.clone()];

            for plane in [
                Plane::Left,
                Plane::Right,
                Plane::Bottom,
                Plane::Top,
                Plane::Near,
                Plane::Far,
            ] {
                poly = Render3D::clip_polygon_against_plane(poly, plane);
                if poly.is_empty() {
                    break;
                }
            }

            if poly.len() < 3 {
                continue;
            }

            for i in 1..poly.len() - 1 {
                let v0 = &poly[0];
                let v1 = &poly[i];
                let v2 = &poly[i + 1];

                // NOW do to_ndc + rasterization

                let n0 = Render3D::to_ndc(v0);
                let n1 = Render3D::to_ndc(v1);
                let n2 = Render3D::to_ndc(v2);

                let p0 = Render3D::to_screen(n0, width as f32, height as f32);
                let p1 = Render3D::to_screen(n1, width as f32, height as f32);
                let p2 = Render3D::to_screen(n2, width as f32, height as f32);

                let e0 = Edge::new(&p1, &p2);
                let e1 = Edge::new(&p2, &p0);
                let e2 = Edge::new(&p0, &p1);

                let e0_top_left = Render3D::is_top_left(&p1, &p2);
                let e1_top_left = Render3D::is_top_left(&p2, &p0);
                let e2_top_left = Render3D::is_top_left(&p0, &p1);

                let area = Edge::edge(&Edge::new(&p0, &p1), &p2);

                if area <= 0.0 {
                    continue;
                }

                let min = Vec2::new(p0.x.min(p1.x).min(p2.x), p0.y.min(p1.y).min(p2.y));
                let max = Vec2::new(p0.x.max(p1.x).max(p2.x), p0.y.max(p1.y).max(p2.y));

                for y in min.y as usize..=max.y as usize {
                    for x in min.x as usize..=max.x as usize {
                        let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);

                        let w0 = Edge::edge(&e0, &p);
                        let w1 = Edge::edge(&e1, &p);
                        let w2 = Edge::edge(&e2, &p);

                        if (w0 > 0.0 || (w0 == 0.0 && e0_top_left))
                            && (w1 > 0.0 || (w1 == 0.0 && e1_top_left))
                            && (w2 > 0.0 || (w2 == 0.0 && e2_top_left))
                        {
                            let alpha = w0 / area;
                            let beta = w1 / area;
                            let gamma = w2 / area;

                            let w0 = alpha / v0.position.w;
                            let w1 = beta / v1.position.w;
                            let w2 = gamma / v2.position.w;

                            let sum = w0 + w1 + w2;

                            let w0 = w0 / sum;
                            let w1 = w1 / sum;
                            let w2 = w2 / sum;

                            let z = w0 * v0.position.z + w1 * v1.position.z + w2 * v2.position.z;

                            let idx = (y as usize) * width + (x as usize);
                            if z < self.depth_buffer[idx] {
                                let interpolated_position = v0.world_position * w0
                                    + v1.world_position * w1
                                    + v2.world_position * w2;
                                let interpolated_normal =
                                    v0.normal * w0 + v1.normal * w1 + v2.normal * w2;
                                let interpolated_uv = v0.uv * w0 + v1.uv * w1 + v2.uv * w2;

                                let fragment_input = shader::FragmentInput {
                                    position: interpolated_position,
                                    normal: interpolated_normal.normalize(),
                                    uv: interpolated_uv,
                                    depth: z,
                                    material_texture: object.model.model_textures.get(tri.material_id).cloned(),
                                };
                                //FRAGMENT SHADER
                                let color = object
                                    .material
                                    .fragment_shader
                                    .run(&fragment_input, &uniforms);

                                if color.is_none() {
                                    continue; // discard fragment
                                }

                                self.pixel_buffer[idx] = color.unwrap();
                                self.depth_buffer[idx] = z;

                            }
                        }
                    }
                }
            }
        }
    }

    pub fn render_scene(&mut self, scene: &Scene3D, display: &mut Display) {
        let height = display.height * 2 * self.sample_scale;
        let width = display.width * self.sample_scale;

        self.pixel_buffer = vec![Vec3::new(0.5451, 0.8431, 0.8941); width * height];
        self.depth_buffer = vec![f32::INFINITY; width * height];

        display.set_area_bg(0, 0, display.width, display.height, Color::rgb(0, 0, 0));
        display.set_area_fg(0, 0, display.width, display.height, Color::rgb(0, 0, 0));

        for object in scene.objects.iter() {
            self.draw_object((width, height), object, &scene);
        }

        for y in 0..(height / self.sample_scale) {
            for x in 0..(width / self.sample_scale) {
                let mut color = Vec3::zero();
                for sy in 0..self.sample_scale {
                    for sx in 0..self.sample_scale {
                        let idx = ((y * self.sample_scale + sy) * width
                            + (x * self.sample_scale + sx))
                            as usize;
                        color = color + self.pixel_buffer[idx];
                    }
                }
                color = color / (self.sample_scale * self.sample_scale) as f32;

                if color == Vec3::zero() {
                    continue;
                }

                display.set_subpixel(
                    x as usize,
                    y as usize,
                    Color::rgb(
                        (color.x.clamp(0.0, 1.0) * 255.0) as u8,
                        (color.y.clamp(0.0, 1.0) * 255.0) as u8,
                        (color.z.clamp(0.0, 1.0) * 255.0) as u8,
                    ),
                );
            }
        }
    }
}
