use crate::{
    engine::{
        Display, 
        GameObject, 
        Render3D, 
        render3d::{
            self, 
            Camera, 
            Material, 
            Model, 
            Object3D, 
            shader::{
                DirectionalLight, 
                Sampler2D, 
                builtin::{
                    basic_vertex::BasicVertexShader, 
                    textured_fragment::TexturedFragmentShader,
                    unlit_fragment::UnlitFragmentShader,
                    mtl_fragment::MtlTexturedFragmentShader
                }}
        }
    }, 
    mafs::Vec3
};

pub struct Scene3D {
    pub objects: Vec<Object3D>,
    pub directional_light: DirectionalLight,
    pub camera: Camera,
    pub renderer: Render3D,
}

impl Scene3D {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            directional_light: DirectionalLight {
                direction: Vec3::new(0.0, -1.0, -1.0).normalize(),
                color: Vec3::new(1.0, 1.0, 1.0),
                intensity: 1.0,
            },
            camera: Camera::new(Vec3::new(40.0, 2.0, 5.0)),
            renderer: Render3D::new()
        }
    }

    pub fn start(&mut self, _display: &mut Display) {
        self.camera.yaw = 220.0;

        // self.objects.push(
        //     Object3D::new(
        //         Model::new(Render3D::load_obj("assets/bear.obj")),
        //         Vec3::new(0.0, 0.0, 0.0),
        //         Material::default()
        //     )
        // );

        // self.objects.push(
        //     Object3D::new(
        //         Model::new(Render3D::load_obj("assets/cow.obj")),
        //         Vec3::new(30.0, 0.0, 0.0),
        //         Material::default()
        //     )
        // );

        // self.objects.push(
        //     Object3D::new(
        //         Model::new(Render3D::load_obj("assets/teapot.obj")),
        //         Vec3::new(-30.0, 0.0, 0.0),
        //         Material::default()
        //     )
        // );

        self.objects.push(
            Object3D::new(
                Model::new(Render3D::load_obj("assets/base.obj")),
                Vec3::new(-30.0, 0.0, 0.0),
                Material::new(Box::new(BasicVertexShader), Box::new(MtlTexturedFragmentShader))
            )
        );

        self.objects.push(
            Object3D::new(
                Model::new(Render3D::load_obj("assets/cube.obj")),
                Vec3::new(-60.0, 0.0, 0.0),
                Material::new(Box::new(BasicVertexShader), Box::new(TexturedFragmentShader))
            )
        );

        self.objects[1].material.textures.push(Sampler2D::from_tga("assets/dirt.tga").unwrap());

        self.objects[0].scale = Vec3::new(3.0, 3.0, 3.0);
        self.objects[1].scale = Vec3::new(3.0, 3.0, 3.0);
    }

    pub fn update(&mut self, dt: f32, input_events: &super::InputState, display: &mut Display) {

        self.objects[1].rotation.y += dt * 30.0;

        // move camera with arrow keys (yaw/pitch)
        if input_events.is_key_down(crossterm::event::KeyCode::Up) {
            self.camera.pitch += dt * 50.0;
        }
        if input_events.is_key_down(crossterm::event::KeyCode::Down) {
            self.camera.pitch -= dt * 50.0;
        }
        if input_events.is_key_down(crossterm::event::KeyCode::Left) {
            self.camera.yaw -= dt * 50.0;
        }
        if input_events.is_key_down(crossterm::event::KeyCode::Right) {
            self.camera.yaw += dt * 50.0;
        }

        //move camera with WASD (forward/left/backward/right)
        let forward = self.camera.forward().normalize();
        let right = forward.cross(self.camera.up).normalize();
        if input_events.is_key_down(crossterm::event::KeyCode::Char('w')) {
            self.camera.position = self.camera.position + forward * dt * 20.0;
        }
        if input_events.is_key_down(crossterm::event::KeyCode::Char('s')) {
            self.camera.position = self.camera.position - forward * dt * 20.0;
        }
        if input_events.is_key_down(crossterm::event::KeyCode::Char('a')) {
            self.camera.position = self.camera.position - right * dt * 20.0;
        }
        if input_events.is_key_down(crossterm::event::KeyCode::Char('d')) {
            self.camera.position = self.camera.position + right * dt * 20.0;
        }        
    }
}
