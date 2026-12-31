use crate::error::EchogramError;

/// One cell. `Missing` stays distinct from a stored `0.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Value(f64),
    Missing,
}

impl Cell {
    pub fn value(self) -> Option<f64> {
        match self {
            Self::Value(v) => Some(v),
            Self::Missing => None,
        }
    }
}

/// Already-materialized 2-axis slice. This crate does not pick axes and
/// does not materialize a rank-100 tensor.
#[derive(Clone, Debug, PartialEq)]
pub struct SliceInput {
    /// Two axis names, in the same order as `shape`.
    pub axes: Vec<String>,
    /// `[time_extent, value_extent]` or `[value_extent, time_extent]`.
    pub shape: Vec<usize>,
    /// Row-major cells. The last axis varies fastest.
    pub cells: Vec<Cell>,
    /// Named time axis. Empty or absent is a refusal.
    pub time_axis: String,
}

impl SliceInput {
    /// Build a slice whose cells are all present `f64` values.
    pub fn from_f64(
        axes: Vec<String>,
        shape: Vec<usize>,
        values: Vec<f64>,
        time_axis: impl Into<String>,
    ) -> Self {
        Self {
            axes,
            shape,
            cells: values.into_iter().map(Cell::Value).collect(),
            time_axis: time_axis.into(),
        }
    }
}

/// Validated layout after refusals have been checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub time_axis: String,
    pub value_axis: String,
    pub time_extent: usize,
    pub value_extent: usize,
    pub time_is_first: bool,
}

pub fn validate(slice: &SliceInput) -> Result<Layout, EchogramError> {
    if slice.axes.len() != 2 {
        return Err(EchogramError::WrongRank {
            rank: slice.axes.len(),
        });
    }
    if slice.shape.len() != 2 {
        return Err(EchogramError::WrongRank {
            rank: slice.shape.len(),
        });
    }
    for (index, name) in slice.axes.iter().enumerate() {
        if name.is_empty() {
            return Err(EchogramError::EmptyAxisName { index });
        }
    }
    if slice.axes[0] == slice.axes[1] {
        return Err(EchogramError::DuplicateAxisName {
            name: slice.axes[0].clone(),
        });
    }
    if slice.shape[0] == 0 {
        return Err(EchogramError::EmptyShape {
            axis: slice.axes[0].clone(),
        });
    }
    if slice.shape[1] == 0 {
        return Err(EchogramError::EmptyShape {
            axis: slice.axes[1].clone(),
        });
    }
    let expected = slice.shape[0]
        .checked_mul(slice.shape[1])
        .ok_or(EchogramError::ShapeOverflow)?;
    if slice.cells.len() != expected {
        return Err(EchogramError::CellCountMismatch {
            expected,
            got: slice.cells.len(),
        });
    }
    if slice.time_axis.is_empty() {
        return Err(EchogramError::MissingTimeAxis);
    }
    let time_is_first = if slice.axes[0] == slice.time_axis {
        true
    } else if slice.axes[1] == slice.time_axis {
        false
    } else {
        return Err(EchogramError::UnknownTimeAxis {
            name: slice.time_axis.clone(),
        });
    };
    for (index, cell) in slice.cells.iter().enumerate() {
        if let Cell::Value(v) = cell {
            if !v.is_finite() {
                return Err(EchogramError::NonFiniteCell { index });
            }
        }
    }
    let (time_extent, value_extent, value_axis) = if time_is_first {
        (slice.shape[0], slice.shape[1], slice.axes[1].clone())
    } else {
        (slice.shape[1], slice.shape[0], slice.axes[0].clone())
    };
    Ok(Layout {
        time_axis: slice.time_axis.clone(),
        value_axis,
        time_extent,
        value_extent,
        time_is_first,
    })
}

/// Cell at `(time_index, value_index)` after layout is known.
pub fn cell_at(slice: &SliceInput, layout: &Layout, time: usize, value: usize) -> Cell {
    let offset = if layout.time_is_first {
        time * layout.value_extent + value
    } else {
        value * layout.time_extent + time
    };
    slice.cells[offset]
}
