pub mod debug;
pub mod terminal_display;
pub mod fps_smoother;
pub mod input_state;
pub mod screen_tester;
pub mod render3d;
pub mod scene3d;
pub mod wrap3d;
pub mod display_interface;
mod color;

pub use debug::Debug;
pub use terminal_display::TerminalDisplay;
pub use fps_smoother::FpsSmoother;
pub use input_state::InputState;
pub use screen_tester::ScreenTester;
pub use render3d::Render3D;
pub use scene3d::Scene3D;
pub use wrap3d::Wrap3D;
pub use color::Color;
pub use display_interface::DisplayInterface;

use std::time::{Duration, Instant};

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
};

pub trait GameObject {
    fn start(&mut self, display: &mut dyn DisplayInterface) {}
    fn update(&mut self, dt: f32, input_events: &InputState, display: &mut dyn DisplayInterface) {}
}

pub struct Engine {
    pub debug: Debug,
    objects: Vec<Box<dyn GameObject>>,
    pub display: Box<dyn DisplayInterface>,
    highest_fps: f64,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            debug: Debug::new(),
            objects: Vec::new(),
            display: Box::new(TerminalDisplay::new()),
            highest_fps: 0.0,
        }
    }

    pub fn add_object(&mut self, obj: Box<dyn GameObject>) {
        self.objects.push(obj);
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        let mut fps_smoother = FpsSmoother::new(0.1);

        let mut last = Instant::now();
        self.display.init()?;
        let mut input = InputState::new();

        self.start();

        'game_loop: loop {
            self.display.resize_check();
            while event::poll(Duration::from_millis(0))? {
                match event::read()? {
                    Event::Key(key_event) => {
                        if key_event.code == KeyCode::Char('c')
                            && key_event.modifiers.contains(KeyModifiers::CONTROL)
                        {
                            break 'game_loop;
                        }

                        input.keys_pressed.push(key_event);

                        match key_event.kind {
                            crossterm::event::KeyEventKind::Press => {
                                input.keys_down.insert(key_event.code);
                            }
                            crossterm::event::KeyEventKind::Release => {
                                input.keys_down.remove(&key_event.code);
                            }
                            _ => {}
                        }
                    }

                    Event::Mouse(mouse_event) => {
                        input.update_mouse(mouse_event);
                    }

                    _ => {}
                }
            }

            let now = Instant::now();
            let dt = (now - last).as_secs_f32();
            last = now;

            self.update(dt, &input);

            let fps = fps_smoother.update(dt);
            if fps as f64 > self.highest_fps {
                self.highest_fps = fps as f64;
            }

            if self.debug.enabled {
                self.debug.draw_debug(
                    &[
                        &format!("{:5.0} FPS", fps),
                        &format!("{:5.0} HI-FPS", self.highest_fps),
                        &format!(
                            "Screen Size: ({},{})",
                            self.display.get_width(), self.display.get_height()
                        ),
                        &format!(
                            "Mouse Pos: ({},{})",
                            input.mouse_position.0, input.mouse_position.1
                        ),
                    ],
                    self.display.as_mut(),
                );
            }

            self.display.draw_frame()?;
            input.clear_frame_state();
        }
        self.display.cleanup()?;
        Ok(())
    }

    fn start(&mut self) {
        for obj in &mut self.objects {
            obj.start(self.display.as_mut());
        }
    }

    fn update(&mut self, dt: f32, input_events: &InputState) {
        for obj in &mut self.objects {
            obj.update(dt, input_events, self.display.as_mut());
        }
    }
}
