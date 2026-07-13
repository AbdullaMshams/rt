use crate::hittable::{HitRecord, Hittable};
use crate::light::Light;
use crate::ray::Ray;
use crate::vec3::Color;

/// Everything needed to render an image: the objects in it, the lights,
/// a background color for rays that hit nothing, and a global ambient
/// term so shadowed areas aren't pure black.
pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<Light>,
    pub background: Color,
    pub ambient: f64,
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
            lights: Vec::new(),
            background: Color::new(0.05, 0.05, 0.08),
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
