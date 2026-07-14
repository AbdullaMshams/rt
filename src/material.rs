use crate::vec3::{Color, Point3};

/// A surface's base color can be a flat color, or a procedural pattern
/// computed from the hit point. Checker gives the classic two-tone
/// floor grid; `f64` is the cell size (world units per square).
#[derive(Debug, Clone, Copy)]
pub enum Pattern {
    Solid,
    Checker(Color, f64),
}

/// How a surface responds to light. `ambient`/`diffuse`/`specular` are
/// weights in 0.0..=1.0 for how much each lighting term contributes;
/// `shininess` controls how tight/small the specular highlight is
/// (higher = smaller, sharper highlight). `reflectivity` (0.0..=1.0)
/// blends in a mirror bounce off `normal`; only takes effect when the
/// renderer is run with `--max-bounces` greater than 0.
#[derive(Debug, Clone, Copy)]
pub struct Material {
    pub color: Color,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
    pub reflectivity: f64,
    pub pattern: Pattern,
}

impl Material {
    pub fn new(color: Color) -> Self {
        Material {
            color,
            ambient: 0.1,
            diffuse: 0.7,
            specular: 0.3,
            shininess: 32.0,
            reflectivity: 0.0,
            pattern: Pattern::Solid,
        }
    }

    /// A two-tone checkerboard pattern (e.g. for a floor), `scale` world
    /// units per square.
    pub fn checkered(color_a: Color, color_b: Color, scale: f64) -> Self {
        Material { pattern: Pattern::Checker(color_b, scale), ..Material::new(color_a) }
    }

    pub fn with_reflectivity(mut self, reflectivity: f64) -> Self {
        self.reflectivity = reflectivity;
        self
    }

    /// A near-mirror finish: low diffuse/ambient (most of the look comes
    /// from what it reflects), high reflectivity.
    pub fn mirror(color: Color) -> Self {
        Material {
            color,
            ambient: 0.02,
            diffuse: 0.15,
            specular: 0.8,
            shininess: 120.0,
            reflectivity: 0.75,
            pattern: Pattern::Solid,
        }
    }

    /// Resolves this material's base color at a specific world point,
    /// evaluating the pattern (if any).
    pub fn color_at(&self, point: Point3) -> Color {
        match self.pattern {
            Pattern::Solid => self.color,
            Pattern::Checker(other, scale) => {
                let ix = (point.x / scale).floor() as i64;
                let iz = (point.z / scale).floor() as i64;
                if (ix + iz).rem_euclid(2) == 0 {
                    self.color
                } else {
                    other
                }
            }
        }
    }
}
