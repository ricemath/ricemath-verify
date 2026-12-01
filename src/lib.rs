//! The scoring core of accuracy reports for numerical code: how far a computed value is from
//! the expected one, and how many cases of a test set pass each tolerance.
//!
//! Release 0.1 holds the error metrics of one case (absolute and relative error, the ULP
//! distance of two `f32` or `f64` values from their bit patterns, the class match of signed
//! zeros, NaN and infinities), a tolerance model (`abs + rel * |expected|`, or a bound in ULP)
//! with ordered tiers, a streaming score with a fixed error-versus-input histogram, norm errors
//! of vectors, the error of a result in fractions of an ULP of a high-precision oracle, a
//! reader for the tab-separated fixture files of the ricemath crates, and a markdown report
//! writer. Every float function is generic over the sealed trait [`Float`] and returns a value
//! or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`ulp`] and [`metric`] are written. Each other module holds the
//! description of the items that a row writes; functions are called by their module path, for
//! example `ricemath_verify::ulp::ulp_distance`.
//!
//! The crate is `no_std` without the default feature `std` (the feature adds only the file
//! reader of the module `table`). It allocates nothing. All float math that is not plain IEEE
//! arithmetic goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_verify::metric::{class_match, rel_error};
//! use ricemath_verify::ulp::ulp_distance;
//! // Test numbers: a computed value two steps above the expected value 0.1.
//! let expected = 0.1_f64;
//! let got = f64::from_bits(expected.to_bits() + 2);
//! assert_eq!(ulp_distance(expected, got), Some(2));
//! assert!(rel_error(expected, got).unwrap() < 4.0 * f64::EPSILON);
//! assert!(!class_match(0.0_f64, -0.0)); // the sign of an expected zero counts
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;

pub mod metric;
pub mod ulp;

pub mod field;
pub mod fractional;
pub mod histogram;
pub mod report;
pub mod score;
pub mod table;
pub mod tolerance;
pub mod vector;

pub use error::Error;
pub use float::Float;
pub use metric::Class;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use metric::{abs_error, class, class_match, rel_error};
pub use ulp::{ulp_distance, ulp_size};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
