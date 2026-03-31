use clirenderer::engine::{Engine, Scene3D, Wrap3D, render3d};
use clirenderer::engine::render3d::Render3D;

fn main() -> std::io::Result<()> {
    let mut engine = Engine::new();
    engine.debug.toggle_debug(true);
    // engine.add_object(Box::new(TetrisGame::new()));
    // engine.add_object(Box::new(ScreenTester::new()));

    engine.add_object(Box::new(Wrap3D::new()));
    engine.run()?;
    Ok(())
}