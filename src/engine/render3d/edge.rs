use crate::mafs::Vec2;

pub struct Edge {
    dx: f32,
    dy: f32,
    x0: f32,
    y0: f32,
}

impl Edge {
    pub fn new(a: &Vec2, b: &Vec2) -> Self {
        Self {
            dx: b.x - a.x,
            dy: b.y - a.y,
            x0: a.x,
            y0: a.y,
        }
    }

    #[inline(always)]
    pub fn edge(e: &Edge, p: &Vec2) -> f32 {
        (p.x - e.x0) * e.dy
        - (p.y - e.y0) * e.dx
    }
}