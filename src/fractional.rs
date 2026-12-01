//! The error of a computed value in fractions of an ULP of its type, against a high-precision
//! oracle given as `f64`.
//!
//! Status: planned. Row `FRACTIONAL-ULP-ERROR` writes this module and its test file
//! `tests/fractional.rs`, and sets `status: implemented` in `spec/fractional.yaml`. Nothing
//! else is in this file yet.
//!
//! Function to write (keep the signature exactly; design point G13 of `PLAN.md`):
//!
//! ```text
//! pub fn ulp_error<T: Float>(oracle: f64, got: T) -> Result<f64, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/fractional.yaml` | `ulp_error` | `values.tsv ulp_error` |
//!
//! Input rules, in this order: `oracle` finite and `|oracle| <= T::MAX` (name `oracle`);
//! `got` finite (name `got`).
//!
//! Method:
//!
//! ```text
//! u = the ULP of T at |oracle|: 2^(max(e, emin) - p + 1) for 2^e <= |oracle| < 2^(e+1),
//!     p = T::MANTISSA_DIGITS, emin = -1022 (f64) or -126 (f32); the smallest positive
//!     subnormal value of T for oracle = 0. u is a power of two, exact in f64 (use
//!     Float::frexp and Float::ldexp on f64, not a logarithm).
//! result = |got.to_f64() - oracle| / u, in f64: one rounding (the subtraction); the
//!     division by a power of two is exact. Not finite: Error::NoValue.
//! ```
//!
//! For `T = f32` the subtraction is exact (an f32 value minus an f64 value near it), so the
//! result is the exact error in f32 ULP.
