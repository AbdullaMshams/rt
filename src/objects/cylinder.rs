use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// A finite, capped cylinder: `base` is the center of the bottom cap,
/// `axis` points from the bottom cap toward the top cap, `height` is how
/// far apart the two caps are, `radius` is the tube radius.
pub struct Cylinder {
    pub base: Point3,
    pub axis: Vec3,
    pub height: f64,
    pub radius: f64,
    pub material: Material,
}

impl Cylinder {
    pub fn new(base: Point3, axis: Vec3, height: f64, radius: f64, material: Material) -> Self {
        Cylinder { base, axis: axis.normalize(), height, radius, material }
    }

    /// Tries to hit one of the two flat end caps; returns the closer valid hit.
    fn hit_cap(&self, ray: &Ray, t_min: f64, t_max: f64, cap_center: Point3, outward_normal: Vec3) -> Option<HitRecord> {
        let denom = outward_normal.dot(ray.direction);
        if denom.abs() < 1e-9 {
            return None;
        }
        let t = (cap_center - ray.origin).dot(outward_normal) / denom;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        if (point - cap_center).length_squared() > self.radius * self.radius {
            return None;
        }
        let normal = if denom < 0.0 { outward_normal } else { -outward_normal };
        Some(HitRecord { t, point, normal, material: self.material })
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest: Option<HitRecord> = None;
        let mut closest_t = t_max;

        // Side surface: same quadratic idea as a sphere, but projected onto the
        // plane perpendicular to the cylinder's axis so the axis dimension is ignored.
        let oc = ray.origin - self.base;
        let dir_perp = ray.direction - self.axis * ray.direction.dot(self.axis);
        let oc_perp = oc - self.axis * oc.dot(self.axis);

        let a = dir_perp.length_squared();
        if a > 1e-9 {
            let half_b = dir_perp.dot(oc_perp);
            let c = oc_perp.length_squared() - self.radius * self.radius;
            let discriminant = half_b * half_b - a * c;
            if discriminant >= 0.0 {
                let sqrt_d = discriminant.sqrt();
                for &root in &[(-half_b - sqrt_d) / a, (-half_b + sqrt_d) / a] {
                    if root > t_min && root < closest_t {
                        let point = ray.at(root);
                        let along_axis = (point - self.base).dot(self.axis);
                        if along_axis >= 0.0 && along_axis <= self.height {
                            let axis_point = self.base + self.axis * along_axis;
                            let normal = (point - axis_point) / self.radius;
                            closest_t = root;
                            closest = Some(HitRecord { t: root, point, normal, material: self.material });
                        }
                    }
                }
            }
        }

        // Two end caps.
        let top_center = self.base + self.axis * self.height;
        if let Some(hit) = self.hit_cap(ray, t_min, closest_t, self.base, -self.axis) {
            closest_t = hit.t;
            closest = Some(hit);
        }
        if let Some(hit) = self.hit_cap(ray, t_min, closest_t, top_center, self.axis) {
            closest = Some(hit);
        }

        closest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_through_middle_hits_side_surface() {
        let cyl = Cylinder::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            2.0,
            1.0,
            Material::new(Vec3::splat(1.0)),
        );
        let ray = Ray::new(Point3::new(0.0, 1.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = cyl.hit(&ray, 0.001, f64::INFINITY).expect("should hit side");
        assert!((hit.point - Point3::new(0.0, 1.0, 1.0)).length() < 1e-6);
    }

    #[test]
    fn ray_straight_down_hits_top_cap() {
        let cyl = Cylinder::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            2.0,
            1.0,
            Material::new(Vec3::splat(1.0)),
        );
        let ray = Ray::new(Point3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = cyl.hit(&ray, 0.001, f64::INFINITY).expect("should hit top cap");
        assert!((hit.point - Point3::new(0.0, 2.0, 0.0)).length() < 1e-6);
    }

    #[test]
    fn ray_missing_cylinder_entirely_returns_none() {
        let cyl = Cylinder::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            2.0,
            1.0,
            Material::new(Vec3::splat(1.0)),
        );
        let ray = Ray::new(Point3::new(10.0, 1.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(cyl.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
