//! Decoders of fixture fields: numbers in the grammar of `core`, expected-error tokens,
//! separated lists, and the shortest round-trip text of an `f32` or `f64` in the form of Python
//! `repr`.
//!
//! The tests are in `tests/field.rs`, and the specification is in `spec/field.yaml`.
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
//! pub fn write_repr_f32<W: core::fmt::Write>(w: &mut W, x: f32) -> core::fmt::Result
//! pub fn write_repr_f64<W: core::fmt::Write>(w: &mut W, x: f64) -> core::fmt::Result
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/repr_f32.yaml` | `write_repr_f32` | `../data/repr_f32.tsv write_repr_f32` |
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
//! write_repr_f32, write_repr_f64: the text of Python `repr(x)`: the shortest decimal digits that give x
//!   back (core `{:e}` gives them), with the decimal point at position p (x = 0.d1d2... *
//!   10^p): fixed notation when -4 < p <= 16 ("0.0001", "100.0", "1234567890123456.0"),
//!   with ".0" when there are no fraction digits; else scientific "d1.d2...e<sign><two or
//!   more digits>" ("1e-05", "1e+16", "1.5e+300", no ".0"); "-" for a set sign bit (also
//!   "-0.0"); "nan", "inf", "-inf". No allocation: format into a fixed stack buffer.
//! ```

use core::fmt::Write as _;

use crate::error::{Error, invalid};
use crate::float::Float;

/// Parse a number with core's grammar and rounding, including infinities and NaNs.
/// Use it to read one number from text the same way the Rust core does.
///
/// # How it fits
///
/// Feeds the values that [`crate::metric::abs_error`] and [`crate::tolerance::check`] compare; the `f32` twin is [`parse_f32`]. See also [double-precision floating-point format](https://en.wikipedia.org/wiki/Double-precision_floating-point_format).
///
/// # Errors
/// Returns `InvalidInput` (name `text`) when core refuses the text.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_verify::field::parse_f64("1.25"), Ok(1.25));
/// ```
///
/// # References
///
/// - Method: `docs/methods/field.md#parse_f64`.
/// - Source: none; the method section states the definition.
pub fn parse_f64(text: &str) -> Result<f64, Error> {
    text.parse()
        .map_err(|_| invalid("text", "invalid f64 text"))
}

/// Parse a number directly to f32 with core's grammar and rounding.
/// Infinities and NaNs are accepted.
/// Use it when the value is stored as `f32` and must not be rounded twice.
///
/// # How it fits
///
/// The `f64` twin is [`parse_f64`]. See also [single-precision floating-point format](https://en.wikipedia.org/wiki/Single-precision_floating-point_format).
///
/// # Errors
/// Returns `InvalidInput` (name `text`) when core refuses the text.
///
/// # Examples
///
/// ```
/// use ricemath_verify::field::parse_f32;
/// assert_eq!(parse_f32("1.5"), Ok(1.5_f32));
/// assert!(parse_f32("x").is_err());
/// ```
///
/// # References
///
/// - Same as `parse_f64`; see its References.
pub fn parse_f32(text: &str) -> Result<f32, Error> {
    text.parse()
        .map_err(|_| invalid("text", "invalid f32 text"))
}

/// A fixture's expected value or error; names borrow the input text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect<'a> {
    /// An ordinary value (`-`).
    Value,
    /// No finite result (`NoValue`).
    NoValue,
    /// An invalid argument with an ASCII alphanumeric or underscore name.
    InvalidInput(&'a str),
    /// A format error at a positive line number.
    Format(usize),
    /// An input/output error (`Io`).
    Io,
}

/// Decode an exact error token, without whitespace or leading zeros in line numbers.
/// Use it to read the expected-error column of a case.
///
/// # How it fits
///
/// Pairs with [`parse_f64`] for the numbers and [`list`] for several tokens. See also [parsing](https://en.wikipedia.org/wiki/Parsing).
///
/// # Errors
/// Returns `InvalidInput` (name `text`) for unknown or malformed tokens.
///
/// # Examples
///
/// ```
/// use ricemath_verify::field::{Expect, parse_expect};
/// assert_eq!(parse_expect("-"), Ok(Expect::Value));
/// assert_eq!(parse_expect("NoValue"), Ok(Expect::NoValue));
/// ```
///
/// # References
///
/// - Method: `docs/methods/field.md#parse_expect`.
/// - Source: none; the method section states the definition.
pub fn parse_expect(text: &str) -> Result<Expect<'_>, Error> {
    match text {
        "-" => return Ok(Expect::Value),
        "NoValue" => return Ok(Expect::NoValue),
        "Io" => return Ok(Expect::Io),
        _ => {}
    }
    if let Some(name) = text.strip_prefix("InvalidInput:") {
        if !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Ok(Expect::InvalidInput(name));
        }
    }
    if let Some(line) = text.strip_prefix("Format:") {
        if !line.is_empty() && !line.starts_with('0') && line.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(line) = line.parse() {
                return Ok(Expect::Format(line));
            }
        }
    }
    Err(invalid("text", "invalid expectation token"))
}

/// Borrowed nonempty list items; `-` represents an empty list.
#[derive(Clone, Debug)]
pub struct List<'a> {
    items: Option<core::str::Split<'a, char>>,
}

impl<'a> Iterator for List<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.items.as_mut()?.next()
    }
}

/// Split a text at commas or semicolons, preserving each borrowed item verbatim.
/// The exact text `-` is the empty list.
/// Use it to split a field that holds several items.
///
/// # How it fits
///
/// Each item can go on to [`parse_f64`]. See also [comma-separated values](https://en.wikipedia.org/wiki/Comma-separated_values).
///
/// # Errors
/// Returns `InvalidInput` (name `separator`) for any other separator, then
/// `InvalidInput` (name `text`) when any item is empty.
///
/// # Examples
///
/// ```
/// use ricemath_verify::field::list;
/// assert_eq!(list("a,b", ',')?.count(), 2);
/// assert_eq!(list("-", ',')?.count(), 0);
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/field.md#list`.
/// - Source: none; the method section states the definition.
pub fn list(text: &str, separator: char) -> Result<List<'_>, Error> {
    if separator != ',' && separator != ';' {
        return Err(invalid("separator", "must be comma or semicolon"));
    }
    if text == "-" {
        return Ok(List { items: None });
    }
    let items = text.split(separator);
    if items.clone().any(str::is_empty) {
        return Err(invalid("text", "list items must not be empty"));
    }
    Ok(List { items: Some(items) })
}

/// A stack buffer for core's shortest scientific representation (at most 24 bytes).
struct Buffer {
    bytes: [u8; 32],
    len: usize,
}

impl core::fmt::Write for Buffer {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let end = self.len + text.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Write Python repr form, using core's shortest round-trip digits without allocation.
/// Fixed notation is used for decimal point positions `-4 < p <= 16`, with `.0`
/// for integers; scientific exponents have a sign and at least two digits.
/// All inputs are accepted, including signed zero, infinities and NaNs.
/// Use it to print an `f64` so another program reads back the same value.
///
/// # How it fits
///
/// The `f32` twin is [`write_repr_f32`]; the text reads back with [`parse_f64`]. See also [double-precision floating-point format](https://en.wikipedia.org/wiki/Double-precision_floating-point_format).
///
/// # Errors
/// Propagates an error from the output writer.
///
/// # Examples
///
/// ```
/// let mut text = String::new();
/// ricemath_verify::field::write_repr_f64(&mut text, 0.1_f64)?;
/// assert_eq!(text, "0.1");
/// # Ok::<(), core::fmt::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/field.md#write_repr_f64`.
/// - Source: none; the method section states the algorithm.
/// - Gap: no source was read for the shortest-digit rule; the digits come from the Rust standard library.
pub fn write_repr_f64<W: core::fmt::Write>(w: &mut W, x: f64) -> core::fmt::Result {
    write_repr(w, x)
}

/// Write the shortest f32 round-trip digits in Python repr layout, without allocation.
/// Use it to print an `f32` so another program reads back the same value.
///
/// Fixed notation is used for decimal point position `-4 < p <= 16`, adding `.0`
/// for integers; otherwise the exponent has a sign and at least two digits.
/// Signed zeros and infinities retain their sign; every NaN is written as `nan`.
///
/// # How it fits
///
/// The `f64` twin is [`write_repr_f64`]; the text reads back with [`parse_f32`]. See also [single-precision floating-point format](https://en.wikipedia.org/wiki/Single-precision_floating-point_format).
///
/// # Errors
/// Propagates an error from the output writer.
///
/// # Examples
/// ```
/// let mut text = String::new();
/// ricemath_verify::field::write_repr_f32(&mut text, 0.1_f32)?;
/// assert_eq!(text, "0.1");
/// # Ok::<(), core::fmt::Error>(())
/// ```
///
/// # References
///
/// - Same as `write_repr_f64`; see its References.
/// - Gap: same as `write_repr_f64`, which is a gap.
pub fn write_repr_f32<W: core::fmt::Write>(w: &mut W, x: f32) -> core::fmt::Result {
    write_repr(w, x)
}

/// Share the layout while core formats the shortest digits of the original type.
fn write_repr<W: core::fmt::Write, T: Float + core::fmt::LowerExp + core::fmt::Display>(
    w: &mut W,
    x: T,
) -> core::fmt::Result {
    if Float::is_nan(x) {
        return w.write_str("nan");
    }
    if !Float::is_finite(x) {
        return w.write_str(if Float::is_sign_negative(x) {
            "-inf"
        } else {
            "inf"
        });
    }
    let mut buffer = Buffer {
        bytes: [0; 32],
        len: 0,
    };
    write!(buffer, "{x:e}")?;
    let bytes = buffer.bytes.get(..buffer.len).ok_or(core::fmt::Error)?;
    let text = core::str::from_utf8(bytes).map_err(|_| core::fmt::Error)?;
    let (mantissa, exponent) = text.split_once('e').ok_or(core::fmt::Error)?;
    let exponent: i32 = exponent.parse().map_err(|_| core::fmt::Error)?;
    if (-4..16).contains(&exponent) {
        write!(w, "{x}")?;
        let fraction_digits = mantissa.split_once('.').map_or(0, |(_, f)| f.len());
        if usize::try_from(exponent).is_ok_and(|e| e >= fraction_digits) {
            w.write_str(".0")?;
        }
        Ok(())
    } else {
        write!(w, "{mantissa}e{exponent:+03}")
    }
}

#[rustfmt::skip]
#[path = "generated/field.rs"]
mod forms;
pub use forms::*;
