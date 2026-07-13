use crate::vec3::Point3;

/// A point light: shines equally in all directions from a single point.
/// `brightness` scales how strong the diffuse/specular contribution from
/// this light is (0.0 = off, 1.0 = full strength, can go higher for a
/// very bright light).
#[derive(Debug, Clone, Copy)]
pub struct Light {
    pub position: Point3,
    pub brightness: f64,
}

impl Light {
    pub fn new(position: Point3, brightness: f64) -> Self {
        Light { position, brightness }
    }
}
