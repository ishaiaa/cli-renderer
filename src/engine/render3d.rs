mod camera;
mod edge;
mod material;
mod model;
mod object3d;
pub mod shader;
mod vertex;

pub use camera::Camera;
pub use edge::Edge;
pub use material::Material;
pub use model::Model;
pub use object3d::Object3D;
pub use shader::{FragmentShader, VertexShader};
pub use vertex::Vertex;

use crossterm::style::Color;

use crate::engine::Display;
use crate::engine::GameObject;
use crate::engine::Scene3D;
use crate::engine::render3d::shader::DirectionalLight;
use crate::engine::render3d::shader::VertexOut;
use crate::mafs::Mat4;
use crate::mafs::{Vec2, Vec3};

pub struct Render3D {
    depth_buffer: Vec<f32>,
}

impl Render3D {
    pub fn new() -> Self {
        Self {
            depth_buffer: Vec::new(),
        }
    }

    fn calculate_model_normals(vertices: &mut Vec<Vertex>, indices: &Vec<[usize; 3]>) {
        for index in indices.iter() {
            let v0 = vertices[index[0]];
            let v1 = vertices[index[1]];
            let v2 = vertices[index[2]];

            let edge1 = v1.position - v0.position;
            let edge2 = v2.position - v0.position;

            let normal = edge1.cross(edge2).normalize();

            vertices[index[0]].normal = vertices[index[0]].normal + normal;
            vertices[index[1]].normal = vertices[index[1]].normal + normal;
            vertices[index[2]].normal = vertices[index[2]].normal + normal;
        }

        for vertex in vertices.iter_mut() {
            vertex.normal = vertex.normal.normalize();
        }
    }

    pub fn load_obj(path: &str) -> (Vec<Vertex>, Vec<[usize; 3]>) {
        let (models, _) =
            tobj::load_obj(path, &tobj::LoadOptions::default()).expect("Failed to load OBJ");

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for m in models {
            let mesh = &m.mesh;

            let has_normals = !mesh.normals.is_empty();
            let has_uvs = !mesh.texcoords.is_empty();

            // Build vertices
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

            // Build indices
            for i in 0..mesh.indices.len() / 3 {
                indices.push([
                    mesh.indices[i * 3] as usize,
                    mesh.indices[i * 3 + 1] as usize,
                    mesh.indices[i * 3 + 2] as usize,
                ]);
            }

            if !has_normals {
                Render3D::calculate_model_normals(&mut vertices, &indices);
            }
        }

        (vertices, indices)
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

    pub fn draw_object(&mut self, display: &mut Display, object: &Object3D, scene: &Scene3D) {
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

        let projection_matrix = Mat4::perspective(
            scene.camera.fov.to_radians(),
            display.aspect_ratio(true),
            scene.camera.near,
            scene.camera.far,
        );

        let uniforms = shader::Uniforms {
            model: model_matrix,
            view: view_matrix,
            projection: projection_matrix,
            mvp: projection_matrix * view_matrix * model_matrix,

            color: Vec3::new(1.0, 1.0, 1.0),
            directional_light: scene.directional_light,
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
            let v0 = &vertex_outs[tri[0]];
            let v1 = &vertex_outs[tri[1]];
            let v2 = &vertex_outs[tri[2]];

            let n0 = Render3D::to_ndc(v0);
            let n1 = Render3D::to_ndc(v1);
            let n2 = Render3D::to_ndc(v2);

            if !Render3D::in_ndc(&n0) || !Render3D::in_ndc(&n1) || !Render3D::in_ndc(&n2) {
                continue; // just skip for now
            }

            let p0 = Render3D::to_screen(n0, display.width as f32, display.height as f32 * 2.0);
            let p1 = Render3D::to_screen(n1, display.width as f32, display.height as f32 * 2.0);
            let p2 = Render3D::to_screen(n2, display.width as f32, display.height as f32 * 2.0);

            let e0 = Edge::new(&p0, &p1);
            let e1 = Edge::new(&p1, &p2);
            let e2 = Edge::new(&p2, &p0);

            let area = Edge::edge(&Edge::new(&p0, &p1), &p2);

            if area <= 0.0 {
                continue;
            }

            let min = Vec2::new(p0.x.min(p1.x).min(p2.x), p0.y.min(p1.y).min(p2.y));
            let max = Vec2::new(p0.x.max(p1.x).max(p2.x), p0.y.max(p1.y).max(p2.y));

            for y in min.y as usize..=max.y as usize {
                for x in min.x as usize..=max.x as usize {
                    let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);

                    let w0 = Edge::edge(&Edge::new(&p1, &p2), &p);
                    let w1 = Edge::edge(&Edge::new(&p2, &p0), &p);
                    let w2 = Edge::edge(&Edge::new(&p0, &p1), &p);

                    if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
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

                        let z = w0 * n0.z + w1 * n1.z + w2 * n2.z;

                        let idx = (y as usize) * display.width + (x as usize);
                        if z < self.depth_buffer[idx] {
                            self.depth_buffer[idx] = z;
                            let interpolated_position =
                                v0.world_position * w0 + v1.world_position * w1 + v2.world_position * w2;
                            let interpolated_normal =
                                v0.normal * w0 + v1.normal * w1 + v2.normal * w2;
                            let interpolated_uv = v0.uv * w0 + v1.uv * w1 + v2.uv * w2;

                            let fragment_input = shader::FragmentInput {
                                position: interpolated_position,
                                normal: interpolated_normal.normalize(),
                                uv: interpolated_uv,
                                depth: z,
                            };
                            //FRAGMENT SHADER
                            let color = object
                                .material
                                .fragment_shader
                                .run(&fragment_input, &uniforms);

                            display.set_subpixel(
                                x as usize,
                                y as usize,
                                Color::Rgb {
                                    r: (color.x.clamp(0.0, 1.0) * 255.0) as u8,
                                    g: (color.y.clamp(0.0, 1.0) * 255.0) as u8,
                                    b: (color.z.clamp(0.0, 1.0) * 255.0) as u8,
                                },
                            );
                        }
                    }
                }
            }
        }
    }

    pub fn render_scene(&mut self, scene: &Scene3D, display: &mut Display) {
        self.depth_buffer = vec![f32::INFINITY; display.width * display.height * 2];

        display.set_area_bg(0, 0, display.width, display.height, Color::Black);
        display.set_area_fg(0, 0, display.width, display.height, Color::Black);

        for object in scene.objects.iter() {
            self.draw_object(display, object, &scene);
        }
    }
}
