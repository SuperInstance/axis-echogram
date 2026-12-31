use axis_echogram::{
    certify_view, draw_echogram, draw_echogram_with, load_time_depth_fixture, Cell, DrawOptions,
    EchogramError, SliceInput, DEFAULT_CELL_PX, MISSING_RGB,
};
use std::fs;
use std::path::{Path, PathBuf};

fn out_path(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-out");
    fs::create_dir_all(&dir).expect("test-out");
    dir.join(name)
}

fn read_ppm(path: &Path) -> (usize, usize, Vec<u8>) {
    let bytes = fs::read(path).expect("ppm");
    assert!(bytes.starts_with(b"P6\n"), "PPM magic must be P6");
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(64)]);
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("P6"));
    let dims = lines.next().expect("dims");
    let mut parts = dims.split_whitespace();
    let width: usize = parts.next().unwrap().parse().unwrap();
    let height: usize = parts.next().unwrap().parse().unwrap();
    assert_eq!(lines.next(), Some("255"));
    let header_end = bytes
        .windows(4)
        .position(|w| w == b"255\n")
        .expect("maxval")
        + 4;
    let rgb = bytes[header_end..].to_vec();
    assert_eq!(rgb.len(), width * height * 3);
    (width, height, rgb)
}

fn pixel(rgb: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let i = (y * width + x) * 3;
    [rgb[i], rgb[i + 1], rgb[i + 2]]
}

fn transpose_time_depth(slice: &SliceInput) -> SliceInput {
    assert_eq!(slice.axes, vec!["time".to_string(), "depth".to_string()]);
    assert_eq!(slice.shape, vec![16, 8]);
    let mut cells = vec![Cell::Missing; 128];
    for t in 0..16 {
        for d in 0..8 {
            cells[d * 16 + t] = slice.cells[t * 8 + d];
        }
    }
    SliceInput {
        axes: vec!["depth".into(), "time".into()],
        shape: vec![8, 16],
        cells,
        time_axis: "time".into(),
    }
}

#[test]
fn fixture_depth_over_time_shape_16_8_draws() {
    let slice = load_time_depth_fixture().expect("fixture");
    assert_eq!(slice.shape, vec![16, 8]);
    assert_eq!(slice.axes[0], "time");
    assert_eq!(slice.axes[1], "depth");
    let path = out_path("battle-time-depth-16x8.ppm");
    let view = draw_echogram(&slice, &path).expect("draw");
    assert_eq!(view.time_axis, "time");
    assert_eq!(view.value_axis, "depth");
    assert_eq!(view.shape, vec![16, 8]);
    assert_eq!(view.time_extent, 16);
    assert_eq!(view.value_extent, 8);
    assert!((view.vmin - (-21.652423)).abs() < 1e-9);
    assert!((view.vmax - 70.678405).abs() < 1e-9);
    assert_eq!(view.missing_count, 0);
    assert!(!view.dense_rank100_materialized);
    assert_eq!(view.encoding, "intensity");
    let (width, height, rgb) = read_ppm(&path);
    assert_eq!(width, 16 * DEFAULT_CELL_PX);
    assert_eq!(height, 8 * DEFAULT_CELL_PX);
    assert_eq!(view.width, width);
    assert_eq!(view.height, height);
    // Time is horizontal: left column is time 0, right column is time 15.
    let left = pixel(&rgb, width, 0, 0);
    let right = pixel(&rgb, width, width - 1, 0);
    assert_ne!(left, right);
}

#[test]
fn value_first_shape_8_16_matches_time_first_picture() {
    let time_first = load_time_depth_fixture().expect("fixture");
    let value_first = transpose_time_depth(&time_first);
    assert_eq!(value_first.shape, vec![8, 16]);
    let a = out_path("battle-layout-time-first.ppm");
    let b = out_path("battle-layout-value-first.ppm");
    let va = draw_echogram(&time_first, &a).unwrap();
    let vb = draw_echogram(&value_first, &b).unwrap();
    assert_eq!(va.time_extent, vb.time_extent);
    assert_eq!(va.value_extent, vb.value_extent);
    assert_eq!(va.vmin, vb.vmin);
    assert_eq!(va.vmax, vb.vmax);
    assert_eq!(vb.shape, vec![8, 16]);
    assert_eq!(vb.axes, vec!["depth".to_string(), "time".to_string()]);
    let (_, _, ra) = read_ppm(&a);
    let (_, _, rb) = read_ppm(&b);
    assert_eq!(ra, rb);
}

#[test]
fn missing_cell_is_not_drawn_as_zero() {
    let with_zero = SliceInput {
        axes: vec!["time".into(), "depth".into()],
        shape: vec![2, 1],
        cells: vec![Cell::Value(0.0), Cell::Value(1.0)],
        time_axis: "time".into(),
    };
    let with_missing = SliceInput {
        axes: vec!["time".into(), "depth".into()],
        shape: vec![2, 1],
        cells: vec![Cell::Missing, Cell::Value(1.0)],
        time_axis: "time".into(),
    };
    let pz = out_path("battle-zero.ppm");
    let pm = out_path("battle-missing.ppm");
    let vz = draw_echogram_with(&with_zero, &pz, &DrawOptions { cell_px: 1 }).unwrap();
    let vm = draw_echogram_with(&with_missing, &pm, &DrawOptions { cell_px: 1 }).unwrap();
    assert_eq!(vz.vmin, 0.0);
    assert_eq!(vm.vmin, 1.0);
    assert_eq!(vm.missing_count, 1);
    let (_, _, rz) = read_ppm(&pz);
    let (wm, _, rm) = read_ppm(&pm);
    let zero_px = pixel(&rz, 2, 0, 0);
    let missing_px = pixel(&rm, wm, 0, 0);
    assert_ne!(zero_px, missing_px);
    assert_eq!(missing_px, MISSING_RGB);
}

#[test]
fn wrong_rank_is_refused() {
    let slice = SliceInput {
        axes: vec!["time".into()],
        shape: vec![16],
        cells: vec![Cell::Value(1.0); 16],
        time_axis: "time".into(),
    };
    let err = draw_echogram(&slice, out_path("battle-rank.ppm")).unwrap_err();
    assert_eq!(err, EchogramError::WrongRank { rank: 1 });

    let rank3 = SliceInput {
        axes: vec!["time".into(), "depth".into(), "range".into()],
        shape: vec![16, 8, 8],
        cells: vec![Cell::Value(1.0); 16 * 8 * 8],
        time_axis: "time".into(),
    };
    let err = draw_echogram(&rank3, out_path("battle-rank3.ppm")).unwrap_err();
    assert_eq!(err, EchogramError::WrongRank { rank: 3 });
}

#[test]
fn duplicate_axis_names_are_refused() {
    let slice = SliceInput {
        axes: vec!["depth".into(), "depth".into()],
        shape: vec![8, 8],
        cells: vec![Cell::Value(1.0); 64],
        time_axis: "depth".into(),
    };
    let err = draw_echogram(&slice, out_path("battle-dup.ppm")).unwrap_err();
    assert_eq!(
        err,
        EchogramError::DuplicateAxisName {
            name: "depth".into()
        }
    );
}

#[test]
fn empty_shape_is_refused() {
    let slice = SliceInput {
        axes: vec!["time".into(), "depth".into()],
        shape: vec![16, 0],
        cells: vec![],
        time_axis: "time".into(),
    };
    let err = draw_echogram(&slice, out_path("battle-empty.ppm")).unwrap_err();
    assert_eq!(
        err,
        EchogramError::EmptyShape {
            axis: "depth".into()
        }
    );
}

#[test]
fn cell_count_mismatch_is_refused() {
    let slice = SliceInput {
        axes: vec!["time".into(), "depth".into()],
        shape: vec![16, 8],
        cells: vec![Cell::Value(1.0); 64],
        time_axis: "time".into(),
    };
    let err = draw_echogram(&slice, out_path("battle-count.ppm")).unwrap_err();
    assert_eq!(
        err,
        EchogramError::CellCountMismatch {
            expected: 128,
            got: 64
        }
    );
}

#[test]
fn time_axis_absent_is_refused() {
    let slice = SliceInput {
        axes: vec!["time".into(), "depth".into()],
        shape: vec![2, 2],
        cells: vec![Cell::Value(1.0); 4],
        time_axis: String::new(),
    };
    let err = draw_echogram(&slice, out_path("battle-no-time.ppm")).unwrap_err();
    assert_eq!(err, EchogramError::MissingTimeAxis);
}

#[test]
fn named_time_axis_absent_from_slice_is_refused() {
    let slice = SliceInput {
        axes: vec!["depth".into(), "range".into()],
        shape: vec![8, 8],
        cells: vec![Cell::Value(1.0); 64],
        time_axis: "time".into(),
    };
    let err = draw_echogram(&slice, out_path("battle-unknown-time.ppm")).unwrap_err();
    assert_eq!(
        err,
        EchogramError::UnknownTimeAxis {
            name: "time".into()
        }
    );
}

#[test]
fn pretty_view_is_not_a_proof() {
    let slice = load_time_depth_fixture().unwrap();
    let path = out_path("battle-proof.ppm");
    let view = draw_echogram(&slice, &path).unwrap();
    assert!(!view.dense_rank100_materialized);
    assert_eq!(certify_view(&view), Err(EchogramError::PrettyViewAsProof));
}

#[test]
fn non_finite_cell_is_refused() {
    let slice = SliceInput {
        axes: vec!["time".into(), "depth".into()],
        shape: vec![1, 1],
        cells: vec![Cell::Value(f64::NAN)],
        time_axis: "time".into(),
    };
    let err = draw_echogram(&slice, out_path("battle-nan.ppm")).unwrap_err();
    assert_eq!(err, EchogramError::NonFiniteCell { index: 0 });
}
