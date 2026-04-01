use std::io::{Write, stdout};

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

use crate::engine::Color;

#[derive(Clone)]
pub struct PixelChar {
    pub character: char,
    pub foreground: Color,
    pub background: Color,
}

pub struct Display {
    pub width: usize,
    pub height: usize,
    grid: Vec<Vec<PixelChar>>,
    dirty: Vec<Vec<bool>>, // NEW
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
        Self {
            width: width,
            height: height,
            stdout: stdout(),
            dirty: vec![vec![true; width]; height],
            grid: vec![
                vec![
                    PixelChar {
                        character: ' ',
                        foreground: Color::rgb(255,255,255),
                        background: Color::rgb(0,0,0)
                    };
                    width
                ];
                height
            ],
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

    // pub fn draw_frame(&mut self) -> std::io::Result<()> {
    //     execute!(self.stdout, MoveTo(0, 0))?;
    //     let frame = self.get_frame();
    //     write!(self.stdout, "{frame}")?;
    //     execute!(self.stdout, MoveTo(0, 0))?;
    //     self.stdout.flush()?;
    //     Ok(())
    // }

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

    pub fn resize_check(&mut self) {
        let size = terminal::window_size().unwrap();

        let width = (size.columns) as usize;
        let height = (size.rows) as usize;

        if width != self.width || height != self.height {
            self.resize();
        }
    }

    fn resize(&mut self) {
        let size = terminal::window_size().unwrap();

        self.width = (size.columns) as usize;
        self.height = (size.rows) as usize;

        let template = PixelChar {
            character: ' ',
            foreground: Color::rgb(255,255,255),
            background: Color::rgb(0,0,0)
        };

        for row in self.grid.iter_mut() {
            row.resize(self.width, template.clone());
        }

        self.grid
            .resize(self.height, vec![template.clone(); self.width]);

        self.dirty = vec![vec![true; self.width]; self.height];
        
    }

    pub fn aspect_ratio(&self, subpixel: bool) -> f32 {
        if subpixel {
            return self.width as f32 / (self.height as f32 * 2.0);
        }
        self.width as f32 / self.height as f32
    }

    pub fn set_px_fg(&mut self, x: usize, y: usize, color: Color) {
        self.grid[y][x].foreground = color;
        self.dirty[y][x] = true;
    }

    pub fn set_px_bg(&mut self, x: usize, y: usize, color: Color) {
        self.grid[y][x].background = color;
        self.dirty[y][x] = true;
    }

    pub fn set_px_char(&mut self, x: usize, y: usize, character: char) {
        self.grid[y][x].character = character;
        self.dirty[y][x] = true;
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

    fn xy_to_index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    fn index_to_xy(&self, index: usize) -> (usize, usize) {
        let x = index % self.width;
        let y = index / self.width;

        (x, y)
    }

    pub fn insert_raw_str(
        &mut self,
        raw_str: &str,
        start_x: usize,
        start_y: usize,
    ) -> (usize, usize) {
        let position = self.xy_to_index(start_x, start_y);

        // if position + raw_str.len() > self.width * self.height {
        //     return (start_x, start_y);
        // }

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let (x, y) = self.index_to_xy(position + i);
            if x >= self.width || y >= self.height {
                continue;
            }
            self.grid[y][x].character = c;
            self.dirty[y][x] = true;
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

        // if position + raw_str.len() > self.width * self.height {
        //     return (start_x, start_y);
        // }

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let (x, y) = self.index_to_xy(position + i);
            if x >= self.width || y >= self.height {
                continue;
            }
            self.grid[y][x].character = c;
            self.grid[y][x].foreground = fg_color;
            self.dirty[y][x] = true;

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

        // if position + raw_str.len() > self.width * self.height {
        //     return (start_x, start_y);
        // }

        let mut last_pos = (start_x, start_y);

        for (i, c) in raw_str.chars().enumerate() {
            let (x, y) = self.index_to_xy(position + i);
            if x >= self.width || y >= self.height {
                continue;
            }
            self.grid[y][x].character = c;
            self.grid[y][x].background = bg_color;
            self.dirty[y][x] = true;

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
            let (x, y) = self.index_to_xy(position + i);
            if x >= self.width || y >= self.height {
                continue;
            }
            self.grid[y][x].character = c;
            self.grid[y][x].foreground = fg_color;
            self.grid[y][x].background = bg_color;
            self.dirty[y][x] = true;

            last_pos = (x, y);
        }

        last_pos
    }

    fn write_fg(color: &Color, out: &mut String) {
        use std::fmt::Write;
        write!(
            out,
            "\x1b[38;2;{:03};{:03};{:03}m",
            color.r, color.g, color.b
        ).unwrap();
    }

    fn write_bg(color: &Color, out: &mut String) {
        use std::fmt::Write;
        write!(
            out,
            "\x1b[48;2;{:03};{:03};{:03}m",
            color.r, color.g, color.b
        ).unwrap();
    }

    pub fn draw_frame(&mut self) -> std::io::Result<()> {
        execute!(self.stdout, MoveTo(0, 0))?;
    
        let mut current_fg: Option<Color> = None;
        let mut current_bg: Option<Color> = None;
    
        for y in 0..self.height {
            for x in 0..self.width {
                if !self.dirty[y][x] {
                    continue;
                }
    
                let cell = &self.grid[y][x];
    
                if current_fg != Some(cell.foreground) {
                    write!(
                        self.stdout,
                        "\x1b[38;2;{:03};{:03};{:03}m",
                        cell.foreground.r,
                        cell.foreground.g,
                        cell.foreground.b
                    )?;
                    current_fg = Some(cell.foreground);
                }
    
                if current_bg != Some(cell.background) {
                    write!(
                        self.stdout,
                        "\x1b[48;2;{:03};{:03};{:03}m",
                        cell.background.r,
                        cell.background.g,
                        cell.background.b
                    )?;
                    current_bg = Some(cell.background);
                }
    
                write!(self.stdout, "{}", cell.character)?;
    
                // clear dirty flag
                self.dirty[y][x] = false;
            }
    
            if y < self.height - 1 {
                write!(self.stdout, "\n\r")?;
            }
        }
    
        write!(self.stdout, "\x1b[0m")?;
        self.stdout.flush()?;
    
        execute!(self.stdout, MoveTo(0, 0))?;
        Ok(())
    }

    //     pub fn get_frame(&self) -> String {
    //         let mut output = String::new();
    //         for y in 0..self.height {
    //             for x in 0..self.width {
    //                 // let test = &self.grid[y][x];
    //                 // let temp_str = test
    //                 //     .character
    //                 //     .to_string()
    //                 //     .with(test.foreground)
    //                 //     .on(test.background)
    //                 //     .to_string();
    //                 // output.push_str(&temp_str);

    //                 //better xD
    //                 let cell = &self.grid[y][x];
    //                 std::fmt::Write::write_fmt(
    //                     &mut output,
    //                     format_args!(
    //                         "{}",
    //                         cell.character.with(cell.foreground).on(cell.background)
    //                     ),
    //                 )
    //                 .unwrap();
    //             }
    //             if y < self.height - 1 {
    //                 output.push('\n');
    //                 output.push('\r');
    //             }
    //         }

    //         output
    //     }
}
