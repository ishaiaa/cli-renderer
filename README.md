# CLI Renderer

A small Rust learning project: a 3D renderer that draws into the terminal. I built it to explore the pieces of a software rendering pipeline and to learn Rust by putting them together. It is a tinkering showcase, not a polished tool or a library intended for other people to depend on.

## Screenshots and clips

![Large textured model rendered in the terminal](readme_resources/large_model.png)

Short recordings of different experiments:

- [Wireframe rendering](readme_resources/wireframe.mp4)
- [Rasterizer](readme_resources/rasterizer.mp4)
- [Texture rendering](readme_resources/textures.mp4)

## What I explored

- A CPU-side 3D pipeline: model loading, vertex transforms, frustum clipping, triangle rasterization, depth testing, and terminal output.
- Supersampling antialiasing. The renderer draws at a multiple of the terminal resolution and averages samples back down.
- Parallel, tiled rasterization using Rayon.
- A shader interface with separate vertex and fragment shaders, plus built-in shaders for basic colors, unlit output, textures, and MTL textured materials.
- OBJ model and TGA texture loading, camera movement, and directional lighting.

The current demo scene loads a textured model from `assets/base1/base.obj`. The assets and render settings reflect experiments made while learning; performance and portability were not the main goals.

## Run it

You will need Rust and Cargo. From the repository root:

```sh
cargo run
```

Run it in a terminal that supports the control sequences used by Crossterm. The input setup has been tested on Linux; other terminal and platform combinations may not work. The demo loads its model and textures using paths relative to the repository root, so launch it there.

## Controls

| Input | Action |
| --- | --- |
| Arrow keys | Look around |
| `w` / `a` / `s` / `d` | Move the camera |
| Space | Move faster while held |
| `1` / `2` | Decrease / increase supersampling scale |
| `3` / `4` | Decrease / increase tile size |
| `5` | Toggle tile debug view |
| `6` | Toggle checker rendering |

The renderer starts with a sample scale of `2` and a tile size of `16`. Changing these settings can have a noticeable effect on both the image and render speed.
