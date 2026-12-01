use crossterm::event::KeyCode;

use crate::engine::{GameObject, Render3D, Scene3D};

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
    fn start(&mut self, _display: &mut dyn crate::engine::DisplayInterface) {
        // Initialize the scene and renderer
        self.scene.start(_display);
    }

    fn update(&mut self, dt: f32, input_events: &crate::engine::InputState, display: &mut dyn crate::engine::DisplayInterface) {
        if input_events.is_key_pressed(KeyCode::Char('1')) {
            let mut aa = self.renderer.sample_scale;

            if aa > 1 {
                aa /= 2;
            }

            self.renderer.sample_scale = aa;
        }

        if input_events.is_key_pressed(KeyCode::Char('2')) {
            let mut aa = self.renderer.sample_scale;

            if aa < 32 {
                aa *= 2;
            }

            self.renderer.sample_scale = aa;
        }

        if input_events.is_key_pressed(KeyCode::Char('3')) {
            let mut aa = self.renderer.tile_size;

            if aa > 4 {
                aa /= 2;
            }

            self.renderer.tile_size = aa;
        }

        if input_events.is_key_pressed(KeyCode::Char('4')) {
            let mut aa = self.renderer.tile_size;

            if aa < 256 {
                aa *= 2;
            }

            self.renderer.tile_size = aa;
        }

        if input_events.is_key_pressed(KeyCode::Char('5')) {
            self.renderer.debug_tile = !self.renderer.debug_tile;
        }

        if input_events.is_key_pressed(KeyCode::Char('6')) {
            self.renderer.checker_render = !self.renderer.checker_render;
        }


        self.scene.update(dt, input_events, display);
        self.renderer.render_scene(&self.scene, display);
    }
}