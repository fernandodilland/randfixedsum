use std::fmt;

/// Why there is nothing to choose from.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// There are no parts.
    Empty,
    /// The limits of this part are in the wrong order, or they or the total are not finite.
    Limits(usize),
    /// All the parts at their lowest limit already add up to more than the total, or at their
    /// highest one, to less.
    Impossible {
        /// The lowest total that is possible.
        lowest: f64,
        /// The highest one.
        highest: f64,
    },
    /// It would need more than 256 MB of memory.
    TooLarge,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("there are no parts"),
            Self::Limits(part) => write!(f, "the limits of part {part} or the total are not valid"),
            Self::Impossible { lowest, highest } => {
                write!(
                    f,
                    "with these limits, the total has to be between {lowest} and {highest}"
                )
            }
            Self::TooLarge => f.write_str("the parts and the total are too large"),
        }
    }
}

impl std::error::Error for Error {}

/// The size of a table with these rows and columns, if it is not too large.
pub(crate) fn table(rows: usize, columns: usize) -> Result<usize, Error> {
    const MOST: usize = (256 << 20) / size_of::<f64>();
    rows.checked_mul(columns)
        .filter(|size| *size <= MOST)
        .ok_or(Error::TooLarge)
}
