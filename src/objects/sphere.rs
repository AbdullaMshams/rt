use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Point3;

pub struct Sphere {
    pub center: Point3,
    pub radius: f64,
    pub material: Material,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, material: Material) -> Self {
        Sphere { center, radius, material }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // |ray.at(t) - center|^2 = radius^2, expanded into a quadratic in t.
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let sqrt_d = discriminant.sqrt();

        // Prefer the nearer root; fall back to the farther one if the
        // nearer is outside the valid range (e.g. camera inside the sphere).
        let mut root = (-half_b - sqrt_d) / a;
        if root <= t_min || root >= t_max {
            root = (-half_b + sqrt_d) / a;
            if root <= t_min || root >= t_max {
                return None;
            }
        }

        let point = ray.at(root);
        let normal = (point - self.center) / self.radius;
        Some(HitRecord { t: root, point, normal, material: self.material })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::Vec3;

    #[test]
    fn ray_through_center_hits_near_side() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, -5.0), 1.0, Material::new(Vec3::splat(1.0)));
        let ray = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = sphere.hit(&ray, 0.001, f64::INFINITY).expect("should hit");
        assert!((hit.t - 4.0).abs() < 1e-9);
        assert!((hit.point - Point3::new(0.0, 0.0, -4.0)).length() < 1e-9);
    }

    #[test]
    fn ray_missing_sphere_returns_none() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, -5.0), 1.0, Material::new(Vec3::splat(1.0)));
        let ray = Ray::new(Point3::new(5.0, 5.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(sphere.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
