use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// An infinite flat plane, defined by any point on it plus its normal.
pub struct Plane {
    pub point: Point3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Point3, normal: Vec3, material: Material) -> Self {
        Plane { point, normal: normal.normalize(), material }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // Ray-plane intersection: solve dot(origin + t*dir - point, normal) = 0 for t.
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-9 {
            return None; // Ray is parallel to the plane.
        }
        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t <= t_min || t >= t_max {
            return None;
        }

        let point = ray.at(t);
        // Always face the normal back toward the ray origin so shading looks correct
        // from either side of the plane.
        let normal = if denom < 0.0 { self.normal } else { -self.normal };
        Some(HitRecord { t, point, normal, material: self.material })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_straight_down_hits_ground_plane() {
        let plane = Plane::new(
            Point3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Material::new(Vec3::splat(1.0)),
        );
        let ray = Ray::new(Point3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).expect("should hit");
        assert!((hit.t - 6.0).abs() < 1e-9);
        assert!((hit.point - Point3::new(0.0, -1.0, 0.0)).length() < 1e-9);
    }

    #[test]
    fn ray_parallel_to_plane_misses() {
        let plane = Plane::new(
            Point3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Material::new(Vec3::splat(1.0)),
        );
        let ray = Ray::new(Point3::new(0.0, 5.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(plane.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
