use crate::error::EchogramError;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Named missing mark. Magenta is not on the intensity ramp.
pub const MISSING_RGB: [u8; 3] = [255, 0, 255];

/// Map a finite value onto a dark-to-yellow intensity ramp.
pub fn intensity_rgb(value: f64, vmin: f64, vmax: f64) -> [u8; 3] {
    let t = if vmax > vmin {
        ((value - vmin) / (vmax - vmin)).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let stops: [(f64, [f64; 3]); 4] = [
        (0.00, [8.0, 12.0, 48.0]),
        (0.33, [20.0, 90.0, 140.0]),
        (0.66, [40.0, 180.0, 160.0]),
        (1.00, [240.0, 230.0, 90.0]),
    ];
    let mut i = 0;
    while i + 1 < stops.len() && t > stops[i + 1].0 {
        i += 1;
    }
    let (t0, c0) = stops[i];
    let (t1, c1) = stops[i + 1];
    let u = if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 };
    [
        lerp_u8(c0[0], c1[0], u),
        lerp_u8(c0[1], c1[1], u),
        lerp_u8(c0[2], c1[2], u),
    ]
}

fn lerp_u8(a: f64, b: f64, t: f64) -> u8 {
    (a + (b - a) * t).round().clamp(0.0, 255.0) as u8
}

pub fn write_ppm_p6(
    path: &Path,
    width: usize,
    height: usize,
    rgb: &[u8],
) -> Result<(), EchogramError> {
    let expected = width
        .checked_mul(height)
        .and_then(|n| n.checked_mul(3))
        .ok_or(EchogramError::ImageTooLarge)?;
    if rgb.len() != expected {
        return Err(EchogramError::ImageTooLarge);
    }
    let file = File::create(path).map_err(|err| EchogramError::Io {
        message: format!("{}: {err}", path.display()),
    })?;
    let mut out = BufWriter::new(file);
    write!(out, "P6\n{width} {height}\n255\n").map_err(|err| EchogramError::Io {
        message: format!("{}: {err}", path.display()),
    })?;
    out.write_all(rgb).map_err(|err| EchogramError::Io {
        message: format!("{}: {err}", path.display()),
    })?;
    out.flush().map_err(|err| EchogramError::Io {
        message: format!("{}: {err}", path.display()),
    })?;
    Ok(())
}
