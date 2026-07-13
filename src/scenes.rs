use crate::camera::Camera;
use crate::light::Light;
use crate::material::Material;
use crate::objects::{Cube, Cylinder, Plane, Sphere};
use crate::scene::Scene;
use crate::vec3::{Point3, Vec3};

pub struct SceneBuild {
    pub scene: Scene,
    pub camera: Camera,
}

fn ground_plane() -> Plane {
    Plane::new(
        Point3::new(0.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::new(Vec3::new(0.6, 0.6, 0.65)),
    )
}

/// Scene 1: a single sphere, normal brightness.
pub fn scene_sphere(aspect_ratio: f64) -> SceneBuild {
    let scene = Scene::new()
        .with_ambient(0.15)
        .add(ground_plane())
        .add(Sphere::new(Point3::new(0.0, 0.5, -3.0), 1.0, Material::new(Vec3::new(0.9, 0.2, 0.2))))
        .with_light(Light::new(Point3::new(4.0, 5.0, 0.0), 1.0));

    let camera = Camera::new(
        Point3::new(0.0, 1.5, 4.0),
        Point3::new(0.0, 0.3, -3.0),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        aspect_ratio,
    );

    SceneBuild { scene, camera }
}

/// Scene 2: a flat plane + a cube, dimmer light than scene 1 to show brightness control.
pub fn scene_plane_cube(aspect_ratio: f64) -> SceneBuild {
    let scene = Scene::new()
        .with_ambient(0.1)
        .add(ground_plane())
        .add(Cube::new(Point3::new(0.0, 0.0, -3.0), 1.4, Material::new(Vec3::new(0.2, 0.5, 0.9))))
        .with_light(Light::new(Point3::new(4.0, 5.0, 0.0), 0.4));

    let camera = Camera::new(
        Point3::new(0.0, 1.5, 4.0),
        Point3::new(0.0, 0.0, -3.0),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        aspect_ratio,
    );

    SceneBuild { scene, camera }
}

fn all_objects_scene() -> Scene {
    Scene::new()
        .with_ambient(0.15)
        .add(ground_plane())
        .add(Sphere::new(Point3::new(-2.2, 0.0, -4.0), 1.0, Material::new(Vec3::new(0.9, 0.2, 0.2))))
        .add(Cube::new(Point3::new(0.3, -0.3, -3.0), 1.2, Material::new(Vec3::new(0.2, 0.5, 0.9))))
        .add(Cylinder::new(
            Point3::new(2.2, -1.0, -4.0),
            Vec3::new(0.0, 1.0, 0.0),
            1.6,
            0.7,
            Material::new(Vec3::new(0.2, 0.8, 0.3)),
        ))
        .with_light(Light::new(Point3::new(4.0, 6.0, 2.0), 1.0))
}

/// Scene 3: one of each object type (sphere, cube, cylinder, plane).
pub fn scene_all_objects(aspect_ratio: f64) -> SceneBuild {
    let scene = all_objects_scene();
    let camera = Camera::new(
        Point3::new(0.0, 2.0, 5.0),
        Point3::new(0.0, 0.0, -4.0),
        Vec3::new(0.0, 1.0, 0.0),
        50.0,
        aspect_ratio,
    );
    SceneBuild { scene, camera }
}

/// Scene 4: same scene as #3, viewed from a different camera position/angle.
pub fn scene_all_objects_alt_camera(aspect_ratio: f64) -> SceneBuild {
    let scene = all_objects_scene();
    let camera = Camera::new(
        Point3::new(-5.0, 3.0, -1.0),
        Point3::new(0.0, 0.0, -4.0),
        Vec3::new(0.0, 1.0, 0.0),
        55.0,
        aspect_ratio,
    );
    SceneBuild { scene, camera }
}
