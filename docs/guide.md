# axis-echogram guide

## Why an echogram crate exists

`axis-slice` materializes one slice of a rank-N tensor. An echogram is the next job: one value axis over time. Time is horizontal. The value axis is vertical. Cell value is intensity.

This crate starts from an already materialized slice. It does not pick axes, does not fill unused-axis indices, and does not allocate a dense rank-100 tensor.

## Input record

`SliceInput` is owned by this crate.

| Field | Rule |
|---|---|
| `axes` | Exactly two non-empty names. Duplicate names are a refusal. |
| `shape` | Exactly two extents, matching `axes` order. Each extent `>= 1`. |
| `cells` | Row-major. Length equals `shape[0] * shape[1]`. Last axis varies fastest. |
| `time_axis` | Required. Must equal one of the two axis names. |

Legal shapes:

- `[time_extent, value_extent]` when `axes[0]` is the time axis
- `[value_extent, time_extent]` when `axes[1]` is the time axis

The local hyperdim experiment exported `time` × `depth` with shape `[16, 8]`. That fixture is bundled as `fixtures/time_depth_16x8.json`.

## Cells

`Cell::Value(f64)` is a present finite value. `Cell::Missing` is missing. Missing is distinct from `0.0`.

A NaN or infinite present cell is `NonFiniteCell`. If every cell is missing, `vmin` and `vmax` are undefined and the call returns `NoFiniteCells`.

`SliceInput::from_f64` builds a slice of present values.

## Drawing

`draw_echogram` writes PPM `P6` to the caller path.

- Image width is `time_extent * cell_px`.
- Image height is `value_extent * cell_px`.
- Value index 0 is at the top.
- Default `cell_px` is 8.
- Present cells use a dark-to-yellow intensity ramp from `vmin` to `vmax`.
- Missing cells use the named mark magenta, RGB `(255, 0, 255)`.

`vmin` and `vmax` come from present finite cells only.

The view record names `time_axis`, `value_axis`, `axes`, `shape`, `vmin`, `vmax`, and `dense_rank100_materialized: false`.

## Refusals

| Reason | When |
|---|---|
| `WrongRank` | Axis count or shape rank is not 2. |
| `DuplicateAxisName` | The two axis names are the same. |
| `EmptyAxisName` | An axis name is empty. |
| `EmptyShape` | An extent is 0. |
| `CellCountMismatch` | Cell count does not match the shape product. |
| `MissingTimeAxis` | `time_axis` is empty. |
| `UnknownTimeAxis` | The named time axis is not one of the two slice axes. |
| `NonFiniteCell` | A present cell is NaN or infinite. |
| `NoFiniteCells` | Every cell is missing. |
| `ShapeOverflow` | The shape product overflows. |
| `ImageTooLarge` | `cell_px` is 0, or the image product overflows. |
| `Io` | The PPM path could not be written. |
| `PrettyViewAsProof` | The caller asked the crate to certify the tensor from the picture. |

A refused call returns one reason and no view record. The crate does not write a repaired image.

## What this crate does not do

Axis pick, unused-axis fixing, rank-100 materialization, spreadsheet drawing, spatial drawing, animation, matplotlib, GPU, PNG, HTML, network, and proof. A picture of a slice is not a proof of the tensor.
