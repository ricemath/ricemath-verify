//! Allocation-free table calls using scalar f64 functions as their definition.
//!
//! All lengths are checked before writing. Every element is evaluated, even after a
//! failure. Failed elements receive `f64::NAN`; the first failure is returned with its
//! zero-based index. Successful elements have exactly the scalar result bits.

use crate::Error;
use core::fmt;

/// A batch length mismatch or the first failed scalar call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// A slice length differs from the first input length. No output was written.
    Length {
        /// The mismatching argument.
        name: &'static str,
        /// The first input length.
        expected: usize,
        /// The mismatching length.
        found: usize,
    },
    /// The first failed element. All output elements have been written.
    Element {
        /// Zero-based element index.
        index: usize,
        /// The unchanged scalar error.
        error: Error,
    },
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                name,
                expected,
                found,
            } => write!(f, "{name} length {found}; expected {expected}"),
            Self::Element { index, error } => write!(f, "element {index}: {error}"),
        }
    }
}
impl core::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::Length {
            name,
            expected,
            found,
        })
    }
}
fn evaluate(
    values: impl Iterator<Item = Result<f64, Error>>,
    output: &mut [f64],
) -> Result<(), BatchError> {
    let mut first = None;
    for (index, (value, dest)) in values.zip(output).enumerate() {
        *dest = match value {
            Ok(value) => value,
            Err(error) => {
                first.get_or_insert(BatchError::Element { index, error });
                f64::NAN
            }
        };
    }
    first.map_or(Ok(()), Err)
}
fn binary(
    first: &[f64],
    second: &[f64],
    output: &mut [f64],
    second_name: &'static str,
    scalar: fn(f64, f64) -> Result<f64, Error>,
) -> Result<(), BatchError> {
    length(second_name, first.len(), second.len())?;
    length("output", first.len(), output.len())?;
    evaluate(
        first.iter().zip(second).map(|(&a, &b)| scalar(a, b)),
        output,
    )
}
/// Computes [`crate::abs_error`] for each pair of table entries.
///
/// # Errors
/// Returns [`BatchError::Length`] before writing, or the first [`BatchError::Element`]
/// after writing every result. See the module documentation for failure outputs.
///
/// # References
///
/// - Method: `docs/methods/batch.md#abs_error_batch`.
/// - Source: none; the method section states the definition.
pub fn abs_error_batch(
    expected: &[f64],
    got: &[f64],
    output: &mut [f64],
) -> Result<(), BatchError> {
    binary(expected, got, output, "got", crate::abs_error)
}
/// Computes [`crate::rel_error`] for each pair of table entries.
///
/// # Errors
/// As [`abs_error_batch`]; zero expected values retain the scalar domain error.
///
/// # References
///
/// - Method: `docs/methods/batch.md#rel_error_batch`.
/// - Source: none; the method section states the definition.
pub fn rel_error_batch(
    expected: &[f64],
    got: &[f64],
    output: &mut [f64],
) -> Result<(), BatchError> {
    binary(expected, got, output, "got", crate::rel_error)
}
/// Computes [`crate::ulp_size`] for each table entry.
///
/// # Errors
/// As [`abs_error_batch`]; NaN and infinity retain the scalar input error.
///
/// # References
///
/// - Method: `docs/methods/batch.md#ulp_size_batch`.
/// - Source: none; the method section states the definition.
pub fn ulp_size_batch(x: &[f64], output: &mut [f64]) -> Result<(), BatchError> {
    length("output", x.len(), output.len())?;
    evaluate(x.iter().map(|&value| crate::ulp_size(value)), output)
}
/// Computes [`crate::fractional::ulp_error`] for each pair of table entries.
///
/// # Errors
/// As [`abs_error_batch`], preserving the scalar oracle and got argument errors.
///
/// # References
///
/// - Method: `docs/methods/batch.md#ulp_error_batch`.
/// - Source: none; the method section states the definition.
pub fn ulp_error_batch(oracle: &[f64], got: &[f64], output: &mut [f64]) -> Result<(), BatchError> {
    binary(oracle, got, output, "got", crate::fractional::ulp_error)
}
/// Computes [`crate::fractional::signed_ulp_error`] for each pair of table entries.
///
/// # Errors
/// As [`ulp_error_batch`].
///
/// # References
///
/// - Method: `docs/methods/batch.md#signed_ulp_error_batch`.
/// - Source: none; the method section states the definition.
pub fn signed_ulp_error_batch(
    oracle: &[f64],
    got: &[f64],
    output: &mut [f64],
) -> Result<(), BatchError> {
    binary(
        oracle,
        got,
        output,
        "got",
        crate::fractional::signed_ulp_error,
    )
}
