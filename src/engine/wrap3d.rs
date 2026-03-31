use crate::engine::{GameObject, Render3D, Scene3D, display};

pub struct Wrap3D {
    pub scene: Scene3D,
    pub renderer: Render3D
}

impl Wrap3D {
    pub fn new() -> Self {
        Self {
            scene: Scene3D::new(),
            renderer: Render3D::new()
        }
    }
}

impl GameObject for Wrap3D {
    fn start(&mut self, _display: &mut crate::engine::Display) {
        // Initialize the scene and renderer
        self.scene.start(_display);
    }

    fn update(&mut self, dt: f32, input_events: &crate::engine::InputState, display: &mut crate::engine::Display) {
        self.scene.update(dt, input_events, display);
        self.renderer.render_scene(&self.scene, display);
    }
}