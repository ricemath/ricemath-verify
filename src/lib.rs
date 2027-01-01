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
//! `PLAN.md` in the repository lists the rows that built it. Every public item of the modules
//! is re-exported at the crate root, so `ricemath_verify::ulp_distance` and
//! `ricemath_verify::ulp::ulp_distance` are the same function.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std` (the feature adds only the file
//! reader of the module `table`). It allocates nothing. All float math that is not plain IEEE
//! arithmetic goes through `libm`, so numbers, zeros and infinities have the same bits on every
//! platform, and whether a result is NaN is the same. The sign and payload bits of a NaN can
//! differ between platforms; they are not part of that claim.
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
//!
//! The items are also at the root:
//!
//! ```
//! use ricemath_verify::{
//!     Axis, Expect, Histogram, Score, Table, Tolerance, XBin, abs_error, check, class,
//!     class_match, error_bin, first_passing, l2_norm, list, max_abs_error, parse_expect,
//!     parse_f32, parse_f64, parse_table, rel_error, rel_l2_error, rel_max_error,
//!     ulp_distance, ulp_error, ulp_size, write_markdown, write_repr_f64, write_summary, x_bin,
//! };
//! // `read_file` exists with the feature `std` only.
//! #[cfg(feature = "std")]
//! use ricemath_verify::read_file;
//! assert_eq!(ulp_distance(1.0_f64, 1.0), Some(0));
//! assert_eq!(parse_f64("1.5"), Ok(1.5));
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;

pub mod batch;
pub mod metric;
pub mod ulp;

pub mod field;
pub mod fractional;
pub mod histogram;
pub mod report;
pub mod score;
pub mod solar;
pub mod steam;
pub mod table;
pub mod tolerance;
pub mod vector;

pub use error::Error;
pub use float::Float;
pub use metric::Class;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the public items of the modules.
pub use field::{Expect, List, list, parse_expect, parse_f32, parse_f64, write_repr_f64};
pub use fractional::ulp_error;
pub use histogram::{Axis, Histogram, XBin, error_bin, x_bin};
pub use metric::{abs_error, class, class_match, rel_error};
pub use report::write_markdown;
pub use score::{Score, write_summary};
#[cfg(feature = "std")]
pub use table::read_file;
pub use table::{Record, Records, Table, parse_table};
pub use tolerance::{Tolerance, check, first_passing};
pub use ulp::{ulp_distance, ulp_size};
pub use vector::{l2_norm, max_abs_error, rel_l2_error, rel_max_error};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
