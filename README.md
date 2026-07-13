# rt — a ray tracer

A ray tracer written in Rust that renders a 3D scene of spheres, cubes,
cylinders and planes into a `.ppm` image, with per-pixel lighting and
shadows.

## How it works

Instead of converting 3D shapes into pixels the way a rasterizer does, a
ray tracer works backwards: for every pixel of the output image, it shoots
a ray from the camera through that pixel out into the scene, and asks
"what does this ray hit first, and what color should that point be?"

For each pixel:

1. **Cast a primary ray** from the camera through that pixel.
2. **Find the closest object it hits** (sphere, cube, cylinder or plane) —
   every object type knows how to test whether/where a ray intersects it.
3. **If nothing was hit**, the pixel gets the background color.
4. **If something was hit**, compute its color:
   - Add a small **ambient** term so shadowed areas aren't pure black.
   - For each light in the scene, cast a **shadow ray** from the hit point
     toward the light. If another object blocks that ray, the point is in
     shadow from that light and contributes nothing.
   - Otherwise, add **diffuse** light (brighter when the surface faces the
     light more directly) and a **specular** highlight (a small bright spot
     where the reflection lines up with the camera).
5. Write the final RGB color as one line of the output `.ppm` file.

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
| `--scene <name>` | Which built-in scene to render: `sphere`, `plane-cube`, `all-objects`, `all-objects-alt-camera` | `sphere` |
| `--width <n>` | Output image width in pixels | `300` |
| `--height <n>` | Output image height in pixels | `200` |
| `--brightness <f>` | Multiplies every light's brightness in the chosen scene (`1.0` = scene default, `0.5` = half as bright) | `1.0` |
| `--out <path>` | Write to a file instead of stdout | stdout |

The 4 required images live in `images/` and were generated with:

```sh
./target/release/rt --scene sphere --width 800 --height 600 --out images/scene1_sphere.ppm
./target/release/rt --scene plane-cube --width 800 --height 600 --out images/scene2_plane_cube.ppm
./target/release/rt --scene all-objects --width 800 --height 600 --out images/scene3_all_objects.ppm
./target/release/rt --scene all-objects-alt-camera --width 800 --height 600 --out images/scene4_all_objects_alt_camera.ppm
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
| `src/material.rs` | Per-object color + ambient/diffuse/specular/shininess weights |
| `src/light.rs` | Point light: position + brightness |
| `src/scene.rs` | Holds all objects/lights, finds the closest hit for a ray |
| `src/shading.rs` | Computes a hit point's final color (ambient + diffuse + specular + shadows) |
| `src/scenes.rs` | The 4 required built-in scenes |
| `src/ppm.rs` | Writes the `.ppm` (P3) file format |
| `src/main.rs` | CLI parsing and the per-pixel render loop |

## Testing

```sh
cargo test
```

Runs unit tests for the vector math (`vec3.rs`) and each object's
ray-intersection logic (`objects/*.rs`) against hand-computed expected
hit points, plus miss cases.

## Bonuses

Not implemented yet. The `Material` struct already has spare capacity
(ambient/diffuse/specular/shininess) so adding reflection/refraction later
just means recursing in `shading.rs` when a material is reflective/
transparent, gated behind a `-r`/`--reflections` flag as the subject
suggests, without needing to change any object or camera code.
