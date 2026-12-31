//! Draw a 1-axis-over-time echogram from an already materialized slice.
//!
//! Time is the horizontal axis. The value axis is the vertical axis.
//! This crate does not pick axes, does not materialize a rank-100 tensor,
//! and does not prove the tensor. Missing cells stay distinct from `0.0`.
//!
//! ```
//! use axis_echogram::{draw_echogram, Cell, SliceInput};
//! use std::env;
//!
//! let slice = SliceInput {
//!     axes: vec!["time".into(), "depth".into()],
//!     shape: vec![2, 2],
//!     cells: vec![
//!         Cell::Value(0.0),
//!         Cell::Value(1.0),
//!         Cell::Value(2.0),
//!         Cell::Missing,
//!     ],
//!     time_axis: "time".into(),
//! };
//! let path = env::temp_dir().join("axis-echogram-doctest.ppm");
//! let view = draw_echogram(&slice, &path).unwrap();
//! assert_eq!(view.shape, vec![2, 2]);
//! assert_eq!(view.time_axis, "time");
//! assert_eq!(view.value_axis, "depth");
//! assert_eq!(view.vmin, 0.0);
//! assert_eq!(view.vmax, 2.0);
//! assert!(!view.dense_rank100_materialized);
//! ```

#![forbid(unsafe_code)]

mod draw;
mod error;
mod fixture;
mod input;
mod ppm;

pub use draw::{
    certify_view, draw_echogram, draw_echogram_with, DrawOptions, EchogramView, DEFAULT_CELL_PX,
};
pub use error::EchogramError;
pub use fixture::{load_time_depth_fixture, TIME_DEPTH_16X8_JSON};
pub use input::{Cell, SliceInput};
pub use ppm::MISSING_RGB;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{cell_at, validate};
    use crate::ppm::intensity_rgb;
    use std::fs;
    use std::path::PathBuf;

    fn temp_ppm(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-out");
        fs::create_dir_all(&dir).expect("test-out");
        dir.join(name)
    }

    fn tiny() -> SliceInput {
        SliceInput {
            axes: vec!["time".into(), "depth".into()],
            shape: vec![2, 2],
            cells: vec![
                Cell::Value(0.0),
                Cell::Value(1.0),
                Cell::Value(2.0),
                Cell::Value(3.0),
            ],
            time_axis: "time".into(),
        }
    }

    #[test]
    fn fixture_shape_is_16_by_8() {
        let slice = load_time_depth_fixture().expect("fixture");
        assert_eq!(slice.axes, vec!["time".to_string(), "depth".to_string()]);
        assert_eq!(slice.shape, vec![16, 8]);
        assert_eq!(slice.cells.len(), 128);
        assert_eq!(slice.time_axis, "time");
        match slice.cells[0] {
            Cell::Value(v) => assert!((v - 63.524002).abs() < 1e-9),
            Cell::Missing => panic!("first cell missing"),
        }
    }

    #[test]
    fn time_first_layout_reads_row_major() {
        let slice = tiny();
        let layout = validate(&slice).unwrap();
        assert!(layout.time_is_first);
        assert_eq!(layout.time_extent, 2);
        assert_eq!(layout.value_extent, 2);
        assert_eq!(cell_at(&slice, &layout, 0, 0), Cell::Value(0.0));
        assert_eq!(cell_at(&slice, &layout, 0, 1), Cell::Value(1.0));
        assert_eq!(cell_at(&slice, &layout, 1, 0), Cell::Value(2.0));
        assert_eq!(cell_at(&slice, &layout, 1, 1), Cell::Value(3.0));
    }

    #[test]
    fn value_first_layout_reads_row_major() {
        let slice = SliceInput {
            axes: vec!["depth".into(), "time".into()],
            shape: vec![2, 2],
            cells: vec![
                Cell::Value(0.0),
                Cell::Value(2.0),
                Cell::Value(1.0),
                Cell::Value(3.0),
            ],
            time_axis: "time".into(),
        };
        let layout = validate(&slice).unwrap();
        assert!(!layout.time_is_first);
        assert_eq!(cell_at(&slice, &layout, 0, 0), Cell::Value(0.0));
        assert_eq!(cell_at(&slice, &layout, 1, 0), Cell::Value(2.0));
        assert_eq!(cell_at(&slice, &layout, 0, 1), Cell::Value(1.0));
        assert_eq!(cell_at(&slice, &layout, 1, 1), Cell::Value(3.0));
    }

    #[test]
    fn missing_stays_distinct_from_zero() {
        assert_ne!(Cell::Missing, Cell::Value(0.0));
        assert_eq!(Cell::Value(0.0).value(), Some(0.0));
        assert_eq!(Cell::Missing.value(), None);
    }

    #[test]
    fn intensity_endpoints_differ() {
        let low = intensity_rgb(0.0, 0.0, 1.0);
        let high = intensity_rgb(1.0, 0.0, 1.0);
        assert_ne!(low, high);
        assert_ne!(low, MISSING_RGB);
        assert_ne!(high, MISSING_RGB);
    }

    #[test]
    fn draw_writes_p6_and_view_record() {
        let path = temp_ppm("unit-tiny.ppm");
        let view = draw_echogram(&tiny(), &path).unwrap();
        assert_eq!(view.axes, vec!["time".to_string(), "depth".to_string()]);
        assert_eq!(view.shape, vec![2, 2]);
        assert_eq!(view.vmin, 0.0);
        assert_eq!(view.vmax, 3.0);
        assert_eq!(view.width, 2 * DEFAULT_CELL_PX);
        assert_eq!(view.height, 2 * DEFAULT_CELL_PX);
        assert!(!view.dense_rank100_materialized);
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"P6\n"));
        let header_end = bytes
            .windows(4)
            .position(|w| w == b"255\n")
            .expect("maxval")
            + 4;
        assert_eq!(bytes.len() - header_end, view.width * view.height * 3);
    }

    #[test]
    fn certify_view_always_refuses() {
        let path = temp_ppm("unit-certify.ppm");
        let view = draw_echogram(&tiny(), &path).unwrap();
        assert_eq!(certify_view(&view), Err(EchogramError::PrettyViewAsProof));
    }
}
