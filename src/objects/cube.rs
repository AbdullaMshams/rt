use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// An axis-aligned box, defined by its min and max corners.
pub struct Cube {
    pub min: Point3,
    pub max: Point3,
    pub material: Material,
}

impl Cube {
    /// Build a cube centered at `center` with the given total side length.
    pub fn new(center: Point3, side: f64, material: Material) -> Self {
        let half = side / 2.0;
        Cube {
            min: center - Vec3::splat(half),
            max: center + Vec3::splat(half),
            material,
        }
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // Slab method: intersect the ray against each pair of parallel faces
        // (x, y, z), narrowing [t_enter, t_exit] each time. If the interval
        // ever becomes empty, the ray misses the box.
        let mut t_enter = t_min;
        let mut t_exit = t_max;
        let mut hit_axis = 0usize;
        // Outward-pointing normal sign for whichever face `t_enter` currently sits on:
        // entering through the min face (dir > 0) points against the axis, through the
        // max face (dir < 0) points along the axis.
        let mut normal_sign = -1.0;

        let origin = [ray.origin.x, ray.origin.y, ray.origin.z];
        let dir = [ray.direction.x, ray.direction.y, ray.direction.z];
        let bmin = [self.min.x, self.min.y, self.min.z];
        let bmax = [self.max.x, self.max.y, self.max.z];

        for axis in 0..3 {
            if dir[axis].abs() < 1e-9 {
                if origin[axis] < bmin[axis] || origin[axis] > bmax[axis] {
                    return None; // Parallel to this pair of faces and outside them.
                }
                continue;
            }
            let inv_d = 1.0 / dir[axis];
            let mut t0 = (bmin[axis] - origin[axis]) * inv_d;
            let mut t1 = (bmax[axis] - origin[axis]) * inv_d;
            let mut entry_normal_sign = -1.0; // entering the min face
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
                entry_normal_sign = 1.0; // entering the max face
            }
            if t0 > t_enter {
                t_enter = t0;
                hit_axis = axis;
                normal_sign = entry_normal_sign;
            }
            if t1 < t_exit {
                t_exit = t1;
            }
            if t_enter > t_exit {
                return None;
            }
        }

        if t_enter <= t_min || t_enter >= t_max {
            return None;
        }

        let point = ray.at(t_enter);
        let axis_normal = match hit_axis {
            0 => Vec3::new(1.0, 0.0, 0.0),
            1 => Vec3::new(0.0, 1.0, 0.0),
            _ => Vec3::new(0.0, 0.0, 1.0),
        };
        let normal = axis_normal * normal_sign;

        Some(HitRecord { t: t_enter, point, normal, material: self.material })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_through_center_hits_near_face() {
        let cube = Cube::new(Point3::new(0.0, 0.0, -5.0), 2.0, Material::new(Vec3::splat(1.0)));
        let ray = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = cube.hit(&ray, 0.001, f64::INFINITY).expect("should hit");
        assert!((hit.point - Point3::new(0.0, 0.0, -4.0)).length() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn ray_missing_cube_returns_none() {
        let cube = Cube::new(Point3::new(0.0, 0.0, -5.0), 2.0, Material::new(Vec3::splat(1.0)));
        let ray = Ray::new(Point3::new(10.0, 10.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(cube.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
