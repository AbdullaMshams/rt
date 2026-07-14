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
mod terminal;
mod vec3;

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::time::Instant;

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
    Showcase,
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

    /// Anti-aliasing quality: rays per pixel = aa*aa. 1 = off (one ray per
    /// pixel, jagged edges), 2-4 = smooth edges at the cost of aa^2 render time.
    #[arg(long, default_value_t = 1)]
    aa: usize,

    /// Bonus: max mirror-reflection bounces. 0 (default) disables
    /// reflections entirely, so materials with reflectivity still render
    /// flat — pass e.g. --max-bounces 4 to turn mirror surfaces on.
    #[arg(long, default_value_t = 0)]
    max_bounces: u32,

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
        SceneChoice::Showcase => scenes::scene_showcase(aspect_ratio),
    };
    let mut scene = build.scene;
    let camera = build.camera;

    for light in &mut scene.lights {
        light.brightness *= args.brightness;
    }

    // All status output (banner/progress/timing) goes to stderr, never
    // stdout — stdout is reserved for the .ppm pixel stream when --out is
    // omitted, so `cargo run -- ... > out.ppm` always produces a clean file.
    terminal::print_banner();
    terminal::print_render_info(&args_summary(&args));

    let started = Instant::now();
    let pixels = render(&scene, &camera, args.width, args.height, args.aa, args.max_bounces);
    let elapsed = started.elapsed();

    let result = match args.out {
        Some(ref path) => {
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
    };

    terminal::print_done(args.out.as_deref(), elapsed);
    result
}

fn args_summary(args: &Args) -> String {
    format!(
        "{:?}  {}x{}  aa={} (×{} rays/px)  bounces={}",
        args.scene,
        args.width,
        args.height,
        args.aa,
        args.aa * args.aa,
        args.max_bounces
    )
}

fn render(
    scene: &Scene,
    camera: &Camera,
    width: usize,
    height: usize,
    aa: usize,
    max_bounces: u32,
) -> Vec<Color> {
    let aa = aa.max(1);
    let samples = (aa * aa) as f64;
    let mut pixels = Vec::with_capacity(width * height);

    // Rows are written top-to-bottom (per the .ppm format), but the camera's
    // `t` coordinate is bottom-to-top, so row 0 (top) maps to t = 1.0.
    for row in 0..height {
        terminal::print_progress(row, height);
        for col in 0..width {
            let mut accum = Color::splat(0.0);
            for sub_row in 0..aa {
                for sub_col in 0..aa {
                    // Stratified supersampling: subdivide the pixel into an
                    // aa*aa grid and cast one ray through the center of each
                    // cell, then average — this is what smooths jagged edges.
                    let t = 1.0
                        - ((row as f64 + (sub_row as f64 + 0.5) / aa as f64) / height as f64);
                    let s = (col as f64 + (sub_col as f64 + 0.5) / aa as f64) / width as f64;
                    let ray = camera.get_ray(s, t);
                    accum = accum + shading::trace(&ray, scene, 0, max_bounces);
                }
            }
            pixels.push(accum / samples);
        }
    }
    terminal::print_progress_done(height);

    pixels
}
