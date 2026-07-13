use crate::vec3::Color;

/// How a surface responds to light. `ambient`/`diffuse`/`specular` are
/// weights in 0.0..=1.0 for how much each lighting term contributes;
/// `shininess` controls how tight/small the specular highlight is
/// (higher = smaller, sharper highlight).
#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub color: Color,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
}

impl Material {
    pub fn new(color: Color) -> Self {
        Material {
            color,
            ambient: 0.1,
            diffuse: 0.7,
            specular: 0.3,
            shininess: 32.0,
        }
    }
}
