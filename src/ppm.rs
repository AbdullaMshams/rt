use std::io::{self, Write};

use crate::vec3::Color;

/// Writes a P3 (ASCII) PPM image to `out`: header, then one "r g b" line
/// per pixel, row by row from top-left to bottom-right, as the subject
/// describes. `pixels` must contain exactly `width * height` colors with
/// each channel in 0.0..=1.0.
pub fn write_ppm<W: Write>(out: &mut W, width: usize, height: usize, pixels: &[Color]) -> io::Result<()> {
    assert_eq!(pixels.len(), width * height, "pixel buffer size must match width*height");

    writeln!(out, "P3")?;
    writeln!(out, "{} {}", width, height)?;
    writeln!(out, "255")?;

    let mut buf = String::with_capacity(pixels.len() * 12);
    for color in pixels {
        let (r, g, b) = to_byte_rgb(*color);
        buf.push_str(&format!("{} {} {}\n", r, g, b));
    }
    out.write_all(buf.as_bytes())
}

fn to_byte_rgb(color: Color) -> (u8, u8, u8) {
    let c = color.clamp(0.0, 1.0);
    (
        (c.x * 255.0).round() as u8,
        (c.y * 255.0).round() as u8,
        (c.z * 255.0).round() as u8,
    )
}
