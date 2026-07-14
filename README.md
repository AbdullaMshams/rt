# rt — a ray tracer

A ray tracer written in Rust that renders a 3D scene of spheres, cubes,
cylinders and planes into a `.ppm` image, with per-pixel lighting,
shadows, a gradient sky, checkerboard surfaces, anti-aliasing, and
mirror reflections.

![showcase render](images/showcase.png)

## How it works

Instead of converting 3D shapes into pixels the way a rasterizer does, a
ray tracer works backwards: for every pixel of the output image, it shoots
a ray from the camera through that pixel out into the scene, and asks
"what does this ray hit first, and what color should that point be?"

For each pixel:

1. **Cast a primary ray** from the camera through that pixel.
2. **Find the closest object it hits** (sphere, cube, cylinder or plane) —
   every object type knows how to test whether/where a ray intersects it.
3. **If nothing was hit**, the pixel gets the sky color — a gradient from
   a horizon color to a zenith color, based on how much the ray points
   upward (`Scene::sky_color` in `src/scene.rs`), instead of flat black.
4. **If something was hit**, compute its color:
   - Look up the surface's base color at that exact point — either a flat
     color, or a **checkerboard pattern** evaluated from the point's
     position (`Material::color_at` in `src/material.rs`).
   - Add a small **ambient** term so shadowed areas aren't pure black.
   - For each light in the scene, cast a **shadow ray** from the hit point
     toward the light. If another object blocks that ray, the point is in
     shadow from that light and contributes nothing.
   - Otherwise, add **diffuse** light (brighter when the surface faces the
     light more directly) and a **specular** highlight (a small bright spot
     where the reflection lines up with the camera).
   - If the material is reflective and there's bounce budget left, cast a
     **reflection ray** and recursively repeat this whole process from the
     hit point in the mirror direction, blending the result in
     (`shading::trace` in `src/shading.rs`).
5. Write the final RGB color as one line of the output `.ppm` file.

To reduce jagged ("aliased") edges, each pixel can be split into an
`aa × aa` grid of sub-samples, each cast as its own ray and averaged —
see `--aa` below.

## Building and running

```sh
cargo build --release
./target/release/rt --scene sphere --width 800 --height 600 --out out.ppm
```

Or use `cargo run` directly, redirecting stdout (the default output target
if `--out` is omitted):

```sh
cargo run --release -- --scene sphere --width 800 --height 600 > out.ppm
```

Open a `.ppm` file with Preview (macOS), GIMP, or any PPM-capable image
viewer.

While iterating on scenes/code, use a small resolution (e.g. the 300x200
default) — rendering is fast (well under a second even at 800x600 with the
scenes in this repo), but bigger custom scenes with many objects will
naturally take longer.

### CLI flags

| Flag | Meaning | Default |
|---|---|---|
| `--scene <name>` | Which built-in scene to render: `sphere`, `plane-cube`, `all-objects`, `all-objects-alt-camera`, `showcase` | `sphere` |
| `--width <n>` | Output image width in pixels | `300` |
| `--height <n>` | Output image height in pixels | `200` |
| `--brightness <f>` | Multiplies every light's brightness in the chosen scene (`1.0` = scene default, `0.5` = half as bright) | `1.0` |
| `--aa <n>` | Anti-aliasing quality: casts `n × n` rays per pixel and averages them for smoother edges. `1` = off | `1` |
| `--max-bounces <n>` | Bonus: how many times a ray is allowed to bounce off reflective materials. `0` disables reflections entirely (mirror materials render flat) | `0` |
| `--out <path>` | Write to a file instead of stdout | stdout |

While the render runs, a progress bar and timing summary print to stderr
(stdout stays a clean pixel stream, so `> out.ppm` redirection is never
polluted by status text).

The 4 required images live in `images/` and were generated with:

```sh
./target/release/rt --scene sphere --width 800 --height 600 --aa 2 --out images/scene1_sphere.ppm
./target/release/rt --scene plane-cube --width 800 --height 600 --aa 2 --out images/scene2_plane_cube.ppm
./target/release/rt --scene all-objects --width 800 --height 600 --aa 2 --out images/scene3_all_objects.ppm
./target/release/rt --scene all-objects-alt-camera --width 800 --height 600 --aa 2 --out images/scene4_all_objects_alt_camera.ppm
```

The showcase render above (`images/showcase.ppm` / `.png`) uses the bonus
reflection feature and was generated with:

```sh
./target/release/rt --scene showcase --width 800 --height 600 --aa 3 --max-bounces 4 --out images/showcase.ppm
```

## Creating objects

Scenes are built in Rust in `src/scenes.rs`. A `Scene` is assembled with a
builder pattern: start from `Scene::new()`, then `.add(...)` objects and
`.with_light(...)` lights.

```rust
use crate::material::Material;
use crate::objects::{Cube, Cylinder, Plane, Sphere};
use crate::vec3::{Point3, Vec3};

let scene = Scene::new()
    // Sphere: center point + radius + material (color/shading weights)
    .add(Sphere::new(Point3::new(0.0, 0.5, -3.0), 1.0, Material::new(Vec3::new(0.9, 0.2, 0.2))))

    // Plane: any point on the plane + its normal (which way it faces) + material
    .add(Plane::new(Point3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Material::new(Vec3::new(0.6, 0.6, 0.65))))

    // Cube: center point + total side length + material
    .add(Cube::new(Point3::new(0.3, -0.3, -3.0), 1.2, Material::new(Vec3::new(0.2, 0.5, 0.9))))

    // Cylinder: base point (bottom cap center) + axis direction + height + radius + material
    .add(Cylinder::new(Point3::new(2.2, -1.0, -4.0), Vec3::new(0.0, 1.0, 0.0), 1.6, 0.7, Material::new(Vec3::new(0.2, 0.8, 0.3))));
```

To move any object, change the point(s) passed into its constructor —
e.g. change a sphere's center from `(0.0, 0.5, -3.0)` to `(1.0, 1.0, 1.0)`
to render it centered on that point instead.

### Material variants

Beyond a flat `Material::new(color)`, two more constructors add visual
variety without touching any object/intersection code:

```rust
// Two-tone checkerboard, e.g. for a floor: primary color, secondary
// color, and cell size in world units.
Material::checkered(Vec3::new(0.75, 0.75, 0.8), Vec3::new(0.22, 0.22, 0.28), 1.0)

// A mirror-finish material (low diffuse, high reflectivity) — only
// visibly reflects when rendered with --max-bounces > 0.
Material::mirror(Vec3::new(0.9, 0.9, 0.95))

// Or dial in reflectivity on any material by hand:
Material::new(Vec3::new(0.95, 0.8, 0.15)).with_reflectivity(0.25)
```

## Changing brightness

Two ways:

- **Per-scene, in code**: each `Light::new(position, brightness)` in
  `src/scenes.rs` takes a brightness value (`1.0` = full strength). Scene 2
  (`plane-cube`) deliberately uses `0.4` instead of `1.0` to render dimmer
  than scene 1.
- **At render time, from the CLI**: `--brightness <factor>` multiplies
  every light's brightness in whichever scene you picked, without editing
  code:

  ```sh
  cargo run --release -- --scene sphere --brightness 0.3 > dim.ppm
  ```

There's also a global `scene.ambient` value (set via `.with_ambient(...)`
when building a scene) that controls how visible surfaces are even with no
direct light on them.

## Changing the camera position and angle

A `Camera` is built with `Camera::new(position, look_at, up, vfov_degrees, aspect_ratio)`:

```rust
use crate::camera::Camera;
use crate::vec3::{Point3, Vec3};

let camera = Camera::new(
    Point3::new(0.0, 1.5, 4.0),   // where the camera sits
    Point3::new(0.0, 0.3, -3.0),  // the point it looks at
    Vec3::new(0.0, 1.0, 0.0),     // "up" direction (almost always +Y)
    45.0,                          // vertical field of view, in degrees
    aspect_ratio,                  // matches the output image's width/height
);
```

`scenes.rs`'s `scene_all_objects` and `scene_all_objects_alt_camera`
render the exact same scene from two different `Camera`s (different
`position`/`look_at`) — that's scenes 3 and 4 of the required renders,
and the pattern to follow for any new viewpoint.

## Adding a new scene

Add a new function to `src/scenes.rs` following the pattern of the
existing ones (build a `Scene`, build a `Camera`, return a `SceneBuild`),
then add a matching variant to the `SceneChoice` enum and `match` in
`src/main.rs`.

## Project layout

| File | Responsibility |
|---|---|
| `src/vec3.rs` | The one 3D vector/point/color math type and its operations |
| `src/ray.rs` | `Ray { origin, direction }` |
| `src/camera.rs` | Maps a pixel to a primary ray, given the camera's position/orientation/FOV |
| `src/hittable.rs` | The `Hittable` trait every object implements, and `HitRecord` |
| `src/objects/` | `Sphere`, `Plane`, `Cylinder`, `Cube` — one file per shape |
| `src/material.rs` | Per-object color/pattern + ambient/diffuse/specular/shininess/reflectivity weights |
| `src/light.rs` | Point light: position + brightness |
| `src/scene.rs` | Holds all objects/lights/sky gradient, finds the closest hit for a ray |
| `src/shading.rs` | Recursively traces a ray: ambient + diffuse + specular + shadows + mirror bounces |
| `src/scenes.rs` | The 4 required built-in scenes, plus the bonus `showcase` scene |
| `src/ppm.rs` | Writes the `.ppm` (P3) file format |
| `src/terminal.rs` | Hand-rolled ANSI banner/progress-bar/timing output (stderr only) |
| `src/main.rs` | CLI parsing and the per-pixel (super-sampled) render loop |

## Testing

```sh
cargo test
```

Runs unit tests for the vector math (`vec3.rs`) and each object's
ray-intersection logic (`objects/*.rs`) against hand-computed expected
hit points, plus miss cases.

## Bonuses

- **Reflections** — `shading::trace` recursively bounces rays off
  materials with `reflectivity > 0`, up to `--max-bounces` times (default
  `0`, i.e. off, so the 4 mandatory renders are unaffected unless you
  explicitly opt in).
- **Anti-aliasing** — `--aa <n>` super-samples each pixel on an `n × n`
  grid and averages the result, smoothing jagged edges.
- **Procedural checkerboard pattern** — `Material::checkered(...)`
  computes a two-tone pattern from the hit point instead of a flat color.
- **Gradient sky** — `Scene::sky_color` replaces the old flat background
  color with a horizon-to-zenith gradient, customizable per scene via
  `.with_background(...)`.
- **Themed CLI presentation** — `src/terminal.rs` prints a colored banner,
  a live progress bar, and a render-time summary to stderr while
  rendering, without any external crate.

Not implemented: refraction/transparency, textures (image-mapped),
particles, fluids. The `Material` struct's `reflectivity`/`pattern`
fields were built with enough headroom that refraction (a `transparency`
+ `refractive_index` field, recursing the same way reflections do) would
be the natural next addition.
