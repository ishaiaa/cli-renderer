use crate::mafs::Vec3;

pub struct Mtl {
    pub name: String,
    pub diffuse_map: Option<String>,
    pub color: Option<Vec3>,
}