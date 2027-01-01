use std::fmt;

/// Named refusal. A refused call returns one reason and no view record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EchogramError {
    /// Shape rank is not 2, or axis count is not 2.
    WrongRank { rank: usize },
    /// The two axis names are the same.
    DuplicateAxisName { name: String },
    /// An axis name is empty.
    EmptyAxisName { index: usize },
    /// An axis extent is 0.
    EmptyShape { axis: String },
    /// Cell count does not equal the product of the two extents.
    CellCountMismatch { expected: usize, got: usize },
    /// The caller did not name a time axis.
    MissingTimeAxis,
    /// The named time axis is not one of the two slice axes.
    UnknownTimeAxis { name: String },
    /// A present cell is NaN or infinite.
    NonFiniteCell { index: usize },
    /// Every cell is missing, so vmin and vmax are undefined.
    NoFiniteCells,
    /// The shape product overflows `usize`.
    ShapeOverflow,
    /// `cell_px` is 0, or the image product overflows.
    ImageTooLarge,
    /// The PPM file could not be written.
    Io { message: String },
    /// The caller asked the crate to certify the tensor from a picture.
    PrettyViewAsProof,
}

impl fmt::Display for EchogramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongRank { rank } => {
                write!(f, "rank {rank} is not 2")
            }
            Self::DuplicateAxisName { name } => {
                write!(f, "duplicate axis name: {name}")
            }
            Self::EmptyAxisName { index } => {
                write!(f, "axis {index} has an empty name")
            }
            Self::EmptyShape { axis } => {
                write!(f, "axis {axis} has empty extent 0")
            }
            Self::CellCountMismatch { expected, got } => {
                write!(
                    f,
                    "cell count {got} does not match shape product {expected}"
                )
            }
            Self::MissingTimeAxis => {
                write!(f, "time axis is required and was absent")
            }
            Self::UnknownTimeAxis { name } => {
                write!(f, "time axis {name} is not one of the slice axes")
            }
            Self::NonFiniteCell { index } => {
                write!(f, "cell {index} is not a finite f64")
            }
            Self::NoFiniteCells => {
                write!(f, "no finite cell is present; vmin and vmax are undefined")
            }
            Self::ShapeOverflow => {
                write!(f, "shape product overflows")
            }
            Self::ImageTooLarge => {
                write!(f, "image size is zero or overflows")
            }
            Self::Io { message } => {
                write!(f, "write failed: {message}")
            }
            Self::PrettyViewAsProof => {
                write!(f, "an echogram is not a proof of the tensor")
            }
        }
    }
}

impl std::error::Error for EchogramError {}
