use crate::hittable::{HitRecord, Hittable};
use crate::light::Light;
use crate::ray::Ray;
use crate::vec3::Color;

/// Everything needed to render an image: the objects in it, the lights,
/// a sky gradient for rays that hit nothing, and a global ambient term
/// so shadowed areas aren't pure black.
pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<Light>,
    pub background_bottom: Color,
    pub background_top: Color,
    pub ambient: f64,
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
            lights: Vec::new(),
            background_bottom: Color::new(0.85, 0.9, 0.97),
            background_top: Color::new(0.25, 0.45, 0.85),
            ambient: 0.1,
        }
    }

    pub fn add(mut self, object: impl Hittable + 'static) -> Self {
        self.objects.push(Box::new(object));
        self
    }

    pub fn with_light(mut self, light: Light) -> Self {
        self.lights.push(light);
        self
    }

    pub fn with_ambient(mut self, ambient: f64) -> Self {
        self.ambient = ambient;
        self
    }

    /// Sets a custom sky gradient (horizon color, zenith color) instead of
    /// the default pale-blue sky.
    pub fn with_background(mut self, bottom: Color, top: Color) -> Self {
        self.background_bottom = bottom;
        self.background_top = top;
        self
    }

    /// Color for a ray that hit nothing: a vertical gradient from
    /// `background_bottom` (horizon) to `background_top` (zenith), based
    /// on how much the ray points up (`direction.y`).
    pub fn sky_color(&self, ray: &Ray) -> Color {
        let unit_direction = ray.direction.normalize();
        let t = 0.5 * (unit_direction.y + 1.0);
        self.background_bottom * (1.0 - t) + self.background_top * t
    }

    /// Finds the closest object the ray hits, if any, testing every object
    /// in the scene. Used both for primary (camera) rays and for shadow rays.
    pub fn closest_hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest_t = t_max;
        let mut result = None;
        for object in &self.objects {
            if let Some(hit) = object.hit(ray, t_min, closest_t) {
                closest_t = hit.t;
                result = Some(hit);
            }
        }
        result
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}
