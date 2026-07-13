use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// A camera looking from `position` toward `look_at`. `vfov_degrees` is the
/// vertical field of view; `aspect_ratio` should match the output image's
/// width/height. Moving the camera anywhere in the scene, or changing what
/// it looks at, is just constructing a new `Camera` with different values.
pub struct Camera {
    origin: Point3,
    lower_left_corner: Point3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    pub fn new(position: Point3, look_at: Point3, up: Vec3, vfov_degrees: f64, aspect_ratio: f64) -> Self {
        let theta = vfov_degrees.to_radians();
        let viewport_height = 2.0 * (theta / 2.0).tan();
        let viewport_width = aspect_ratio * viewport_height;

        // w points from the look-at target back toward the camera (camera looks down -w).
        let w = (position - look_at).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        let lower_left_corner = position - horizontal / 2.0 - vertical / 2.0 - w;

        Camera { origin: position, lower_left_corner, horizontal, vertical }
    }

    /// `s` and `t` are normalized image coordinates in 0.0..=1.0, with
    /// `(0, 0)` at the bottom-left and `(1, 1)` at the top-right of the viewport.
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let direction = self.lower_left_corner + self.horizontal * s + self.vertical * t - self.origin;
        Ray::new(self.origin, direction)
    }
}
