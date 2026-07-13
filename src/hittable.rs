use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// Everything we need to know about the closest point a ray hit.
pub struct HitRecord {
    pub t: f64,
    pub point: Point3,
    pub normal: Vec3,
    pub material: Material,
}

/// Anything a ray can intersect: sphere, plane, cylinder, cube all implement this.
pub trait Hittable: Sync {
    /// Returns the closest hit with `t` in `(t_min, t_max)`, or `None` if the ray misses.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}
