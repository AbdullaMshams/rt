mod camera;
mod hittable;
mod light;
mod material;
mod objects;
mod ppm;
mod ray;
mod scene;
mod scenes;
mod shading;
mod vec3;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use clap::{Parser, ValueEnum};

use camera::Camera;
use scene::Scene;
use vec3::Color;

#[derive(Copy, Clone, Debug, ValueEnum)]
enum SceneChoice {
    Sphere,
    PlaneCube,
    AllObjects,
    AllObjectsAltCamera,
}

/// A simple ray tracer that renders a scene to a .ppm image.
#[derive(Parser, Debug)]
#[command(name = "rt")]
struct Args {
    /// Which built-in scene to render.
    #[arg(long, value_enum, default_value_t = SceneChoice::Sphere)]
    scene: SceneChoice,

    /// Output image width in pixels.
    #[arg(long, default_value_t = 300)]
    width: usize,

    /// Output image height in pixels.
    #[arg(long, default_value_t = 200)]
    height: usize,

    /// Multiplies every light's brightness in the chosen scene (1.0 = scene default).
    #[arg(long, default_value_t = 1.0)]
    brightness: f64,

    /// Where to write the .ppm file. Defaults to stdout (so `cargo run -- ... > out.ppm` works).
    #[arg(long)]
    out: Option<String>,
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let aspect_ratio = args.width as f64 / args.height as f64;

    let build = match args.scene {
        SceneChoice::Sphere => scenes::scene_sphere(aspect_ratio),
        SceneChoice::PlaneCube => scenes::scene_plane_cube(aspect_ratio),
        SceneChoice::AllObjects => scenes::scene_all_objects(aspect_ratio),
        SceneChoice::AllObjectsAltCamera => scenes::scene_all_objects_alt_camera(aspect_ratio),
    };
    let mut scene = build.scene;
    let camera = build.camera;

    for light in &mut scene.lights {
        light.brightness *= args.brightness;
    }

    let pixels = render(&scene, &camera, args.width, args.height);

    match args.out {
        Some(path) => {
            let mut writer = BufWriter::new(File::create(path)?);
            ppm::write_ppm(&mut writer, args.width, args.height, &pixels)
        }
        None => {
            let stdout = io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            let result = ppm::write_ppm(&mut writer, args.width, args.height, &pixels);
            writer.flush()?;
            result
        }
    }
}

fn render(scene: &Scene, camera: &Camera, width: usize, height: usize) -> Vec<Color> {
    let mut pixels = Vec::with_capacity(width * height);

    // Rows are written top-to-bottom (per the .ppm format), but the camera's
    // `t` coordinate is bottom-to-top, so row 0 (top) maps to t = 1.0.
    for row in 0..height {
        let t = 1.0 - (row as f64 / (height - 1).max(1) as f64);
        for col in 0..width {
            let s = col as f64 / (width - 1).max(1) as f64;
            let ray = camera.get_ray(s, t);

            let color = match scene.closest_hit(&ray, 0.001, f64::INFINITY) {
                Some(hit) => {
                    let view_dir = -ray.direction.normalize();
                    shading::color_at(&hit, scene, view_dir)
                }
                None => scene.background,
            };
            pixels.push(color);
        }
    }

    pixels
}
