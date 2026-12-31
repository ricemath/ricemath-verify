//! Allocation-free table calls using the scalar f64 functions as their definition.
//!
//! All lengths are checked before writing. Every element is evaluated, even after a
//! failure. Failed elements receive `f64::NAN`; the first failure is returned with its
//! zero-based index. Successful elements have exactly the scalar result bits.

use core::fmt;

use crate::Error;

/// A batch length mismatch or the first failed scalar call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// A slice length differs from the first input length. No output was written.
    Length {
        /// The mismatching argument.
        name: &static
