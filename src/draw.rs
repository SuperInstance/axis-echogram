use crate::error::EchogramError;
use crate::input::{cell_at, validate, Cell, Layout, SliceInput};
use crate::ppm::{intensity_rgb, write_ppm_p6, MISSING_RGB};
use std::path::{Path, PathBuf};

/// Default pixels per cell. A `[16, 8]` slice becomes a `128 x 64` image.
pub const DEFAULT_CELL_PX: usize = 8;

/// Drawing options. This crate draws intensity. It does not pick axes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawOptions {
    /// Pixel block size for one slice cell. Must be `>= 1`.
    pub cell_px: usize,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self {
            cell_px: DEFAULT_CELL_PX,
        }
    }
}

/// Success record. The picture is one slice. It is not a proof.
#[derive(Clone, Debug, PartialEq)]
pub struct EchogramView {
    pub time_axis: String,
    pub value_axis: String,
    pub axes: Vec<String>,
    pub shape: Vec<usize>,
    pub time_extent: usize,
    pub value_extent: usize,
    pub vmin: f64,
    pub vmax: f64,
    pub missing_count: usize,
    pub width: usize,
    pub height: usize,
    pub cell_px: usize,
    pub path: PathBuf,
    pub encoding: &'static str,
    pub missing_mark: &'static str,
    /// Always `false`. This crate never materializes a rank-100 tensor.
    pub dense_rank100_materialized: bool,
}

/// Draw with the default cell size.
pub fn draw_echogram(
    slice: &SliceInput,
    path: impl AsRef<Path>,
) -> Result<EchogramView, EchogramError> {
    draw_echogram_with(slice, path, &DrawOptions::default())
}

/// Draw a PPM `P6` echogram. Time is horizontal. The value axis is vertical.
pub fn draw_echogram_with(
    slice: &SliceInput,
    path: impl AsRef<Path>,
    options: &DrawOptions,
) -> Result<EchogramView, EchogramError> {
    let layout = validate(slice)?;
    if options.cell_px == 0 {
        return Err(EchogramError::ImageTooLarge);
    }
    let width = layout
        .time_extent
        .checked_mul(options.cell_px)
        .ok_or(EchogramError::ImageTooLarge)?;
    let height = layout
        .value_extent
        .checked_mul(options.cell_px)
        .ok_or(EchogramError::ImageTooLarge)?;
    let pixel_count = width
        .checked_mul(height)
        .ok_or(EchogramError::ImageTooLarge)?;
    let byte_count = pixel_count
        .checked_mul(3)
        .ok_or(EchogramError::ImageTooLarge)?;

    let (vmin, vmax, missing_count) = range_of(slice)?;
    let mut rgb = vec![0u8; byte_count];
    paint(slice, &layout, options.cell_px, width, vmin, vmax, &mut rgb);

    let path = path.as_ref();
    write_ppm_p6(path, width, height, &rgb)?;

    Ok(EchogramView {
        time_axis: layout.time_axis,
        value_axis: layout.value_axis,
        axes: slice.axes.clone(),
        shape: slice.shape.clone(),
        time_extent: layout.time_extent,
        value_extent: layout.value_extent,
        vmin,
        vmax,
        missing_count,
        width,
        height,
        cell_px: options.cell_px,
        path: path.to_path_buf(),
        encoding: "intensity",
        missing_mark: "magenta",
        dense_rank100_materialized: false,
    })
}

/// A view record is a picture of one slice. This always refuses.
pub fn certify_view(_view: &EchogramView) -> Result<(), EchogramError> {
    Err(EchogramError::PrettyViewAsProof)
}

fn range_of(slice: &SliceInput) -> Result<(f64, f64, usize), EchogramError> {
    let mut vmin = f64::INFINITY;
    let mut vmax = f64::NEG_INFINITY;
    let mut missing_count = 0usize;
    let mut finite = 0usize;
    for cell in &slice.cells {
        match cell {
            Cell::Missing => missing_count += 1,
            Cell::Value(v) => {
                finite += 1;
                if *v < vmin {
                    vmin = *v;
                }
                if *v > vmax {
                    vmax = *v;
                }
            }
        }
    }
    if finite == 0 {
        return Err(EchogramError::NoFiniteCells);
    }
    Ok((vmin, vmax, missing_count))
}

fn paint(
    slice: &SliceInput,
    layout: &Layout,
    cell_px: usize,
    width: usize,
    vmin: f64,
    vmax: f64,
    rgb: &mut [u8],
) {
    for value in 0..layout.value_extent {
        for time in 0..layout.time_extent {
            let color = match cell_at(slice, layout, time, value) {
                Cell::Missing => MISSING_RGB,
                Cell::Value(v) => intensity_rgb(v, vmin, vmax),
            };
            let x0 = time * cell_px;
            let y0 = value * cell_px;
            for dy in 0..cell_px {
                for dx in 0..cell_px {
                    let x = x0 + dx;
                    let y = y0 + dy;
                    let i = (y * width + x) * 3;
                    rgb[i] = color[0];
                    rgb[i + 1] = color[1];
                    rgb[i + 2] = color[2];
                }
            }
        }
    }
}
