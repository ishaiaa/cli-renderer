use std::io::{Write, stdout};

use crate::engine::Color;

const ANSI_OFFSET: usize = 19;
const CELL_SIZE: usize = ANSI_OFFSET + ANSI_OFFSET + 1; // fg + bg + char
const ROW_END: usize = 2;

use crossterm::{
    terminal,
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers,
        KeyboardEnhancementFlags,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

#[derive(Clone)]
pub struct PixelChar {
    pub character: char,
    pub foreground: Color,
    pub background: Color,
}



pub struct Display {
    pub width: usize,
    pub height: usize,
    // grid: Vec<Vec<PixelChar>>,
    pub grid: String,
    stdout: std::io::Stdout,
}

impl Drop for Display {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}



#[allow(dead_code)]
impl Display {
    pub fn new() -> Self {
        let size = terminal::size().unwrap();
        let width = (size.0) as usize;
        let height = (size.1) as usize;
        
        let mut self_return = Self {
            width: width,
            height: height,
            stdout: stdout(),
            grid: String::new()
        };

        self_return.clear();

        self_return
    }

    pub fn clear(&mut self) {
        self.grid.clear();
        
        for y in 0..self.height {
            for x in 0..self.width {
                self.grid.push_str("\x1b[38;2;000;000;000m\x1b[48;2;000;000;000m ");
            }
            if y < self.height - 1 {
                self.grid.push('\n');
                self.grid.push('\r');
            }
        }
    }

    pub fn init(&mut self) -> std::io::Result<()> {
        enable_raw_mode()?;
        execute!(
            self.stdout,
            EnterAlternateScreen,
            Hide,
            EnableMouseCapture,
            crossterm::event::PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            )
        )?;

        Ok(())
    }

    
    pub fn cleanup(&mut self) -> std::io::Result<()> {
        disable_raw_mode()?;
        execute!(
            self.stdout,
            LeaveAlternateScreen,
            Show,
            DisableMouseCapture,
            crossterm::event::PopKeyboardEnhancementFlags
        )?;
        Ok(())
    }

    pub fn draw_frame(&mut self) -> std::io::Result<()> {
        execute!(self.stdout, MoveTo(0, 0))?;
        let frame = &self.grid;
        write!(self.stdout, "{frame}")?;
        execute!(self.stdout, MoveTo(0, 0))?;
        self.stdout.flush()?;
        Ok(())
    }


    pub fn resize_check(&mut self) {
        let size = terminal::window_size().unwrap();

        let width = (size.columns) as usize;
        let height = (size.rows) as usize;

        if width != self.width || height != self.height {
            self.resize(width, height);
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.clear()
    }

    pub fn aspect_ratio(&self, subpixel: bool) -> f32 {
        if subpixel {
            return self.width as f32 / (self.height as f32 * 2.0);
        }
        self.width as f32 / self.height as f32
    }

    fn xy_to_index(&self, x: usize, y: usize) -> usize {
        let row_size = (self.width * CELL_SIZE) + ROW_END;
        y * row_size + x * CELL_SIZE
    }

    fn index_to_xy(&self, index: usize) -> (usize, usize) {
        let row_size = (self.width * CELL_SIZE) + ROW_END;
    
        let y = index / row_size;
        let within_row = index % row_size;
        let x = within_row / CELL_SIZE;
    
        (x, y)
    }

    pub fn set_px_fg(&mut self, x: usize, y: usize, color: Color) {
        let idx = self.xy_to_index(x, y);
        self.grid.replace_range(idx..idx+ANSI_OFFSET, &format_args!("\x1b[38;2;{:03};{:03};{:03}m", color.r, color.g, color.b).to_string());
    }

    pub fn set_px_bg(&mut self, x: usize, y: usize, color: Color) {
        let idx = self.xy_to_index(x, y);
        self.grid.replace_range((idx+ANSI_OFFSET)..idx+ANSI_OFFSET+ANSI_OFFSET, &format_args!("\x1b[48;2;{:03};{:03};{:03}m", color.r, color.g, color.b).to_string());
    }

    pub fn set_px_char(&mut self, x: usize, y: usize, character: char) {
        let idx = self.xy_to_index(x, y);
        self.grid.replace_range((idx+ANSI_OFFSET+ANSI_OFFSET)..(idx+ANSI_OFFSET+ANSI_OFFSET+1), character.to_string().as_str());
    }

    pub fn set_area_fg(
        &mut self,
        start_x: usize,
        start_y: usize,
        width: usize,
        height: usize,
        color: Color,
    ) {
        for y in start_y..start_y + height {
            for x in start_x..start_x + width {
                if x >= self.width || y >= self.height {
                    continue;
                }
                self.set_px_fg(x, y, color);
            }
        }
    }

    pub fn set_area_bg(
        &mut self,
        start_x: usize,
        start_y: usize,
        width: usize,
        height: usize,
        color: Color,
    ) {
        for y in start_y..start_y + height {
            for x in start_x..start_x + width {
                if x >= self.width || y >= self.height {
                    continue;
                }
                self.set_px_bg(x, y, color);
            }
        }
    }

    pub fn set_area_char(
        &mut self,
        start_x: usize,
        start_y: usize,
        width: usize,
        height: usize,
        character: char,
    ) {
        for y in start_y..start_y + height {
            for x in start_x..start_x + width {
                if x >= self.width || y >= self.height {
                    continue;
                }
                self.set_px_char(x, y, character);
            }
        }
    }

    pub fn set_subpixel(&mut self, x: usize, y: usize, color: Color) {
        let real_y = y / 2;

        self.set_px_char(x, real_y, '▄');

        if y % 2 == 0 {
            self.set_px_bg(x, real_y, color);
        } else {
            self.set_px_fg(x, real_y, color);
        }
    }

    pub fn screen_to_px(&self, p: (f32, f32)) -> (usize, usize) {
        let x = (p.0 * (self.width as f32 - 1.0)).round() as i32;
        let y = (p.1 * (self.height as f32 - 1.0)).round() as i32;

        let x = x.clamp(0, self.width as i32 - 1) as usize;
        let y = y.clamp(0, self.height as i32 - 1) as usize;

        (x, y)
    }

    pub fn screen_to_subpx(&self, p: (f32, f32)) -> (usize, usize) {
        let x = (p.0 * (self.width as f32 - 1.0)).round() as i32;
        let y = (p.1 * (self.height as f32 - 1.0)).round() as i32;

        let x = x.clamp(0, self.width as i32 - 1) as usize;
        let y = y.clamp(0, self.height as i32 - 1) as usize;

        (x, y * 2)
    }

    

    pub fn insert_raw_str(
        &mut self,
        raw_str: &str,
        start_x: usize,
        start_y: usize,
    ) -> (usize, usize) {
        let position = self.xy_to_index(start_x, start_y);

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let pos = position + (i * CELL_SIZE);

            let (x, y) = self.index_to_xy(pos);

            if x >= self.width || y >= self.height {
                continue;
            }

            self.grid.replace_range((pos+ANSI_OFFSET+ANSI_OFFSET)..(pos+ANSI_OFFSET+ANSI_OFFSET+1), c.to_string().as_str());
            
            last_pos = (x, y);
        }

        last_pos
    }

    pub fn insert_raw_str_fg(
        &mut self,
        raw_str: &str,
        start_x: usize,
        start_y: usize,
        fg_color: Color,
    ) -> (usize, usize) {
        let position = self.xy_to_index(start_x, start_y);

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let pos = position + (i * CELL_SIZE);

            let (x, y) = self.index_to_xy(pos);

            if x >= self.width || y >= self.height {
                continue;
            }

            self.grid.replace_range(pos..pos+ANSI_OFFSET, &format_args!("\x1b[38;2;{:03};{:03};{:03}m", fg_color.r, fg_color.g, fg_color.b).to_string());
            self.grid.replace_range((pos+ANSI_OFFSET+ANSI_OFFSET)..(pos+ANSI_OFFSET+ANSI_OFFSET+1), c.to_string().as_str());
            
            last_pos = (x, y);
        }

        last_pos
    }

    pub fn insert_raw_str_bg(
        &mut self,
        raw_str: &str,
        start_x: usize,
        start_y: usize,
        bg_color: Color,
    ) -> (usize, usize) {
        let position = self.xy_to_index(start_x, start_y);

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let pos = position + (i * CELL_SIZE);

            let (x, y) = self.index_to_xy(pos);

            if x >= self.width || y >= self.height {
                continue;
            }

            self.grid.replace_range((pos+ANSI_OFFSET)..pos+ANSI_OFFSET+ANSI_OFFSET, &format_args!("\x1b[48;2;{:03};{:03};{:03}m", bg_color.r, bg_color.g, bg_color.b).to_string());
            self.grid.replace_range((pos+ANSI_OFFSET+ANSI_OFFSET)..(pos+ANSI_OFFSET+ANSI_OFFSET+1), c.to_string().as_str());
            
            last_pos = (x, y);
        }

        last_pos
    }

    pub fn insert_raw_str_fg_bg(
        &mut self,
        raw_str: &str,
        start_x: usize,
        start_y: usize,
        fg_color: Color,
        bg_color: Color,
    ) -> (usize, usize) {
        let position = self.xy_to_index(start_x, start_y);

        // if position + raw_str.len() > self.width * self.height {
        //     return (start_x, start_y);
        // }

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let pos = position + (i * CELL_SIZE);

            let (x, y) = self.index_to_xy(pos);

            if x >= self.width || y >= self.height {
                continue;
            }

            self.grid.replace_range(pos..pos+CELL_SIZE, 
                &format_args!("\x1b[38;2;{:03};{:03};{:03}m\x1b[48;2;{:03};{:03};{:03}m{}", fg_color.r, fg_color.g, fg_color.b, bg_color.r, bg_color.g, bg_color.b, c).to_string());
            
            last_pos = (x, y);
        }

        last_pos
    }
}
