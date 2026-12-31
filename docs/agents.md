# axis-echogram agent contract

## Call

```rust
draw_echogram(slice, path) -> Result<EchogramView, EchogramError>
draw_echogram_with(slice, path, options) -> Result<EchogramView, EchogramError>
load_time_depth_fixture() -> Result<SliceInput, EchogramError>
certify_view(view) -> Result<(), EchogramError>
```

`SliceInput` fields:

- `axes`: two names, same order as `shape`
- `shape`: `[time_extent, value_extent]` or `[value_extent, time_extent]`
- `cells`: row-major `Cell::Value(f64)` or `Cell::Missing`. Last axis varies fastest. Length must equal the shape product.
- `time_axis`: required name of the time axis. Empty is `MissingTimeAxis`.

`path` is the caller PPM path. `DrawOptions.cell_px` defaults to 8.

Do not ask this crate to pick axes. Do not ask it to materialize a rank-100 tensor. Materialize the slice first. This crate draws that slice.

The bundled fixture is `time` × `depth`, shape `[16, 8]`, 128 present cells.

## Success

`EchogramView` names:

- `time_axis`, `value_axis`
- `axes`, `shape` as given
- `time_extent`, `value_extent`
- `vmin`, `vmax` from present finite cells
- `missing_count`
- `width` = `time_extent * cell_px`, `height` = `value_extent * cell_px`
- `path` of the written PPM `P6`
- `encoding`: `intensity`
- `missing_mark`: `magenta`
- `dense_rank100_materialized`: `false`

Time is horizontal. Value index 0 is at the top. Missing cells are magenta. A stored `0.0` is on the intensity ramp.

## Failure

A refused call returns one `EchogramError` and no view record.

| Reason | When |
|---|---|
| `WrongRank` | Axis count or shape rank is not 2. |
| `DuplicateAxisName` | The two axis names are the same. |
| `EmptyAxisName` | An axis name is empty. |
| `EmptyShape` | An extent is 0. |
| `CellCountMismatch` | Cell count does not match the shape product. |
| `MissingTimeAxis` | Time axis is absent. |
| `UnknownTimeAxis` | Named time axis is not on the slice. |
| `NonFiniteCell` | A present cell is NaN or infinite. |
| `NoFiniteCells` | Every cell is missing. |
| `ShapeOverflow` | Shape product overflows. |
| `ImageTooLarge` | `cell_px` is 0 or the image overflows. |
| `Io` | PPM write failed. |
| `PrettyViewAsProof` | `certify_view` was asked to treat the picture as a proof. |

No silent repair. Do not invent a time axis. Do not treat missing as zero. Do not treat a rank-1 trace as an echogram.

## Invariants

- Rank of a successful input is 2.
- Axis names are unique and non-empty.
- Time is horizontal. The other axis is vertical.
- Cell count equals the product of the two extents.
- `Cell::Missing` stays distinct from `Cell::Value(0.0)`.
- `dense_rank100_materialized` is `false` on every success path.
- The crate does not allocate a dense rank-100 tensor.
- A view record is not a proof of the tensor.

## Out of scope

Axis pick, unused-axis fixing, slice materialization, spreadsheet drawing, spatial drawing, animation, matplotlib, GPU, PNG, HTML, network, and proof. Those jobs belong to `axis-slice`, later view crates, or the caller.

## does-not-prove

A successful echogram does not prove:

- that the source tensor is complete, dense, or correctly loaded
- that a missing cell is zero, or that a zero cell is missing
- that unused axes were held at the scientifically right index
- that another slice, with different fixed indices, agrees with this slice
- that the intensity ramp is calibrated to a physical unit
- that interpolation or smoothing is present in the source data
- that two views with different axis picks describe the same structure
- that time-axis order is physical time
- that a pretty, banded, or complete-looking picture is evidence the tensor is correct
- that `structured-v1` is a measured sensor cube
- that a later PNG conversion is a measurement certificate

`certify_view` always returns `PrettyViewAsProof`.
`dense_rank100_materialized: false` does not prove the tensor. It records that this crate did not materialize rank 100.
