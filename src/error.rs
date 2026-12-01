//! The error type of every function, and the shared input checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN or infinite where a finite value is necessary, outside
    /// the domain of the function, a slice of the wrong length, or a text that does not follow
    /// the grammar. `name` is the argument as in the signature (`"expected"`, `"got"`,
    /// `"text"`).
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the result is not a finite value of the float type (an
    /// overflow).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// A fixture text does not follow the table format of `PLAN.md` (design point G7).
    Format {
        /// The number of the line (the first line is 1).
        line: usize,
        /// What is wrong.
        reason: &'static str,
    },
    /// A file could not be read (feature `std` only).
    Io {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::Format { line, reason } => write!(f, "format error on line {line}: {reason}"),
            Self::Io { reason } => write!(f, "input or output error: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) const fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Returns `v` when it is finite, else [`Error::InvalidInput`] with `name`.
pub(crate) fn finite_input<T: Float>(name: &'static str, v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn finite_value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, finite_input, finite_value, invalid};

    #[test]
    fn checks() {
        assert_eq!(finite_input("x", 2.5_f64), Ok(2.5));
        assert!(matches!(
            finite_input("x", f64::NAN),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(finite_input("x", f32::NEG_INFINITY).is_err());
        assert_eq!(finite_value(-0.5_f32), Ok(-0.5));
        assert!(matches!(
            finite_value(f64::INFINITY),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::Format {
                line: 2,
                reason: "r"
            }
            .to_string(),
            "format error on line 2: r"
        );
        assert_eq!(
            Error::Io { reason: "r" }.to_string(),
            "input or output error: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
