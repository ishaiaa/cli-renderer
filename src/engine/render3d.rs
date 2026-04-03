mod camera;
mod edge;
mod face;
mod material;
mod model;
mod mtl;
mod object3d;
mod screen_triangle;
pub mod shader;
mod vertex;

use core::f32;
use rayon::prelude::*;
use std::collections::HashMap;
use std::hash::Hash;
use std::path::{Path, PathBuf};


pub use camera::Camera;
pub use edge::Edge;
pub use face::Face;
pub use material::Material;
pub use model::Model;
pub use mtl::Mtl;
pub use object3d::Object3D;
pub use screen_triangle::ScreenTriangle;
pub use shader::{FragmentShader, VertexShader};
pub use vertex::Vertex;

use crate::engine::Color;
use crate::engine::Display;
use crate::engine::GameObject;
use crate::engine::Scene3D;
use crate::engine::render3d::shader::DirectionalLight;
use crate::engine::render3d::shader::Sampler2D;
use crate::engine::render3d::shader::Uniforms;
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

pub struct BufferPtrs {
    pixel: *mut Vec3,
    depth: *mut f32,
}

// SAFETY: We guarantee that each thread writes to disjoint regions
unsafe impl Sync for BufferPtrs {}

pub struct Render3D {
    pixel_buffer: Vec<Vec3>,
    depth_buffer: Vec<f32>,
    pub sample_scale: usize,
    pub tile_size: usize,
    pub debug_tile: bool,
    pub checker_render: bool
}

impl Render3D {
    pub fn new() -> Self {
        Self {
            pixel_buffer: Vec::new(),
            depth_buffer: Vec::new(),
            sample_scale: 2,
            tile_size: 16,
            debug_tile: false,
            checker_render: true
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
        let obj_path = Path::new(path);
        let obj_dir = obj_path.parent().unwrap_or(Path::new(""));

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
                let texture_path: PathBuf = obj_dir.join(diffuse_map);
                Sampler2D::from_tga(texture_path.to_str().unwrap())
                    .expect("Failed to load texture")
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
                indices.push(Face {
                    indices: [
                        mesh.indices[i * 3] as usize + base_vertex_index,
                        mesh.indices[i * 3 + 1] as usize + base_vertex_index,
                        mesh.indices[i * 3 + 2] as usize + base_vertex_index,
                    ],
                    material_id: mesh.material_id.unwrap_or(0) as usize,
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

    pub fn vertex_stage(
        &mut self,
        (width, height): (usize, usize),
        object: &Object3D,
        scene: &Scene3D,
    ) -> (Vec<ScreenTriangle>, Uniforms) {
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
            .par_iter()
            .map(|v| object.material.vertex_shader.run(v, &uniforms))
            .collect();

        //RASTERIZATION + FRAGMENT SHADER
        let screen_triangles: Vec<ScreenTriangle> = object
            .model
            .indices
            .par_iter()
            .flat_map(|tri| {
                let v0 = &vertex_outs[tri.indices[0]];
                let v1 = &vertex_outs[tri.indices[1]];
                let v2 = &vertex_outs[tri.indices[2]];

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
                    return Vec::new();
                }

                let mut out = Vec::new();

                for i in 1..poly.len() - 1 {
                    let v0 = &poly[0];
                    let v1 = &poly[i];
                    let v2 = &poly[i + 1];

                    let n0 = Render3D::to_ndc(v0);
                    let n1 = Render3D::to_ndc(v1);
                    let n2 = Render3D::to_ndc(v2);

                    let p0 = Render3D::to_screen(n0, width as f32, height as f32);
                    let p1 = Render3D::to_screen(n1, width as f32, height as f32);
                    let p2 = Render3D::to_screen(n2, width as f32, height as f32);

                    let area = Edge::edge(&Edge::new(&p0, &p1), &p2);

                    if area <= 0.0 {
                        continue;
                    }

                    out.push(ScreenTriangle {
                        v0: v0.clone(),
                        v1: v1.clone(),
                        v2: v2.clone(),
                        p0,
                        p1,
                        p2,
                        material_id: tri.material_id,
                    });
                }

                out
            })
            .collect();

        return (screen_triangles, uniforms);
    }

    pub fn checkerboard_fill(
        screen_width: usize,
        screen_height: usize,
        pixels: &mut Vec<Vec3>,
        depth: &mut Vec<f32>
    ) {
        let dirs: [(isize, isize);4] = [(1,0),(-1,0),(0,-1),(0,1)];

        for y in 0..screen_height as isize {
            for x in 0..screen_width as isize{
                if ((x + y) & 1) != 0 {
                    continue;
                }
    
                let cx = x as usize;
                let cy = y as usize;
    
                let center_idx = cy * screen_width + cx;

                let mut n_count = 0; 
                let mut color = Vec3::zero();
                let mut z: f32 = 0.0;
    
                // iterate neighbors (only valid ones)
                for (dx, dy) in dirs {
                    let nx = x + dx;
                    let ny = y + dy;
    
                    if (nx as usize) < screen_width && (ny as usize) < screen_height {
                        let px = nx as usize;
                        let py = ny as usize;
    
                        n_count += 1;

                        let neighbor_idx = py * screen_width + px;
    
                        let c = pixels[neighbor_idx];
                        color = color + c;

                        let d = depth[neighbor_idx];
                        z = z + d;
                    }
                }

                    
                if n_count > 0 {
                    pixels[center_idx] = color / (n_count as f32);
                    depth[center_idx] = z / (n_count as f32);
                }
            }
        }
    }

    pub fn tile_rasterizer(
        min: Vec2,
        max: Vec2,
        width: usize,
        object: &Object3D,
        screen_triangles: Vec<ScreenTriangle>,
        uniforms: &Uniforms,
        buffers: &BufferPtrs,
        checker_render: bool
    ) {
        for triangle in screen_triangles.iter() {
            let e0 = Edge::new(&triangle.p1, &triangle.p2);
            let e1 = Edge::new(&triangle.p2, &triangle.p0);
            let e2 = Edge::new(&triangle.p0, &triangle.p1);

            let e0_top_left = Render3D::is_top_left(&triangle.p1, &triangle.p2);
            let e1_top_left = Render3D::is_top_left(&triangle.p2, &triangle.p0);
            let e2_top_left = Render3D::is_top_left(&triangle.p0, &triangle.p1);

            let area = Edge::edge(&Edge::new(&triangle.p0, &triangle.p1), &triangle.p2);

            for y in min.y as usize..=max.y as usize {
                for x in min.x as usize..=max.x as usize {
                    if (y+x) % 2 == 0 && checker_render{
                        continue;
                    }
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

                        let w0 = alpha / triangle.v0.position.w;
                        let w1 = beta / triangle.v1.position.w;
                        let w2 = gamma / triangle.v2.position.w;

                        let sum = w0 + w1 + w2;

                        let w0 = w0 / sum;
                        let w1 = w1 / sum;
                        let w2 = w2 / sum;

                        let z = w0 * triangle.v0.position.z
                            + w1 * triangle.v1.position.z
                            + w2 * triangle.v2.position.z;

                        let idx = (y as usize) * width + (x as usize);

                        let mut depth = f32::INFINITY;

                        unsafe {
                            depth = *buffers.depth.add(idx);
                        }

                        if z < depth {
                            let interpolated_position = triangle.v0.world_position * w0
                                + triangle.v1.world_position * w1
                                + triangle.v2.world_position * w2;
                            let interpolated_normal = triangle.v0.normal * w0
                                + triangle.v1.normal * w1
                                + triangle.v2.normal * w2;
                            let interpolated_uv =
                                triangle.v0.uv * w0 + triangle.v1.uv * w1 + triangle.v2.uv * w2;

                            let fragment_input = shader::FragmentInput {
                                position: interpolated_position,
                                normal: interpolated_normal.normalize(),
                                uv: interpolated_uv,
                                depth: z,
                                material_texture: object
                                    .model
                                    .model_textures
                                    .get(triangle.material_id)
                                    .cloned(),
                            };
                            //FRAGMENT SHADER
                            let color = object
                                .material
                                .fragment_shader
                                .run(&fragment_input, &uniforms);

                            if color.is_none() {
                                continue; // discard fragment
                            }

                            unsafe {
                                *buffers.pixel.add(idx) = color.unwrap();
                                // *buffers.pixel.add(idx+1) = color.unwrap();
                                *buffers.depth.add(idx) = z;
                                // *buffers.depth.add(idx+1) = z;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_object(
        &mut self,
        (width, height): (usize, usize),
        object: &Object3D,
        scene: &Scene3D,
    ) {
        let (screen_triangles, uniforms) = self.vertex_stage((width, height), object, scene);

        let tile_size = self.tile_size;

        let tiles_x = (width + tile_size - 1) / tile_size;
        let tiles_y = (height + tile_size - 1) / tile_size;

        let mut triangle_bin: Vec<Vec<Vec<ScreenTriangle>>> = Vec::with_capacity(tiles_y);

        for y in 0..=tiles_y {
            let mut row = Vec::with_capacity(tiles_x);
            for x in 0..=tiles_x {
                row.push(Vec::new());
            }
            triangle_bin.push(row);
        }

        for tri in &screen_triangles {
            let tri_min = Vec2::min(tri.p0, Vec2::min(tri.p1, tri.p2));
            let tri_max = Vec2::max(tri.p0, Vec2::max(tri.p1, tri.p2));

            let min_tile_x = (tri_min.x as usize / tile_size) as usize;
            let max_tile_x = (tri_max.x as usize / tile_size) as usize;
            let min_tile_y = (tri_min.y as usize / tile_size) as usize;
            let max_tile_y = (tri_max.y as usize / tile_size) as usize;

            for ty in min_tile_y..=max_tile_y {
                for tx in min_tile_x..=max_tile_x {
                    triangle_bin[ty][tx].push(tri.clone());
                }
            }
        }

        let debug = self.debug_tile;

        let buffers = BufferPtrs {
            pixel: self.pixel_buffer.as_mut_ptr(),
            depth: self.depth_buffer.as_mut_ptr(),
        };

        (0..tiles_y * tiles_x)
            .into_par_iter()
            .for_each(|tile_index| {
                let ty = tile_index % tiles_y;
                let tx = tile_index / tiles_y;

                if (ty + tx) % 2 == 0 && debug {
                    return;
                }

                let min_x = tx * tile_size;
                let min_y = ty * tile_size;

                let max_x = ((tx + 1) * tile_size - 1).min(width);
                let max_y = ((ty + 1) * tile_size - 1).min(height);

                let min = Vec2::new(min_x as f32, min_y as f32); //do this
                let max = Vec2::new(max_x as f32, max_y as f32); //do this

                Render3D::tile_rasterizer(
                    min,
                    max,
                    width,
                    object,
                    triangle_bin[ty][tx].clone(),
                    &uniforms,
                    &buffers,
                    self.checker_render
                );
            });

        if self.checker_render {
            Render3D::checkerboard_fill(width, height, &mut self.pixel_buffer, &mut self.depth_buffer);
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
