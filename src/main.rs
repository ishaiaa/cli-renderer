use clirenderer::engine::{Engine, Scene3D, Wrap3D, render3d};
use clirenderer::engine::render3d::Render3D;

use std::panic;

pub fn install_panic_hook() {
    panic::set_hook(Box::new(|info| {
        // leave alternate screen
        print!("\x1b[?1049l");

        eprintln!("CRASH: {info}");

        // optional: wait so it doesn't instantly disappear
        use std::io::{self, Read};
        let _ = io::stdin().read(&mut [0u8]).ok();
    }));
}

fn main() -> std::io::Result<()> {
    install_panic_hook();
    let mut engine = Engine::new();
    engine.debug.toggle_debug(true);
    // engine.add_object(Box::new(TetrisGame::new()));
    // engine.add_object(Box::new(ScreenTester::new()));

    engine.add_object(Box::new(Wrap3D::new()));
    engine.run()?;
    Ok(())
}