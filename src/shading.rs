use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::scene::Scene;
use crate::vec3::{Color, Vec3};

/// How far off the surface to nudge a shadow/reflection ray's origin, so
/// it doesn't immediately re-intersect the same surface it just left due
/// to floating point rounding ("shadow acne").
const BIAS: f64 = 1e-4;

/// Casts one ray into the scene and returns its final color: the
/// background sky if it hits nothing, otherwise the shaded hit point
/// (which may itself cast further reflection rays, up to `max_bounces`).
pub fn trace(ray: &Ray, scene: &Scene, depth: u32, max_bounces: u32) -> Color {
    match scene.closest_hit(ray, 0.001, f64::INFINITY) {
        Some(hit) => {
            let view_dir = -ray.direction.normalize();
            color_at(&hit, scene, view_dir, depth, max_bounces)
        }
        None => scene.sky_color(ray),
    }
}

/// Computes the final color at a hit point: ambient light, plus for each
/// light in the scene, diffuse + specular contribution if the point isn't
/// in shadow from that light, plus a recursive mirror bounce if the
/// material is reflective and we haven't hit `max_bounces` yet.
fn color_at(hit: &HitRecord, scene: &Scene, view_dir: Vec3, depth: u32, max_bounces: u32) -> Color {
    let material = &hit.material;
    let base_color = material.color_at(hit.point);

    // Base ambient term: keeps shadowed/unlit surfaces visible instead of pure black.
    let mut color = base_color * (material.ambient * scene.ambient);

    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let distance_to_light = to_light.length();
        let light_dir = to_light / distance_to_light;

        let shadow_origin = hit.point + hit.normal * BIAS;
        let shadow_ray = Ray::new(shadow_origin, light_dir);
        let in_shadow = scene
            .closest_hit(&shadow_ray, 0.001, distance_to_light)
            .is_some();
        if in_shadow {
            continue;
        }

        let diffuse_strength = hit.normal.dot(light_dir).max(0.0);
        let diffuse = base_color * (material.diffuse * diffuse_strength * light.brightness);

        let reflected = (-light_dir).reflect(hit.normal);
        let specular_strength = (-reflected).dot(view_dir).max(0.0).powf(material.shininess);
        let specular = Color::splat(1.0) * (material.specular * specular_strength * light.brightness);

        color = color + diffuse + specular;
    }

    if material.reflectivity > 0.0 && depth < max_bounces {
        let reflect_dir = (-view_dir).reflect(hit.normal).normalize();
        let reflect_origin = hit.point + hit.normal * BIAS;
        let reflect_ray = Ray::new(reflect_origin, reflect_dir);
        let reflected_color = trace(&reflect_ray, scene, depth + 1, max_bounces);
        color = color * (1.0 - material.reflectivity) + reflected_color * material.reflectivity;
    }

    color.clamp(0.0, 1.0)
}
