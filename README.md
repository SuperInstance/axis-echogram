# axis-echogram

`axis-echogram` draws a 1-axis-over-time echogram from an already materialized 2-axis slice. Time is the horizontal axis. The value axis is the vertical axis. Cell value is intensity. The crate writes a PPM `P6` image to a caller path and returns a view record.

This crate does not pick axes. It does not materialize a rank-100 tensor. It does not prove the tensor. `axis-slice` materializes slices. This crate consumes a small input record it owns: axis names, shape `[time_extent, value_extent]` or `[value_extent, time_extent]`, and row-major cells.

Library name: `axis_echogram`. This crate has no dependencies.

## How

Pass a `SliceInput` and a path. On success the crate writes the PPM and returns axes, shape, `vmin`, `vmax`, and `dense_rank100_materialized: false`.

```rust
use axis_echogram::{draw_echogram, load_time_depth_fixture};

let slice = load_time_depth_fixture().unwrap();
assert_eq!(slice.shape, vec![16, 8]);
let view = draw_echogram(&slice, "depth-over-time.ppm").unwrap();
assert_eq!(view.time_axis, "time");
assert_eq!(view.value_axis, "depth");
assert!(!view.dense_rank100_materialized);
```

The bundled fixture matches the local hyperdim experiment: `time` × `depth`, shape `[16, 8]`, 128 cells. Unused axes in that experiment stayed at 0. This crate never sees those unused axes. It draws the slice it was given.

Missing cells stay distinct from `0.0`. A missing cell is painted magenta. A stored `0.0` is painted on the intensity ramp between `vmin` and `vmax`.

## Why

A rank-100 tensor cannot be shown all at once. After a caller materializes one value axis plus time, the remaining job is a picture of that slice: time across, the value axis down, intensity from the cells. Keeping drawing in its own crate leaves axis pick and unused-axis fixing in `axis-slice`.

A readable echogram is still one slice. It is not a proof of the tensor.

## What to do

1. Materialize a 2-axis slice elsewhere. Name the time axis.
2. Fill `SliceInput` with the two axis names, the two extents, and row-major cells. The last axis varies fastest.
3. Call `draw_echogram` or `draw_echogram_with`.
4. Read the PPM. Read `vmin` and `vmax` from the view record. Treat magenta as missing.
5. Treat the picture as one slice. Ask for another slice by changing the pick or a fixed unused index in the slice crate.

Refuse and stop when the call returns an error. Do not repair a missing time axis, a duplicate name, or a cell-count mismatch.

## Level 1 — copy-paste the `[16, 8]` fixture

```sh
cargo test --offline
```

`load_time_depth_fixture()` returns axes `time`, `depth` and shape `[16, 8]`. Default `cell_px` is 8, so the image is 128×64.

## Level 2 — either axis order, missing cells

Shape `[16, 8]` with axes `time`, `depth` means time is first. Shape `[8, 16]` with axes `depth`, `time` means the value axis is first. Both draw time on the horizontal axis.

`Cell::Missing` is not `Cell::Value(0.0)`. `SliceInput::from_f64` marks every cell present.

## Level 3 — call signature

```rust
pub fn draw_echogram(
    slice: &SliceInput,
    path: impl AsRef<Path>,
) -> Result<EchogramView, EchogramError>

pub fn draw_echogram_with(
    slice: &SliceInput,
    path: impl AsRef<Path>,
    options: &DrawOptions,
) -> Result<EchogramView, EchogramError>
```

`SliceInput` holds `axes`, `shape`, `cells`, and `time_axis`. `DrawOptions.cell_px` is the pixel block for one cell.

## Level 4 — what an echogram does not prove

A successful view record shows that those cells were painted for the named time axis and value axis. It does not show that the source tensor is complete, that a missing cell is zero, that unused axes were held at the scientifically right index, or that the color ramp is a calibrated physical unit. `certify_view` always returns `PrettyViewAsProof`.

Read [docs/guide.md](docs/guide.md) for the rules and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
