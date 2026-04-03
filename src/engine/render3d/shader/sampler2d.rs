use std::io::{Seek, SeekFrom};

use std::fs::File;
use std::io::{self, Read};

use crate::mafs::{Vec2, Vec4};

#[derive(Debug, Clone)]
pub struct Sampler2D {
    pub data: Vec<Vec4>,
    pub width: usize,
    pub height: usize,
}

impl Sampler2D {
    pub fn from_tga(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;

        // Read header
        let mut header = [0u8; 18];
        file.read_exact(&mut header)?;

        let id_length = header[0];
        let image_type = header[2];
        let width = u16::from_le_bytes([header[12], header[13]]);
        let height = u16::from_le_bytes([header[14], header[15]]);
        let bpp = header[16];
        let descriptor = header[17];

        // Validate
        if image_type != 2 {
            panic!(
                "Only uncompressed TGA supported\n file={path}, id_length={}, color_map_type={}, image_type={}, bpp={}, width={}, height={}",
                header[0], header[1], header[2], header[16], width, height
            );
        }
        if bpp != 32 {
            panic!(
                "Only 32-bit TGA supported\n file={path}, id_length={}, color_map_type={}, image_type={}, bpp={}, width={}, height={}",
                header[0], header[1], header[2], header[16], width, height
            );
        }

        // // Skip ID field if present
        if id_length > 0 {
            file.seek(SeekFrom::Start(18 + id_length as u64))?;
        } else {
            file.seek(SeekFrom::Start(18))?;
        }

        let pixel_count = (width as usize) * (height as usize);
        let mut raw = vec![0u8; pixel_count * 4];
        file.read_exact(&mut raw)?;

        let mut data = vec![Vec4::zero(); pixel_count];

        // Convert BGRA -> RGBA
        for i in 0..pixel_count {
            let b = raw[i * 4 + 0];
            let g = raw[i * 4 + 1];
            let r = raw[i * 4 + 2];
            let a = raw[i * 4 + 3];

            data[i] = Vec4::new(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                a as f32 / 255.0,
            );
        }

        // // Handle vertical flip (if origin is bottom-left)
        let origin_top = (descriptor & 0x20) != 0;

        if !origin_top {
            let width = width as usize;
            let height = height as usize;

            let mut flipped = vec![Vec4::zero(); data.len()];

            for y in 0..height {
                let src_row = y * width;
                let dst_row = (height - 1 - y) * width;

                for x in 0..width {
                    flipped[dst_row + x] = data[src_row + x];
                }
            }

            data = flipped;
        }

        Ok(Sampler2D {
            data,
            width: width as usize,
            height: height as usize,
        })
    }

    fn wrap(v: f32) -> f32 {
        ((v % 1.0) + 1.0) % 1.0
    }

    pub fn uv_to_pixel(&self, uv: Vec2) -> Vec2 {
        let uvs = Vec2::new(Sampler2D::wrap(uv.x), Sampler2D::wrap(uv.y));

        let x = (uvs.x * (self.width) as f32) as usize;
        let y = (uvs.y * (self.height) as f32) as usize;
        Vec2::new(x as f32, y as f32)
    }

    pub fn pixel_to_uv(&self, pixel: Vec2) -> Vec2 {
        let x = pixel.x / (self.width) as f32;
        let y = pixel.y / (self.height) as f32;
        Vec2::new(x, y)
    }

    pub fn uv(&self, uv: Vec2) -> Vec4 {
        let corrected_uv = Vec2::new(uv.x, 1.0 - uv.y);
        let coords = self.uv_to_pixel(corrected_uv);
        self.xy(coords)
    }

    pub fn xy(&self, pos: Vec2) -> Vec4 {
        let x = pos.x as usize;
        let y = pos.y as usize;
        self.data[y * self.width + x]
    }
}
