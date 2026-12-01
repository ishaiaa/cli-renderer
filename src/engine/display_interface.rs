use crate::{engine::Color, mafs::ToUsize};

pub trait DisplayInterface {
    fn init(&mut self) -> std::io::Result<()>;
    fn cleanup(&mut self) -> std::io::Result<()>;

    fn get_width(&self) -> usize;
    fn get_height(&self) -> usize;
    fn get_size(&self) -> (usize, usize);

    fn set_px(&mut self, x: usize, y: usize, color: Color);
    fn set_px_area(&mut self, start_x: usize, start_y: usize, width: usize, height: usize, color: Color);
    fn draw_line(
        &mut self, 
        start_x: usize, start_y: usize, 
        end_x: usize, end_y: usize, 
        color: Color
    );

    fn draw_frame(&mut self) -> std::io::Result<()>;


    fn resize_check(&mut self);
    fn resize(&mut self);
    fn aspect_ratio(&self, subpixel: bool) -> f32;
    fn screen_to_px(&self, p: (f32, f32)) -> (usize, usize);

    fn insert_str(
        &mut self, 
        s: &str,
        start_x: usize,
        start_y: usize,
        font_color: Option<Color>,
        background_color: Option<Color>
    ) -> (usize, usize);
}