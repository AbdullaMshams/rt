use crate::hittable::HitRecord;
use crate::scene::Scene;
use crate::vec3::{Color, Vec3};

/// How far off the surface to nudge a shadow ray's origin, so it doesn't
/// immediately re-intersect the same surface it just left due to floating
/// point rounding ("shadow acne").
const SHADOW_BIAS: f64 = 1e-4;

/// Computes the final color at a hit point: ambient light, plus for each
/// light in the scene, diffuse + specular contribution if the point isn't
/// in shadow from that light.
pub fn color_at(hit: &HitRecord, scene: &Scene, view_dir: Vec3) -> Color {
    let material = &hit.material;
    // Base ambient term: keeps shadowed/unlit surfaces visible instead of pure black.
    let mut color = material.color * (material.ambient * scene.ambient);

    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let distance_to_light = to_light.length();
        let light_dir = to_light / distance_to_light;

        let shadow_origin = hit.point + hit.normal * SHADOW_BIAS;
        let shadow_ray = crate::ray::Ray::new(shadow_origin, light_dir);
        let in_shadow = scene
            .closest_hit(&shadow_ray, 0.001, distance_to_light)
            .is_some();
        if in_shadow {
            continue;
        }

        let diffuse_strength = hit.normal.dot(light_dir).max(0.0);
        let diffuse = material.color * (material.diffuse * diffuse_strength * light.brightness);

        let reflected = (-light_dir).reflect(hit.normal);
        let specular_strength = (-reflected).dot(view_dir).max(0.0).powf(material.shininess);
        let specular = Color::splat(1.0) * (material.specular * specular_strength * light.brightness);

        color = color + diffuse + specular;
    }

    color.clamp(0.0, 1.0)
}
