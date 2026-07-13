use crate::vec3::{Point3, Vec3};

/// A ray is a point in space (`origin`) plus a direction it travels in.
/// `at(t)` walks `t` units along that direction from the origin.
#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Point3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Point3, direction: Vec3) -> Self {
        Ray { origin, direction }
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.origin + self.direction * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_zero_returns_origin() {
        let r = Ray::new(Point3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(r.at(0.0), Point3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn at_walks_along_direction() {
        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(r.at(5.0), Point3::new(5.0, 0.0, 0.0));
    }
}
