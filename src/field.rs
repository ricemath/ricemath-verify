//! Decoders of fixture fields: numbers in the grammar of `core`, expected-error tokens,
//! separated lists, and the shortest round-trip text of an `f64` in the form of Python
//! `repr`.
//!
//! Status: planned. Row `FIELD-DECODERS` writes this module and its test file
//! `tests/field.rs`, and sets `status: implemented` in `spec/field.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep the signatures exactly; design point G11 of `PLAN.md`):
//!
//! ```text
//! pub fn parse_f64(text: &str) -> Result<f64, Error>
//! pub fn parse_f32(text: &str) -> Result<f32, Error>
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub enum Expect<'a> { Value, NoValue, InvalidInput(&'a str), Format(usize), Io }
//! pub fn parse_expect(text: &str) -> Result<Expect<'_>, Error>
//! #[derive(Clone, Debug)]
//! pub struct List<'a> { /* private */ }        // impl Iterator<Item = &'a str>
//! pub fn list(text: &str, separator: char) -> Result<List<'_>, Error>
//! pub fn write_repr_f64<W: core::fmt::Write>(w: &mut W, x: f64) -> core::fmt::Result
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/field.yaml` | `parse_f64`, `parse_f32`, `parse_expect`, `list`, `write_repr_f64` | `exact.tsv parse_f64` and the rows of each other function |
//!
//! Rules:
//!
//! ```text
//! parse_f64, parse_f32: the grammar and the rounding of core `str::parse` (correct
//!   rounding of the decimal to the type, ties to even; `inf`, `infinity`, `nan` in any
//!   case with an optional sign; a decimal above the range gives an infinity, as core does).
//!   A text that core refuses: InvalidInput { name: "text" }. The fixture value is the bit
//!   pattern, or `nan` for a NaN (the sign and payload of a NaN are not compared).
//! parse_expect: "-" -> Value; "NoValue"; "Io"; "InvalidInput:<name>" with a name of 1 or
//!   more ASCII letters, digits or '_'; "Format:<line>" with a decimal line number without
//!   a leading 0 that fits in usize. Any other text: InvalidInput { name: "text" }. The
//!   fixture value is the token itself (`value` for "-").
//! list: separator ',' or ';' (else InvalidInput { name: "separator" }). The text "-" is the
//!   empty list. Else the items are the text split at the separator; an empty item (also an
//!   empty text) is InvalidInput { name: "text" }. The fixture value is
//!   `<count>:<item>|<item>|...` (`0:` for the empty list). The argument text of a row is
//!   `<separator>|<text>`.
//! write_repr_f64: the text of Python `repr(x)`: the shortest decimal digits that give x
//!   back (core `{:e}` gives them), with the decimal point at position p (x = 0.d1d2... *
//!   10^p): fixed notation when -4 < p <= 16 ("0.0001", "100.0", "1234567890123456.0"),
//!   with ".0" when there are no fraction digits; else scientific "d1.d2...e<sign><two or
//!   more digits>" ("1e-05", "1e+16", "1.5e+300", no ".0"); "-" for a set sign bit (also
//!   "-0.0"); "nan", "inf", "-inf". No allocation: format into a fixed stack buffer.
//! ```
