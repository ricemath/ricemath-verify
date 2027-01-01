//! Stateless C boundary for the accuracy scoring core.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_verify::{Error, metric::Class};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// The operation succeeded.
pub const RM_VERIFY_OK: i32 = 0;
/// A core argument is invalid (`Error::InvalidInput`).
pub const RM_VERIFY_INVALID_INPUT: i32 = 1;
/// The core has no finite result (`Error::NoValue`).
pub const RM_VERIFY_NO_VALUE: i32 = 2;
/// The core found malformed text (`Error::Format`).
pub const RM_VERIFY_FORMAT: i32 = 3;
/// A core input or output operation failed (`Error::Io`).
pub const RM_VERIFY_IO: i32 = 4;
/// A required pointer is null.
pub const RM_VERIFY_NULL_POINTER: i32 = 5;
/// The library caught an internal panic.
pub const RM_VERIFY_PANIC: i32 = 6;
/// A core error kind is not recognized.
pub const RM_VERIFY_UNKNOWN_ERROR: i32 = 7;
/// The expected count is present.
pub const RM_VERIFY_DETAIL_EXPECTED: u32 = 1;
/// The found count is present.
pub const RM_VERIFY_DETAIL_FOUND: u32 = 2;
/// The index is present (the line number for format errors).
pub const RM_VERIFY_DETAIL_INDEX: u32 = 4;
/// The expected value is present.
pub const RM_VERIFY_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found value is present.
pub const RM_VERIFY_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned failure information; unset fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmVerifyErrorDetail {
    /// Full return code.
    pub code: i32,
    /// Presence bits for numeric fields.
    pub set: u32,
    /// Expected count.
    pub expected: u64,
    /// Actual count.
    pub found: u64,
    /// Error index or line number.
    pub index: u64,
    /// Expected numeric value.
    pub expected_value: f64,
    /// Actual numeric value.
    pub found_value: f64,
    /// Terminated UTF-8 argument name.
    pub field: [c_char; 32],
    /// Terminated UTF-8 explanation.
    pub reason: [c_char; 128],
}
impl Default for RmVerifyErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}
/// A stateless failure, converted to caller-owned details by `finish`.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: (&'static str, Option<usize>),
}
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Maps a core error to its kind and first matching C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Preserves a core error's field, reason and numeric information.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (kind, field, reason, index) = match e {
        Error::InvalidInput { name, reason } => (1, *name, *reason, None),
        Error::NoValue { reason } => (2, "", *reason, None),
        Error::Format { line, reason } => (3, "", *reason, Some(*line)),
        Error::Io { reason } => (4, "", *reason, None),
        _ => (7, "", "unknown error", None),
    };
    let position = matches!(e, Error::InvalidInput { .. })
        .then(|| params.iter().position(|aliases| aliases.contains(&field)))
        .flatten();
    Fault {
        code: positioned(kind, position),
        field,
        reason: (reason, index),
    }
}
fn copy_text<const N: usize>(text: &str) -> [c_char; N] {
    let mut bytes = [0; N];
    let mut len = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (dest, byte) in bytes.iter_mut().zip(text.bytes().take(len)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
    bytes
}
impl Fault {
    /// Builds zero-filled details, preserving only the fields present in the error.
    #[must_use]
    pub fn detail(&self) -> RmVerifyErrorDetail {
        let mut d = RmVerifyErrorDetail {
            code: self.code,
            field: copy_text(self.field),
            ..RmVerifyErrorDetail::default()
        };
        if let Some(index) = self.reason.1 {
            d.index = u64::try_from(index).unwrap_or(u64::MAX);
            d.set = RM_VERIFY_DETAIL_INDEX;
        }
        d.reason = copy_text(self.reason.0);
        d
    }
}
fn run(
    nulls: &[(bool, &'static str)],
    params: &[&[&str]],
    call: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Fault> {
    if let Some((position, (_, name))) = nulls.iter().enumerate().find(|(_, (null, _))| *null) {
        return Err(Fault {
            code: positioned(RM_VERIFY_NULL_POINTER, Some(position)),
            field: name,
            reason: ("the pointer is null", None),
        });
    }
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_VERIFY_PANIC,
            field: "",
            reason: ("the library had an internal error", None),
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, params))
}
// Called only after run has checked the output and the core has succeeded.
fn put<T>(out: *mut T, value: Result<T, Error>) -> Result<(), Error> {
    let value = value?;
    // SAFETY: the export contract requires a valid, aligned, writable output.
    unsafe {
        out.write(value);
    }
    Ok(())
}
// The export contract requires detail to be null or valid and disjoint from outputs.
fn finish(result: Result<(), Fault>, detail: *mut RmVerifyErrorDetail) -> i32 {
    let d = result.map_or_else(|f| f.detail(), |()| RmVerifyErrorDetail::default());
    if !detail.is_null() {
        // SAFETY: the caller supplies a valid detail object, checked for null here.
        unsafe {
            detail.write(d);
        }
    }
    d.code
}
/// C argument mapping: f64 is double, generic T has double and float exports.
/// Integers retain width: `u64/uint64_t`, `i64/int64_t`, `usize/size_t`, `u32/uint32_t`.
/// Booleans and enums without data are `int32_t` codes (booleans are 0 or 1).
/// Slices are non-null pointers plus `size_t` lengths, including empty slices.
/// Results use repr(C) mirrors with From; Option uses a value and `int32_t` flag.
/// Vec results use caller buffers, capacities and written counts; callbacks use
/// C function pointers plus void *ctx. Outputs precede the optional detail pointer.
#[rustfmt::skip]
macro_rules! abi {
    (axis, $float:ty) => { *const RmVerifyAxis };
    (out_xbin, $float:ty) => { *mut RmVerifyXBin };
    (out_expect, $float:ty) => { *mut RmVerifyExpect };
    (texts, $float:ty) => { *mut RmVerifyText };
    (integer, $float:ty) => { i32 };
    (unsigned, $float:ty) => { u64 };
    (character, $float:ty) => { u32 };
    (tier, $float:ty) => { *const RmVerifyTolerance<$float> };
    (score, $float:ty) => { *const RmVerifyScore<$float> };
    (writer, $float:ty) => { Option<Writer> };
    (context, $float:ty) => { *mut core::ffi::c_void };
    (buffer, $float:ty) => { *mut u8 };
    (out_length, $float:ty) => { *mut usize };
    (out_table, $float:ty) => { *mut RmVerifyTable };
    (out_tier, $float:ty) => { *mut RmVerifyTier };
    (hcases, $float:ty) => { *const RmVerifyHistCase };
    (out_counts, $float:ty) => { *mut u64 };
    (out_pair, $float:ty) => { *mut RmVerifyGrowth<$float> };
    (out_abs, $float:ty) => { *mut RmVerifyAbsMaximum<$float> };
    (out_distance, $float:ty) => { *mut RmVerifyDistanceMaximum };
    (float, $float:ty) => { $float };
    (out_i32, $float:ty) => { *mut i32 };
    (out_float, $float:ty) => { *mut $float };
    (out_double, $float:ty) => { *mut f64 };
    (out_u64, $float:ty) => { *mut u64 };
    (out_maximum, $float:ty) => { *mut RmVerifyUlpMaximum };
    (bytes, $float:ty) => { *const u8 };
    (doubles, $float:ty) => { *const f64 };
    (floats, $float:ty) => { *const $float };
    (length, $float:ty) => { usize };
    (double, $float:ty) => { f64 };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, integer) => { false };
    ($p:ident, unsigned) => { false };
    ($p:ident, character) => { false };
    ($p:ident, writer) => { $p.is_none() };
    ($p:ident, context) => { false };
    ($p:ident, float) => { false };
    ($p:ident, double) => { false };
    ($p:ident, length) => { false };
    ($p:ident, $kind:ident) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    ($p:ident, axis) => { &[stringify!($p), "lo", "hi"] };
    ($p:ident, tier) => { &[stringify!($p), "abs", "rel"] };
    ($p:ident, score) => { &["score", "tiers", "axis", "lo", "hi"] };
    ($p:ident, $kind:ident) => { &[stringify!($p)] };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = concat!($doc, "\n\n# Safety\nInput pointers must be non-null, aligned and readable for their lengths, even when empty. Each slice must fit within one allocation and `isize::MAX` bytes. Output pointers must be aligned, writable and valid for their types. Inputs, outputs and detail must be disjoint. Detail may be null.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64($($p: abi!($kind, f64)),*, detail: *mut RmVerifyErrorDetail) -> i32 {
            finish(run(&[$((null!($p, $kind), stringify!($p))),*], &[$(names!($p, $kind)),*], || ($body)($($p),*)), detail)
        }
        #[doc = concat!($doc, "\n\n# Safety\nInput pointers must be non-null, aligned and readable for their lengths, even when empty. Each slice must fit within one allocation and `isize::MAX` bytes. Output pointers must be aligned, writable and valid for their types. Inputs, outputs and detail must be disjoint. Detail may be null.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($p: abi!($kind, f32)),*, detail: *mut RmVerifyErrorDetail) -> i32 {
            finish(run(&[$((null!($p, $kind), stringify!($p))),*], &[$(names!($p, $kind)),*], || ($body)($($p),*)), detail)
        }
    };
}
fn class_code(value: Class) -> i32 {
    match value {
        Class::Nan => 0,
        Class::NegInfinite => 1,
        Class::NegNormal => 2,
        Class::NegSubnormal => 3,
        Class::NegZero => 4,
        Class::PosZero => 5,
        Class::PosSubnormal => 6,
        Class::PosInfinite => 8,
        _ => RM_VERIFY_UNKNOWN_ERROR,
    }
}
export!("Classifies x; output is a dimensionless tag 0..8 in core Class order.", rm_verify_class, rm_verify_class_f32, (x: float, out: out_i32), |x, out| put(out, Ok(class_code(ricemath_verify::class(x)))));
/// C mirror of the largest fractional ULP error and its first zero-based index.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmVerifyUlpMaximum {
    /// Error in fractional ULP units (always double precision).
    pub value: f64,
    /// First index attaining this error.
    pub index: usize,
}
impl From<(f64, usize)> for RmVerifyUlpMaximum {
    fn from((value, index): (f64, usize)) -> Self {
        Self { value, index }
    }
}
// Only called after the export checks nulls; validity follows the C contract.
fn borrowed<'a, T>(data: *const T, len: usize) -> &'a [T] {
    // SAFETY: the caller provides len initialized elements in one valid allocation.
    unsafe { core::slice::from_raw_parts(data, len) }
}
trait ParseFloat: Sized {
    fn parse(text: &str) -> Result<Self, Error>;
}
impl ParseFloat for f64 {
    fn parse(text: &str) -> Result<Self, Error> {
        ricemath_verify::field::parse_f64(text)
    }
}
impl ParseFloat for f32 {
    fn parse(text: &str) -> Result<Self, Error> {
        ricemath_verify::field::parse_f32(text)
    }
}
fn parse_text<T: ParseFloat>(text: *const u8, len: usize) -> Result<T, Error> {
    let text = core::str::from_utf8(borrowed(text, len)).map_err(|_| Error::InvalidInput {
        name: "text",
        reason: "must be UTF-8",
    })?;
    T::parse(text)
}
export!("Compares expected and got classes; output is `int32_t` 0 or 1.", rm_verify_class_match, rm_verify_class_match_f32, (expected: float, got: float, out: out_i32), |expected, got, out| put(out, Ok(i32::from(ricemath_verify::class_match(expected, got)))));
export!("Absolute error in the input units.", rm_verify_abs_error, rm_verify_abs_error_f32, (expected: float, got: float, out: out_float), |expected, got, out| put(out, ricemath_verify::abs_error(expected, got)));
export!("Dimensionless relative error.", rm_verify_rel_error, rm_verify_rel_error_f32, (expected: float, got: float, out: out_float), |expected, got, out| put(out, ricemath_verify::rel_error(expected, got)));
export!("ULP distance; present is 0 for None (out is zero), otherwise 1.", rm_verify_ulp_distance, rm_verify_ulp_distance_f32, (a: float, b: float, out: out_u64, present: out_i32), |a, b, out, present| {
    let value = ricemath_verify::ulp_distance(a, b);
    put(out, Ok(value.unwrap_or(0)))?;
    put(present, Ok(i32::from(value.is_some())))
});
export!("ULP spacing in the input units.", rm_verify_ulp_size, rm_verify_ulp_size_f32, (x: float, out: out_float), |x, out| put(out, ricemath_verify::ulp_size(x)));
export!("Parses len UTF-8 bytes at text with core float grammar.", rm_verify_parse_f64, rm_verify_parse_f32, (text: bytes, len: length, out: out_float), |text, len, out| put(out, parse_text(text, len)));
export!("Absolute fractional ULP error; oracle and output are double precision.", rm_verify_ulp_error, rm_verify_ulp_error_f32, (oracle: double, got: float, out: out_double), |oracle, got, out| put(out, ricemath_verify::fractional::ulp_error(oracle, got)));
export!("Signed fractional ULP error; oracle and output are double precision.", rm_verify_signed_ulp_error, rm_verify_signed_ulp_error_f32, (oracle: double, got: float, out: out_double), |oracle, got, out| put(out, ricemath_verify::fractional::signed_ulp_error(oracle, got)));
export!("Largest fractional ULP error with its first index; lengths count elements.", rm_verify_max_ulp_error, rm_verify_max_ulp_error_f32, (oracle: doubles, oracle_len: length, got: floats, got_len: length, out: out_maximum), |oracle, oracle_len, got, got_len, out| put(out, ricemath_verify::fractional::max_ulp_error(borrowed(oracle, oracle_len), borrowed(got, got_len)).map(RmVerifyUlpMaximum::from)));

use ricemath_verify::{
    Float,
    histogram::{Axis, Histogram},
    score::Score,
    tolerance::Tolerance,
};
// The mirrors contain only C scalar fields and caller-owned pointers.
macro_rules! mirror {
    ($name:ident $(<$t:ident>)?, $doc:literal, {$($field:ident: $kind:ty),*}) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name $(<$t>)? { $(#[doc = stringify!($field)] pub $field: $kind),* }
    };
}
mirror!(RmVerifyTolerance<T>, "Tolerance: kind 0 = `AbsRel`, 1 = `Ulps`; inactive fields ignored.", {kind: i32, abs: T, rel: T, ulps: u64});
mirror!(RmVerifyTier, "Optional first passing tier; present is 0 or 1, value is zero for None.", {value: usize, present: i32});
mirror!(RmVerifyGrowth<T>, "Log2 growth fit: exponent and intercept.", {exponent: T, intercept: T});
mirror!(RmVerifyAbsMaximum<T>, "Largest absolute error in input units and its first index.", {value: T, index: usize});
mirror!(RmVerifyDistanceMaximum, "Largest ULP distance and its first index.", {value: u64, index: usize});
mirror!(RmVerifyTable, "Validated table counts; all text remains caller-owned.", {columns: usize, header: usize, records: usize});
mirror!(RmVerifyCase<T>, "Score case with caller-selected index and double precision input coordinate.", {index: usize, input: f64, expected: T, got: T});
mirror!(RmVerifyScore<T>, "Score input: exactly three tiers, a 4 by 8 histogram; axis 0 = linear, 1 = log10. Cases must be non-null even when empty.", {tiers: [RmVerifyTolerance<T>; 3], axis: i32, lo: f64, hi: f64, cases: *const RmVerifyCase<T>, len: usize});
mirror!(RmVerifyAxis, "Axis: kind 0 = linear, 1 = log10; endpoints always double precision.", {kind: i32, lo: f64, hi: f64});
mirror!(RmVerifyHistCase, "Histogram case: input x and its ULP distance; present zero means no distance (None).", {x: f64, ulps: u64, present: i32});
mirror!(RmVerifyXBin, "Input bin: kind 0 = bin, 1 = under, 2 = over, 3 = NaN; inactive index is zero.", {kind: i32, index: usize});
mirror!(RmVerifyText, "Borrowed UTF-8 slice; valid while the caller keeps the input text alive and unchanged.", {data: *const u8, len: usize});
mirror!(RmVerifyExpect, "Expectation: kind 0 = value, 1 = `NoValue`, 2 = `InvalidInput`, 3 = Format, 4 = Io; inactive fields are zero or null.", {kind: i32, name: RmVerifyText, line: usize});
impl From<&str> for RmVerifyText {
    fn from(text: &str) -> Self {
        Self {
            data: text.as_ptr(),
            len: text.len(),
        }
    }
}
impl From<ricemath_verify::field::Expect<'_>> for RmVerifyExpect {
    fn from(value: ricemath_verify::field::Expect<'_>) -> Self {
        use ricemath_verify::field::Expect;
        let (kind, name, line) = match value {
            Expect::Value => (0, None, 0),
            Expect::NoValue => (1, None, 0),
            Expect::InvalidInput(name) => (2, Some(name), 0),
            Expect::Format(line) => (3, None, line),
            Expect::Io => (4, None, 0),
        };
        Self {
            kind,
            name: name.map_or(
                RmVerifyText {
                    data: core::ptr::null(),
                    len: 0,
                },
                RmVerifyText::from,
            ),
            line,
        }
    }
}
impl From<ricemath_verify::histogram::XBin> for RmVerifyXBin {
    fn from(value: ricemath_verify::histogram::XBin) -> Self {
        use ricemath_verify::histogram::XBin;
        let (kind, index) = match value {
            XBin::Bin(i) => (0, i),
            XBin::Under => (1, 0),
            XBin::Over => (2, 0),
            XBin::Nan => (3, 0),
        };
        Self { kind, index }
    }
}
impl RmVerifyAxis {
    fn core(self) -> Result<Axis, Error> {
        match self.kind {
            0 => Ok(Axis::Linear {
                lo: self.lo,
                hi: self.hi,
            }),
            1 => Ok(Axis::Log10 {
                lo: self.lo,
                hi: self.hi,
            }),
            _ => Err(invalid("axis", "unknown axis kind")),
        }
    }
}
trait ReprFloat: Sized {
    fn repr<W: core::fmt::Write>(w: &mut W, x: Self) -> core::fmt::Result;
}
impl ReprFloat for f64 {
    fn repr<W: core::fmt::Write>(w: &mut W, x: Self) -> core::fmt::Result {
        ricemath_verify::field::write_repr_f64(w, x)
    }
}
impl ReprFloat for f32 {
    fn repr<W: core::fmt::Write>(w: &mut W, x: Self) -> core::fmt::Result {
        ricemath_verify::field::write_repr_f32(w, x)
    }
}
fn format_repr<T: ReprFloat>(
    w: Option<Writer>,
    ctx: *mut core::ffi::c_void,
    x: T,
) -> Result<usize, Error> {
    let mut w = Callback {
        writer: w.ok_or_else(|| invalid("w", "missing writer"))?,
        ctx,
        count: 0,
    };
    T::repr(&mut w, x).map_err(|_| Error::Io {
        reason: "the writer failed",
    })?;
    Ok(w.count)
}
export!("Parses an expectation token from len UTF-8 bytes; names borrow text.", rm_verify_parse_expect, rm_verify_parse_expect_f32, (text: bytes, len: length, out: out_expect), |text, len, out| put(out, ricemath_verify::field::parse_expect(utf8(text, len, "text")?).map(RmVerifyExpect::from)));
export!("Splits len UTF-8 bytes using a Unicode scalar separator (comma or semicolon); writes borrowed slices. Capacity failure leaves buffer and out unchanged.", rm_verify_list, rm_verify_list_f32, (text: bytes, len: length, separator: character, buffer: texts, capacity: length, out: out_length), |text, len, separator, buffer: *mut RmVerifyText, capacity, out| {
    let text = utf8(text, len, "text")?;
    let separator = char::from_u32(separator).ok_or_else(|| invalid("separator", "invalid Unicode scalar"))?;
    let items = ricemath_verify::field::list(text, separator)?;
    let count = items.clone().count();
    if count > capacity { return Err(invalid("capacity", "buffer is too small")); }
    for (i, item) in items.enumerate() {
        // SAFETY: i is below count <= capacity; buffer is valid and disjoint from text.
        unsafe { buffer.wrapping_add(i).write(RmVerifyText::from(item)); }
    }
    put(out, Ok(count))
});
export!("Streams Python repr UTF-8 to w; out is bytes written. Failed callbacks may leave a prefix.", rm_verify_write_repr_f64, rm_verify_write_repr_f32, (w: writer, ctx: context, x: float, out: out_length), |w, ctx, x, out| put(out, format_repr(w, ctx, x)));
export!("Finds the input bin; the f32 alias also uses the core double precision axis and coordinate.", rm_verify_x_bin, rm_verify_x_bin_f32, (axis: axis, bins: length, x: double, out: out_xbin), |axis: *const RmVerifyAxis, bins, x, out| {
    let axis = borrowed(axis, 1).first().ok_or_else(|| invalid("axis", "missing axis"))?.core()?;
    put(out, ricemath_verify::histogram::x_bin(&axis, bins, x).map(RmVerifyXBin::from))
});
export!("Finds the error bin; present zero means None, any other value means Some(ulps). Both aliases use u64 distances.", rm_verify_error_bin, rm_verify_error_bin_f32, (bins: length, ulps: unsigned, present: integer, out: out_length), |bins, ulps, present, out| put(out, ricemath_verify::histogram::error_bin(bins, (present != 0).then_some(ulps))));
// The histogram exports use the shape 4 input bins by 8 error bins, as the score does.
fn hist_build(
    axis: *const RmVerifyAxis,
    cases: *const RmVerifyHistCase,
    len: usize,
) -> Result<Histogram<4, 8>, Error> {
    let axis = borrowed(axis, 1)
        .first()
        .ok_or_else(|| invalid("axis", "missing axis"))?
        .core()?;
    let mut h = Histogram::<4, 8>::new(axis)?;
    for c in borrowed(cases, len) {
        h.add(c.x, (c.present != 0).then_some(c.ulps));
    }
    Ok(h)
}
fn hist_counts(h: &Histogram<4, 8>, out: *mut u64) {
    let all = (0..4)
        .flat_map(|i| (0..8).map(move |j| (i, j)))
        .map(|(i, j)| h.cell(i, j))
        .chain([h.under(), h.over(), h.nan()]);
    for (k, v) in all.enumerate() {
        // SAFETY: the contract requires 35 writable u64 values at out; k is below 35.
        let slot = unsafe { out.add(k) };
        // SAFETY: slot is inside the 35 writable u64 values of the contract.
        unsafe { slot.write(v) };
    }
}
export!("Builds two 4 by 8 histograms from case lists, adds the counts of the second into the first and writes 35 counts to out (32 cells row by row, then under, over, NaN). Unequal axes fail with the name from.", rm_verify_merge_histograms, rm_verify_merge_histograms_f32, (axis: axis, cases: hcases, len: length, from: axis, from_cases: hcases, from_len: length, out: out_counts), |axis, cases, len, from, from_cases, from_len, out| {
    let mut into = hist_build(axis, cases, len)?;
    let other = hist_build(from, from_cases, from_len)?;
    ricemath_verify::histogram::merge_histograms(&mut into, &other)?;
    hist_counts(&into, out);
    Ok(())
});
export!("Builds a 4 by 8 histogram from a case list and writes the saturating total of all counts.", rm_verify_histogram_total, rm_verify_histogram_total_f32, (axis: axis, cases: hcases, len: length, out: out_u64), |axis, cases, len, out| put(out, hist_build(axis, cases, len).map(|h| ricemath_verify::histogram::histogram_total(&h))));
export!("Builds a 4 by 8 histogram from a case list and finds the first error bin at rank max(1, ceil(num * n / den)); present zero in out means None.", rm_verify_error_quantile, rm_verify_error_quantile_f32, (axis: axis, cases: hcases, len: length, num: unsigned, den: unsigned, out: out_tier), |axis, cases, len, num, den, out| {
    let h = hist_build(axis, cases, len)?;
    put(out, ricemath_verify::histogram::error_quantile(&h, num, den).map(|q| q.map_or(RmVerifyTier { value: 0, present: 0 }, |value| RmVerifyTier { value, present: 1 })))
});
/// UTF-8 writer callback: return zero on success, nonzero on failure. Bytes are borrowed only during the call.
pub type Writer = unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, usize) -> i32;
fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}
fn utf8<'a>(text: *const u8, len: usize, name: &'static str) -> Result<&'a str, Error> {
    core::str::from_utf8(borrowed(text, len)).map_err(|_| invalid(name, "must be UTF-8"))
}
impl<T: Float> RmVerifyTolerance<T> {
    fn core(self, name: &'static str) -> Result<Tolerance<T>, Error> {
        match self.kind {
            0 => Ok(Tolerance::AbsRel {
                abs: self.abs,
                rel: self.rel,
            }),
            1 => Ok(Tolerance::Ulps(self.ulps)),
            _ => Err(invalid(name, "unknown tolerance kind")),
        }
    }
}
fn single_check<T: Float>(
    tolerance: *const RmVerifyTolerance<T>,
    expected: T,
    got: T,
) -> Result<i32, Error> {
    let tier = borrowed(tolerance, 1)
        .first()
        .ok_or_else(|| invalid("tolerance", "missing tolerance"))?
        .core("tolerance")?;
    ricemath_verify::tolerance::check(&tier, expected, got).map(i32::from)
}
fn tier_check<T: Float>(
    tiers: &[RmVerifyTolerance<T>],
    expected: T,
    got: T,
) -> Result<RmVerifyTier, Error> {
    if tiers.is_empty() {
        return Err(invalid("tiers", "must not be empty"));
    }
    for (value, tier) in tiers.iter().enumerate() {
        if ricemath_verify::tolerance::first_passing(&[tier.core("tiers")?], expected, got)?
            .is_some()
        {
            return Ok(RmVerifyTier { value, present: 1 });
        }
    }
    Ok(RmVerifyTier {
        value: 0,
        present: 0,
    })
}
fn score_core<T: Float>(score: *const RmVerifyScore<T>) -> Result<Score<T, 3, 4, 8>, Error> {
    let s = borrowed(score, 1)
        .first()
        .ok_or_else(|| invalid("score", "missing descriptor"))?;
    if s.cases.is_null() {
        return Err(invalid("score", "cases pointer is null"));
    }
    let axis = match s.axis {
        0 => Axis::Linear { lo: s.lo, hi: s.hi },
        1 => Axis::Log10 { lo: s.lo, hi: s.hi },
        _ => return Err(invalid("axis", "unknown axis kind")),
    };
    let mut tiers = [Tolerance::Ulps(0); 3];
    for (out, input) in tiers.iter_mut().zip(s.tiers) {
        *out = input.core("tiers")?;
    }
    let mut result = Score::new(tiers, Histogram::new(axis)?)?;
    for c in borrowed(s.cases, s.len) {
        result.add(c.index, c.input, c.expected, c.got);
    }
    Ok(result)
}
struct Callback {
    writer: Writer,
    ctx: *mut core::ffi::c_void,
    count: usize,
}
impl core::fmt::Write for Callback {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        // SAFETY: the export caller supplies a callable writer and its context; text lives through the call.
        let code = unsafe { (self.writer)(self.ctx, text.as_ptr(), text.len()) };
        if code != 0 {
            return Err(core::fmt::Error);
        }
        self.count += text.len();
        Ok(())
    }
}
fn format_score<T: Float>(
    w: Option<Writer>,
    ctx: *mut core::ffi::c_void,
    title: Option<&str>,
    score: *const RmVerifyScore<T>,
) -> Result<usize, Error> {
    let score = score_core(score)?;
    let mut w = Callback {
        writer: w.ok_or_else(|| invalid("w", "missing writer"))?,
        ctx,
        count: 0,
    };
    match title {
        Some(title) => ricemath_verify::report::write_markdown(&mut w, title, &score),
        None => ricemath_verify::score::write_summary(&mut w, &score),
    }
    .map_err(|_| Error::Io {
        reason: "the writer failed",
    })?;
    Ok(w.count)
}
export!("Validates len UTF-8 bytes; returns column, header and record counts.", rm_verify_parse_table, rm_verify_parse_table_f32, (text: bytes, len: length, out: out_table), |text, len, out| {
    let t = ricemath_verify::table::parse_table(utf8(text, len, "text")?)?;
    put(out, Ok(RmVerifyTable { columns: t.column_count(), header: t.header_lines(), records: t.record_count() }))
});
#[cfg(feature = "std")]
export!("Reads a UTF-8 path of len bytes into buffer with capacity bytes; out is bytes written, without a terminator. Insufficient capacity leaves buffer and out unchanged.", rm_verify_read_file, rm_verify_read_file_f32, (path: bytes, len: length, buffer: buffer, capacity: length, out: out_length), |path, len, buffer, capacity, out| {
    let value = ricemath_verify::table::read_file(std::path::Path::new(utf8(path, len, "path")?))?;
    if value.len() > capacity { return Err(invalid("capacity", "buffer is too small")); }
    // SAFETY: capacity checked above; the caller supplies a disjoint writable buffer.
    unsafe { core::ptr::copy_nonoverlapping(value.as_ptr(), buffer, value.len()); }
    put(out, Ok(value.len()))
});
export!("Checks a C tolerance; output is 0 or 1.", rm_verify_check, rm_verify_check_f32, (tolerance: tier, expected: float, got: float, out: out_i32), |tolerance, expected, got, out| put(out, single_check(tolerance, expected, got)));
export!("Finds the first passing tolerance in a nonempty list of len tiers.", rm_verify_first_passing, rm_verify_first_passing_f32, (tiers: tier, len: length, expected: float, got: float, out: out_tier), |tiers, len, expected, got, out| put(out, tier_check(borrowed(tiers, len), expected, got)));
export!("Smallest passing absolute bound in input units.", rm_verify_min_abs, rm_verify_min_abs_f32, (expected: float, got: float, out: out_float), |expected, got, out| put(out, ricemath_verify::tolerance::min_abs(expected, got)));
export!("Smallest passing dimensionless relative bound.", rm_verify_min_rel, rm_verify_min_rel_f32, (expected: float, got: float, out: out_float), |expected, got, out| put(out, ricemath_verify::tolerance::min_rel(expected, got)));
export!("Fits log2 errors to log2 sizes, returning exponent and intercept.", rm_verify_growth_fit, rm_verify_growth_fit_f32, (sizes: floats, sizes_len: length, errors: floats, errors_len: length, out: out_pair), |sizes, sizes_len, errors, errors_len, out| put(out, ricemath_verify::score::growth_fit(borrowed(sizes, sizes_len), borrowed(errors, errors_len)).map(|(exponent, intercept)| RmVerifyGrowth { exponent, intercept })));
export!("Streams summary UTF-8 to w(ctx, bytes, len); out is total bytes on success. Context may be null; callback failures can leave a written prefix.", rm_verify_write_summary, rm_verify_write_summary_f32, (w: writer, ctx: context, score: score, out: out_length), |w, ctx, score, out| put(out, format_score(w, ctx, None, score)));
export!("Streams markdown UTF-8 to w; title is title_len UTF-8 bytes; out is total bytes on success. Context may be null; callback failures can leave a written prefix.", rm_verify_write_markdown, rm_verify_write_markdown_f32, (w: writer, ctx: context, title: bytes, title_len: length, score: score, out: out_length), |w, ctx, title, title_len, score, out| put(out, format_score(w, ctx, Some(utf8(title, title_len, "title")?), score)));
export!("l2_norm: lengths count elements; result uses input units.", rm_verify_l2_norm, rm_verify_l2_norm_f32, (x: floats, len: length, out: out_float), |x, len, out| put(out, ricemath_verify::vector::l2_norm(borrowed(x, len))));
export!("l1_norm: lengths count elements; result uses input units.", rm_verify_l1_norm, rm_verify_l1_norm_f32, (x: floats, len: length, out: out_float), |x, len, out| put(out, ricemath_verify::vector::l1_norm(borrowed(x, len))));
export!("rel_l2_error: lengths count elements; relative results are dimensionless, maxima keep the first index.", rm_verify_rel_l2_error, rm_verify_rel_l2_error_f32, (expected: floats, expected_len: length, got: floats, got_len: length, out: out_float), |expected, expected_len, got, got_len, out| put(out, ricemath_verify::vector::rel_l2_error(borrowed(expected, expected_len), borrowed(got, got_len))));
export!("rel_max_error: lengths count elements; relative results are dimensionless, maxima keep the first index.", rm_verify_rel_max_error, rm_verify_rel_max_error_f32, (expected: floats, expected_len: length, got: floats, got_len: length, out: out_float), |expected, expected_len, got, got_len, out| put(out, ricemath_verify::vector::rel_max_error(borrowed(expected, expected_len), borrowed(got, got_len))));
export!("max_abs_error: lengths count elements; relative results are dimensionless, maxima keep the first index.", rm_verify_max_abs_error, rm_verify_max_abs_error_f32, (expected: floats, expected_len: length, got: floats, got_len: length, out: out_abs), |expected, expected_len, got, got_len, out| put(out, ricemath_verify::vector::max_abs_error(borrowed(expected, expected_len), borrowed(got, got_len)).map(|(value, index)| RmVerifyAbsMaximum { value, index })));
export!("rel_l1_error: lengths count elements; relative results are dimensionless, maxima keep the first index.", rm_verify_rel_l1_error, rm_verify_rel_l1_error_f32, (expected: floats, expected_len: length, got: floats, got_len: length, out: out_float), |expected, expected_len, got, got_len, out| put(out, ricemath_verify::vector::rel_l1_error(borrowed(expected, expected_len), borrowed(got, got_len))));
export!("max_ulp_distance: lengths count elements; relative results are dimensionless, maxima keep the first index.", rm_verify_max_ulp_distance, rm_verify_max_ulp_distance_f32, (expected: floats, expected_len: length, got: floats, got_len: length, out: out_distance), |expected, expected_len, got, got_len, out| put(out, ricemath_verify::vector::max_ulp_distance(borrowed(expected, expected_len), borrowed(got, got_len)).map(|(value, index)| RmVerifyDistanceMaximum { value, index })));
/// Extracts the low-byte error kind from a full return code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static terminated name of the low-byte kind, or unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_error_kind_name(code: i32) -> *const c_char {
    match rm_verify_error_kind(code) {
        RM_VERIFY_OK => c"ok",
        RM_VERIFY_INVALID_INPUT => c"invalid_input",
        RM_VERIFY_NO_VALUE => c"no_value",
        RM_VERIFY_FORMAT => c"format",
        RM_VERIFY_IO => c"io",
        RM_VERIFY_NULL_POINTER => c"null_pointer",
        RM_VERIFY_PANIC => c"panic",
        RM_VERIFY_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
/// Returns the core version as a static terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
<<<<<<< HEAD
// Batch pointers obey the same non-null, disjoint output contract as scalar exports.
fn batch_output<'a>(data: *mut f64, len: usize) -> &'a mut [f64] {
    // SAFETY: the export caller supplies a writable, aligned, disjoint allocation.
    unsafe { core::slice::from_raw_parts_mut(data, len) }
}
fn run_batch(
    nulls: &[(bool, &'static str)],
    params: &[&[&str]],
    call: impl FnOnce() -> Result<(), ricemath_verify::batch::BatchError>,
) -> Result<(), Fault> {
    let mut first_index = None;
    run(nulls, params, || {
        call().map_err(|failure| match failure {
            ricemath_verify::batch::BatchError::Element { index, error } => {
                first_index = Some(index);
                error
            }
            ricemath_verify::batch::BatchError::Length { name, .. } => Error::InvalidInput {
                name,
                reason: "length must equal the first input length",
            },
        })
    })
    .map_err(|mut fault| {
        if first_index.is_some() {
            fault.reason.1 = first_index;
        }
        fault
    })
}
type BinaryBatch = fn(&[f64], &[f64], &mut [f64]) -> Result<(), ricemath_verify::batch::BatchError>;
fn binary_batch(
    first: (*const f64, usize),
    second: (*const f64, usize),
    output: (*mut f64, usize),
    first_name: &'static str,
    call: BinaryBatch,
) -> Result<(), Fault> {
    run_batch(
        &[
            (first.0.is_null(), first_name),
            (false, "first_len"),
            (second.0.is_null(), "got"),
            (false, "got_len"),
            (output.0.is_null(), "output"),
            (false, "output_len"),
        ],
        &[
            &[first_name],
            &["first_len"],
            &["got"],
            &["got_len"],
            &["output"],
            &["output_len"],
        ],
        || {
            call(
                borrowed(first.0, first.1),
                borrowed(second.0, second.1),
                batch_output(output.0, output.1),
            )
        },
    )
}

/// Batch `abs_error`; writes all entries, NaN on failure; detail.index is the first failing element.
///
/// # Safety
/// Pointers must be non-null, aligned and valid for their lengths, even when empty.
/// Each slice must fit one allocation and `isize::MAX` bytes. Output and detail must
/// be disjoint from all inputs and each other. Inputs may overlap each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_verify_abs_error_batch(
    expected: *const f64,
    expected_len: usize,
    got: *const f64,
    got_len: usize,
    output: *mut f64,
    output_len: usize,
    detail: *mut RmVerifyErrorDetail,
) -> i32 {
    finish(
        binary_batch(
            (expected, expected_len),
            (got, got_len),
            (output, output_len),
            "expected",
            ricemath_verify::batch::abs_error_batch,
        ),
        detail,
    )
}

/// Batch `rel_error`; writes all entries, NaN on failure; detail.index is the first failing element.
///
/// # Safety
/// Pointers must be non-null, aligned and valid for their lengths, even when empty.
/// Each slice must fit one allocation and `isize::MAX` bytes. Output and detail must
/// be disjoint from all inputs and each other. Inputs may overlap each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_verify_rel_error_batch(
    expected: *const f64,
    expected_len: usize,
    got: *const f64,
    got_len: usize,
    output: *mut f64,
    output_len: usize,
    detail: *mut RmVerifyErrorDetail,
) -> i32 {
    finish(
        binary_batch(
            (expected, expected_len),
            (got, got_len),
            (output, output_len),
            "expected",
            ricemath_verify::batch::rel_error_batch,
        ),
        detail,
    )
}

/// Batch `ulp_error`; writes all entries, NaN on failure; detail.index is the first failing element.
///
/// # Safety
/// Pointers must be non-null, aligned and valid for their lengths, even when empty.
/// Each slice must fit one allocation and `isize::MAX` bytes. Output and detail must
/// be disjoint from all inputs and each other. Inputs may overlap each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_verify_ulp_error_batch(
    oracle: *const f64,
    oracle_len: usize,
    got: *const f64,
    got_len: usize,
    output: *mut f64,
    output_len: usize,
    detail: *mut RmVerifyErrorDetail,
) -> i32 {
    finish(
        binary_batch(
            (oracle, oracle_len),
            (got, got_len),
            (output, output_len),
            "oracle",
            ricemath_verify::batch::ulp_error_batch,
        ),
        detail,
    )
}

/// Batch `signed_ulp_error`; writes all entries, NaN on failure; detail.index is the first failing element.
///
/// # Safety
/// Pointers must be non-null, aligned and valid for their lengths, even when empty.
/// Each slice must fit one allocation and `isize::MAX` bytes. Output and detail must
/// be disjoint from all inputs and each other. Inputs may overlap each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_verify_signed_ulp_error_batch(
    oracle: *const f64,
    oracle_len: usize,
    got: *const f64,
    got_len: usize,
    output: *mut f64,
    output_len: usize,
    detail: *mut RmVerifyErrorDetail,
) -> i32 {
    finish(
        binary_batch(
            (oracle, oracle_len),
            (got, got_len),
            (output, output_len),
            "oracle",
            ricemath_verify::batch::signed_ulp_error_batch,
        ),
        detail,
    )
}

/// Batch `ulp_size`; writes all entries, NaN on failure; detail.index is the first failing element.
///
/// # Safety
/// Pointers must be non-null, aligned and valid for their lengths, even when empty.
/// Each slice must fit one allocation and `isize::MAX` bytes. Output and detail must
/// be disjoint from all inputs and each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_verify_ulp_size_batch(
    x: *const f64,
    x_len: usize,
    output: *mut f64,
    output_len: usize,
    detail: *mut RmVerifyErrorDetail,
) -> i32 {
    finish(
        run_batch(
            &[
                (x.is_null(), "x"),
                (false, "x_len"),
                (output.is_null(), "output"),
                (false, "output_len"),
            ],
            &[&["x"], &["x_len"], &["output"], &["output_len"]],
            || {
                ricemath_verify::batch::ulp_size_batch(
                    borrowed(x, x_len),
                    batch_output(output, output_len),
                )
            },
        ),
        detail,
    )
=======
#[rustfmt::skip]
mod number_forms;
pub use number_forms::*;

/// An exact signed ratio; denominator must be nonzero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator.
    pub den: i64,
}
fn integer_real(value: i64, name: &'static str) -> Result<f64, Error> {
    use ricemath_verify::ExactNumber;
    value.to_f64().ok_or(Error::InvalidInput {
        name,
        reason: "integer is not exactly representable as double",
    })
}
fn ratio_real(value: RmRatio, name: &'static str) -> Result<f64, Error> {
    use ricemath_verify::ExactNumber;
    let fraction = (value.num, value.den)
        .to_fraction()
        .ok_or(Error::InvalidInput {
            name,
            reason: "denominator must be nonzero",
        })?;
    if fraction.denom() == 1 {
        let integer = fraction.numer();
        i64::try_from(integer)
            .ok()
            .and_then(ExactNumber::to_f64)
            .or_else(|| u64::try_from(integer).ok().and_then(ExactNumber::to_f64))
            .ok_or(Error::InvalidInput {
                name,
                reason: "integer is not exactly representable as double",
            })
    } else {
        fraction.to_f64().ok_or(Error::NoValue {
            reason: "ratio has no double value",
        })
    }
>>>>>>> d6c766418381f5aad4810d7d00576c2bd607405a
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::size_of, ptr};
    // Given exact and short buffers, when text is copied, then UTF-8 and the final nul are preserved.
    #[test]
    fn copy_text_exact_capacity_and_utf8_boundaries() {
        fn bytes<const N: usize>(s: &str) -> [u8; N] {
            copy_text::<N>(s).map(|c| c.to_ne_bytes()[0])
        }
        assert_eq!(bytes::<0>("é"), []);
        assert_eq!(bytes::<1>("é"), [0]);
        assert_eq!(bytes::<2>("é"), [0, 0]);
        assert_eq!(bytes::<3>("é"), [0xc3, 0xa9, 0]);
        assert_eq!(bytes::<4>("éé"), [0xc3, 0xa9, 0, 0]);
        assert_eq!(bytes::<4>("abc"), *b"abc\0");
        assert_eq!(bytes::<4>("abcd"), *b"abc\0");
        assert_eq!(bytes::<4>("a€"), *b"a\0\0\0");
        assert_eq!(bytes::<4>("🦀"), [0; 4]);
        assert_eq!(bytes::<5>("🦀x"), [0xf0, 0x9f, 0xa6, 0x80, 0]);
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmVerifyErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:literal),*) => {
                $(assert_eq!(core::mem::offset_of!(RmVerifyErrorDetail, $field), $offset);)*
            };
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
    }
    fn text(chars: &[c_char]) -> &str {
        let len = chars.iter().position(|&c| c == 0).unwrap();
        // SAFETY: c_char has byte alignment; these are len initialized bytes.
        let bytes = unsafe { core::slice::from_raw_parts(chars.as_ptr().cast::<u8>(), len) };
        core::str::from_utf8(bytes).unwrap()
    }
    macro_rules! precision_test {
        ($test:ident, $float:ty, $bits:ty, $func:ident) => {
            #[test]
            fn $test() {
                let mut count = 0;
                for line in include_str!("../../tests/fixtures/exact.tsv").lines() {
                    let mut cols = line.split('\t');
                    if cols.next() != Some("class") || cols.next() != Some(stringify!($float)) {
                        continue;
                    }
                    let hex = cols.next().unwrap().strip_prefix("0x").unwrap();
                    let x = <$float>::from_bits(<$bits>::from_str_radix(hex, 16).unwrap());
                    let mut out = -1;
                    let mut d = RmVerifyErrorDetail::default();
                    d.code = 99;
                    // SAFETY: both output objects are valid and disjoint.
                    assert_eq!(unsafe { $func(x, &raw mut out, &raw mut d) }, 0);
                    assert_eq!(out, class_code(ricemath_verify::class(x)));
                    assert_eq!(d, RmVerifyErrorDetail::default());
                    // SAFETY: a null detail is permitted; out is valid.
                    assert_eq!(unsafe { $func(x, &raw mut out, ptr::null_mut()) }, 0);
                    // SAFETY: null output pointers are checked before use.
                    assert_eq!(unsafe { $func(x, ptr::null_mut(), &raw mut d) }, 517);
                    assert_eq!((d.code, text(&d.field)), (517, "out"));
                    assert_eq!(text(&d.reason), "the pointer is null");
                    // SAFETY: null pointers are checked or optional.
                    assert_eq!(unsafe { $func(x, ptr::null_mut(), ptr::null_mut()) }, 517);
                    count += 1;
                }
                assert_eq!(count, 68);
            }
        };
    }
    precision_test!(class_f64, f64, u64, rm_verify_class);
    precision_test!(class_f32, f32, u32, rm_verify_class_f32);
    #[test]
    fn errors_and_write_order() {
        let mut out = 42.0;
        let mut d = RmVerifyErrorDetail::default();
        let params: &[&[&str]] = &[&["expected", "x"], &["got"]];
        let result = run(&[(false, "out")], params, || {
            put(&raw mut out, ricemath_verify::abs_error(f64::NAN, 0.0))
        });
        assert_eq!(finish(result, &raw mut d), 257);
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
        let texts = (text(&d.field), text(&d.reason));
        assert_eq!(texts, ("expected", "must be finite"));
        let result = run(&[(true, "a"), (true, "b")], &[], || panic!("not called"));
        assert_eq!(finish(result, &raw mut d), 261);
        assert_eq!(text(&d.field), "a");
        let e = Error::Format {
            line: 12,
            reason: "bad row",
        };
        let d = fault_of(&e, &[]).detail();
        assert_eq!((d.code, d.set, d.index), (3, RM_VERIFY_DETAIL_INDEX, 12));
    }
    #[test]
    fn fixed_functions_and_text() {
        assert_eq!(rm_verify_error_kind(517), 5);
        // SAFETY: the fixed functions return static terminated strings.
        let name = unsafe { CStr::from_ptr(rm_verify_error_kind_name(999)) };
        assert_eq!(name.to_bytes(), b"unknown");
        // SAFETY: the version is a static terminated string.
        let version = unsafe { CStr::from_ptr(rm_verify_version()) };
        assert_eq!(version.to_bytes(), ricemath_verify::VERSION.as_bytes());
        let e = Error::InvalidInput {
            name: "éééééééééééééééé",
            reason: "bad",
        };
        let d = fault_of(&e, &[]).detail();
        assert_eq!(text(&d.field).len(), 30);
        assert_eq!(d.field.last(), Some(&0));
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_details() {
        let mut d = RmVerifyErrorDetail::default();
        let result = run(&[], &[], || panic!("test panic"));
        assert_eq!(finish(result, &raw mut d), RM_VERIFY_PANIC);
        assert_eq!(text(&d.reason), "the library had an internal error");
    }
    macro_rules! check {
        ($func:ident, ($($arg:expr),*), $expected:expr, $initial:expr, $pos:expr, $($bits_op:tt)*) => {{
            let expected = $expected;
            let mut out = $initial;
            let mut d = RmVerifyErrorDetail { code: 99, ..Default::default() };
            // SAFETY: inputs and disjoint output objects are valid.
            assert_eq!(unsafe { $func($($arg,)* &raw mut out, &raw mut d) }, 0);
            assert_eq!(out$($bits_op)*, expected$($bits_op)*);
            assert_eq!(d, RmVerifyErrorDetail::default());
            // SAFETY: detail may be null; all other pointers are valid.
            assert_eq!(unsafe { $func($($arg,)* &raw mut out, ptr::null_mut()) }, 0);
            // SAFETY: null output is checked before dereferencing.
            assert_eq!(unsafe { $func($($arg,)* ptr::null_mut(), &raw mut d) }, $pos * 256 + 5);
            assert_eq!(text(&d.field), "out");
            assert_eq!(text(&d.reason), "the pointer is null");
            // SAFETY: output is checked and detail is optional.
            assert_eq!(unsafe { $func($($arg,)* ptr::null_mut(), ptr::null_mut()) }, $pos * 256 + 5);
        }};
    }
    macro_rules! failure {
        ($t:ty, $func:ident, ($($arg:expr),*), $expected:expr, $position:expr) => {{
            let mut out: $t = 42.0;
            let mut d = RmVerifyErrorDetail::default();
            let expected = fault_of(&$expected, &$position).detail();
            // SAFETY: valid disjoint outputs; scalar or borrowed inputs are valid.
            assert_eq!(unsafe { $func($($arg,)* &raw mut out, &raw mut d) }, expected.code);
            assert_eq!(d, expected);
            assert_eq!(out.to_bits(), <$t>::to_bits(42.0));
            // SAFETY: null detail is optional and out is valid.
            assert_eq!(unsafe { $func($($arg,)* &raw mut out, ptr::null_mut()) }, expected.code);
            assert_eq!(out.to_bits(), <$t>::to_bits(42.0));
        }};
    }
    // Given fixture inputs, when C exports run, then bits and details match the core.
    macro_rules! wrapper_tests {
        ($test:ident, $errors:ident, $t:ty, $bits:ty, $class:ident, $abs:ident, $rel:ident,
         $distance:ident, $size:ident, $parse:ident, $ulp:ident, $signed:ident, $max:ident) => {
            #[test]
            fn $test() {
                let decode = |hex: &str| <$t>::from_bits(<$bits>::from_str_radix(hex.strip_prefix("0x").unwrap(), 16).unwrap());
                let mut seen = [false; 9];
                for line in include_str!("../../tests/fixtures/exact.tsv").lines() {
                    let mut cols = line.split('\t');
                    let name = cols.next().unwrap_or("");
                    if cols.next() != Some(stringify!($t)) { continue; }
                    let args = cols.next().unwrap();
                    if cols.next() != Some("-") { continue; }
                    match name {
                        "class_match" | "abs_error" => {
                            let (a, b) = args.split_once(',').unwrap();
                            let (a, b) = (decode(a), decode(b));
                            if name == "class_match" {
                                check!($class, (a, b), i32::from(ricemath_verify::class_match(a, b)), -1, 3,);
                                *seen.get_mut(0).unwrap() = true;
                            } else {
                                check!($abs, (a, b), ricemath_verify::abs_error(a, b).unwrap(), 42.0, 3, .to_bits());
                                *seen.get_mut(1).unwrap() = true;
                            }
                        }
                        "ulp_size" => {
                            let x = decode(args);
                            check!($size, (x), ricemath_verify::ulp_size(x).unwrap(), 42.0, 2, .to_bits());
                            *seen.get_mut(2).unwrap() = true;
                        }
                        "ulp_distance" => {
                            let (a, b) = args.split_once(',').unwrap();
                            let (a, b) = (decode(a), decode(b));
                            let expected = ricemath_verify::ulp_distance(a, b);
                            let (mut out, mut present) = (99, -1);
                            // SAFETY: outputs are valid, disjoint and detail is optional.
                            assert_eq!(unsafe { $distance(a, b, &raw mut out, &raw mut present, ptr::null_mut()) }, 0);
                            assert_eq!(out, expected.unwrap_or(0));
                            assert_eq!(present, i32::from(expected.is_some()));
                            let mut d = RmVerifyErrorDetail::default();
                            // SAFETY: null output is checked before use.
                            assert_eq!(unsafe { $distance(a, b, ptr::null_mut(), &raw mut present, &raw mut d) }, 773);
                            assert_eq!(present, i32::from(expected.is_some()));
                            // SAFETY: null presence output is checked before any write.
                            assert_eq!(unsafe { $distance(a, b, &raw mut out, ptr::null_mut(), &raw mut d) }, 1029);
                            assert_eq!(out, expected.unwrap_or(0));
                            assert_eq!(text(&d.field), "present");
                            assert_eq!(text(&d.reason), "the pointer is null");
                            // SAFETY: null pointers are checked or optional.
                            assert_eq!(unsafe { $distance(a, b, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) }, 773);
                            *seen.get_mut(3).unwrap() = true;
                        }
                        name if name == concat!("parse_", stringify!($t)) => {
                            let value = <$t as ParseFloat>::parse(args).unwrap();
                            check!($parse, (args.as_ptr(), args.len()), value, 42.0, 3, .to_bits());
                            *seen.get_mut(4).unwrap() = true;
                        }
                        _ => {}
                    }
                }
                for line in include_str!("../../tests/fixtures/values.tsv").lines() {
                    let mut cols = line.split('\t');
                    let name = cols.next().unwrap_or("");
                    if cols.next() != Some(stringify!($t)) { continue; }
                    let args = cols.next().unwrap();
                    if cols.next() != Some("-") { continue; }
                    if name == "rel_error" {
                        let (a, b) = args.split_once(',').unwrap();
                        let (a, b) = (decode(a), decode(b));
                        check!($rel, (a, b), ricemath_verify::rel_error(a, b).unwrap(), 42.0, 3, .to_bits());
                        *seen.get_mut(5).unwrap() = true;
                    } else if name == "ulp_error" {
                        let (a, b) = args.split_once(',').unwrap();
                        let a = f64::from_bits(u64::from_str_radix(a.strip_prefix("0x").unwrap(), 16).unwrap());
                        let b = decode(b);
                        check!($ulp, (a, b), ricemath_verify::fractional::ulp_error(a, b).unwrap(), 42.0, 3, .to_bits());
                        check!($signed, (a, b), ricemath_verify::fractional::signed_ulp_error(a, b).unwrap(), 42.0, 3, .to_bits());
                        let oracle = [a, a];
                        let got = [b, b];
                        let expected = ricemath_verify::fractional::max_ulp_error(&oracle, &got).unwrap();
                        check!($max, (oracle.as_ptr(), oracle.len(), got.as_ptr(), got.len()), RmVerifyUlpMaximum::from(expected), RmVerifyUlpMaximum { value: -1.0, index: usize::MAX }, 5, .value.to_bits());
                        let mut maximum = RmVerifyUlpMaximum { value: -1.0, index: usize::MAX };
                        // SAFETY: input arrays and the disjoint output are valid; detail is optional.
                        assert_eq!(unsafe { $max(oracle.as_ptr(), 2, got.as_ptr(), 2, &raw mut maximum, ptr::null_mut()) }, 0);
                        assert_eq!(maximum.index, expected.1);
                        for slot in seen.iter_mut().skip(6) { *slot = true; }
                    }
                }
                assert!(seen.into_iter().all(core::convert::identity));
            }
            #[test]
            fn $errors() {
                failure!($t, $abs, (<$t>::NAN, <$t>::INFINITY), ricemath_verify::abs_error(<$t>::NAN, <$t>::INFINITY).unwrap_err(), [&["expected"][..], &["got"][..]]);
                failure!($t, $size, (<$t>::INFINITY), ricemath_verify::ulp_size(<$t>::INFINITY).unwrap_err(), [&["x"][..]]);
                failure!(f64, $ulp, (f64::NAN, <$t>::NAN), ricemath_verify::fractional::ulp_error(f64::NAN, <$t>::NAN).unwrap_err(), [&["oracle"][..], &["got"][..]]);
                failure!($t, $parse, (b"bad".as_ptr(), 3), Error::InvalidInput { name: "text", reason: concat!("invalid ", stringify!($t), " text") }, [&["text"][..]]);
                let mut out: $t = 42.0;
                let mut d = RmVerifyErrorDetail::default();
                // SAFETY: null input is checked before use, even for length zero.
                assert_eq!(unsafe { $parse(ptr::null(), 0, &raw mut out, &raw mut d) }, 261);
                assert_eq!(text(&d.field), "text");
                assert_eq!(out.to_bits(), <$t>::to_bits(42.0));
                failure!($t, $parse, (b"".as_ptr(), 0), Error::InvalidInput { name: "text", reason: concat!("invalid ", stringify!($t), " text") }, [&["text"][..]]);
                failure!($t, $parse, ([255_u8].as_ptr(), 1), Error::InvalidInput { name: "text", reason: "must be UTF-8" }, [&["text"][..]]);
                let oracle = [1.0_f64];
                let got: [$t; 1] = [1.0];
                let sentinel = RmVerifyUlpMaximum { value: 42.0, index: 99 };
                let mut maximum = sentinel;
                let expected = fault_of(&ricemath_verify::fractional::max_ulp_error(&oracle, got.get(..0).unwrap()).unwrap_err(), &[&["oracle"], &[], &["got"]]).detail();
                // SAFETY: the empty slice has a non-null valid pointer; outputs are disjoint.
                assert_eq!(unsafe { $max(oracle.as_ptr(), 1, got.as_ptr(), 0, &raw mut maximum, &raw mut d) }, 769);
                assert_eq!(d, expected);
                assert_eq!(maximum, sentinel);
                // SAFETY: both empty slices use non-null valid pointers.
                assert_eq!(unsafe { $max(oracle.as_ptr(), 0, got.as_ptr(), 0, &raw mut maximum, &raw mut d) }, 257);
                assert_eq!(text(&d.field), "oracle");
                assert_eq!(text(&d.reason), "must not be empty");
                assert_eq!(maximum, sentinel);
                // SAFETY: null inputs are rejected in signature order.
                assert_eq!(unsafe { $max(ptr::null(), 0, ptr::null(), 0, &raw mut maximum, &raw mut d) }, 261);
                assert_eq!(text(&d.field), "oracle");
                // SAFETY: the first input is valid; the second is checked before use.
                assert_eq!(unsafe { $max(oracle.as_ptr(), 1, ptr::null(), 0, &raw mut maximum, &raw mut d) }, 773);
                assert_eq!(text(&d.field), "got");
                assert_eq!(maximum, sentinel);
            }
        };
    }
    wrapper_tests!(
        wrappers_f64,
        errors_f64,
        f64,
        u64,
        rm_verify_class_match,
        rm_verify_abs_error,
        rm_verify_rel_error,
        rm_verify_ulp_distance,
        rm_verify_ulp_size,
        rm_verify_parse_f64,
        rm_verify_ulp_error,
        rm_verify_signed_ulp_error,
        rm_verify_max_ulp_error
    );
    wrapper_tests!(
        wrappers_f32,
        errors_f32,
        f32,
        u32,
        rm_verify_class_match_f32,
        rm_verify_abs_error_f32,
        rm_verify_rel_error_f32,
        rm_verify_ulp_distance_f32,
        rm_verify_ulp_size_f32,
        rm_verify_parse_f32,
        rm_verify_ulp_error_f32,
        rm_verify_signed_ulp_error_f32,
        rm_verify_max_ulp_error_f32
    );
    #[test]
    fn maximum_layout() {
        assert_eq!(size_of::<RmVerifyUlpMaximum>(), 16);
        assert_eq!(core::mem::offset_of!(RmVerifyUlpMaximum, value), 0);
        assert_eq!(core::mem::offset_of!(RmVerifyUlpMaximum, index), 8);
    }

    #[cfg(feature = "std")]
    mod part3 {
        use super::*;
        fn number<T: Float>(text: &str) -> T {
            T::from_bits_u64(u64::from_str_radix(text.strip_prefix("0x").unwrap(), 16).unwrap())
        }
        fn vector<T: Float>(text: &str) -> Vec<T> {
            if text == "-" {
                return Vec::new();
            }
            text.split(',').map(number).collect()
        }
        fn unescape(text: &str) -> String {
            let mut out = String::new();
            let mut chars = text.chars();
            while let Some(c) = chars.next() {
                out.push(if c == '\\' {
                    match chars.next().unwrap() {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        c => c,
                    }
                } else {
                    c
                });
            }
            out
        }
        fn tier<T: Float>(text: &str) -> RmVerifyTolerance<T> {
            let p: Vec<_> = text.split(':').collect();
            if p[0] == "ulps" {
                RmVerifyTolerance {
                    kind: 1,
                    abs: T::ZERO,
                    rel: T::ZERO,
                    ulps: p[1].parse().unwrap(),
                }
            } else {
                RmVerifyTolerance {
                    kind: 0,
                    abs: number(p[1]),
                    rel: number(p[2]),
                    ulps: 0,
                }
            }
        }
        unsafe extern "C" fn collect(
            ctx: *mut core::ffi::c_void,
            data: *const u8,
            len: usize,
        ) -> i32 {
            // SAFETY: tests pass a live String as the callback context.
            let out = unsafe { &mut *ctx.cast::<String>() };
            out.push_str(core::str::from_utf8(borrowed(data, len)).unwrap());
            0
        }
        unsafe extern "C" fn reject(_: *mut core::ffi::c_void, _: *const u8, _: usize) -> i32 {
            1
        }
        macro_rules! pair {
        ($a:ident,$b:ident,$f:ident,$e:expr,$initial:expr,$($op:tt)*) => { check!($f,($a.as_ptr(),$a.len(),$b.as_ptr(),$b.len()),$e,$initial,5,$($op)*); };
    }
        // Given any failing call, then the complete detail and all output bytes stay correct.
        macro_rules! rejected {
        ($f:ident, ($($a:expr),*), $initial:expr, $error:expr, $params:expr) => {{
            let initial = $initial; let mut out = initial; let mut detail = RmVerifyErrorDetail::default();
            let expected = fault_of(&$error, &$params).detail();
            // SAFETY: inputs and disjoint outputs are valid; error values are checked by the core.
            assert_eq!(unsafe { $f($($a,)* &raw mut out, &raw mut detail) }, expected.code);
            assert_eq!(detail, expected); assert_eq!(out, initial);
            // SAFETY: detail is optional; all other pointers are valid.
            assert_eq!(unsafe { $f($($a,)* &raw mut out, ptr::null_mut()) }, expected.code);
            assert_eq!(out, initial);
        }};
    }
        // Given fixture arguments, when either precision runs, then results, nulls and details match.
        #[rustfmt::skip]
    macro_rules! part3_tests {
        ($test:ident, $errors:ident, $t:ty, $table:ident, $file:ident, $check:ident, $first:ident, $abs:ident, $rel:ident, $growth:ident, $summary:ident, $markdown:ident, $l2:ident, $rl2:ident, $rmax:ident, $max:ident, $l1:ident, $rl1:ident, $distance:ident) => {
            #[test]
            fn $test() {
                let mut seen = [false; 16];
                let sources = [include_str!("../../tests/fixtures/exact.tsv"), include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/data/growth.tsv"), include_str!("../../tests/data/tolerance_min.tsv")];
                for line in sources.into_iter().flat_map(str::lines) {
                    let p: Vec<_> = line.split('\t').collect();
                    if p.len() < 5 || p[3] != "-" || ![stringify!($t), "-"].contains(&p[1]) { continue; }
                    let args = p[2];
                    match p[0] {
                        "parse_table" => {
                            let input = unescape(args); let t = ricemath_verify::table::parse_table(&input).unwrap();
                            check!($table, (input.as_ptr(), input.len()), RmVerifyTable { columns: t.column_count(), header: t.header_lines(), records: t.record_count() }, RmVerifyTable { columns: 0, header: 0, records: 0 }, 3, ); seen[0] = true;
                        }
                        "read_file" => {
                            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(args);
                            let input = path.to_str().unwrap(); let expected = ricemath_verify::table::read_file(&path).unwrap(); let mut buffer = vec![0; expected.len()];
                            check!($file, (input.as_ptr(), input.len(), buffer.as_mut_ptr(), buffer.len()), expected.len(), usize::MAX, 5, );
                            assert_eq!(buffer, expected.as_bytes());
                            if !expected.is_empty() { rejected!($file, (input.as_ptr(),input.len(),buffer.as_mut_ptr(),0), usize::MAX, invalid("capacity","buffer is too small"), [&[][..],&[][..],&[][..],&["capacity"][..]]); assert_eq!(buffer, expected.as_bytes()); } seen[1] = true;
                        }
                        "check" | "first_passing" => {
                            let mut parts: Vec<_> = args.split(',').collect(); let got: $t = number(parts.pop().unwrap()); let expected: $t = number(parts.pop().unwrap());
                            let tiers: Vec<_> = parts.into_iter().map(tier::<$t>).collect(); let core: Vec<_> = tiers.iter().map(|t| t.core("tiers").unwrap()).collect();
                            if p[0] == "check" {
                                check!($check, (tiers.as_ptr(), expected, got), i32::from(ricemath_verify::tolerance::check(&core[0], expected, got).unwrap()), -1, 4, ); seen[2] = true;
                            } else {
                                let result = ricemath_verify::tolerance::first_passing(&core, expected, got).unwrap();
                                check!($first, (tiers.as_ptr(), tiers.len(), expected, got), RmVerifyTier { value: result.unwrap_or(0), present: i32::from(result.is_some()) }, RmVerifyTier { value: 99, present: -1 }, 5, ); seen[3] = true;
                            }
                        }
                        "min_abs" | "min_rel" => {
                            let (a, b) = args.split_once(',').unwrap(); let (a,b): ($t,$t) = (number(a),number(b));
                            if p[0] == "min_abs" { check!($abs, (a,b), ricemath_verify::tolerance::min_abs(a,b).unwrap(), 42.0, 3, .to_bits()); seen[4] = true; }
                            else { check!($rel, (a,b), ricemath_verify::tolerance::min_rel(a,b).unwrap(), 42.0, 3, .to_bits()); seen[5] = true; }
                        }
                        "growth_fit" => {
                            let (a,b) = args.split_once('|').unwrap(); let (a,b) = (vector::<$t>(a), vector::<$t>(b)); let expected = ricemath_verify::score::growth_fit(&a,&b).unwrap();
                            check!($growth, (a.as_ptr(),a.len(),b.as_ptr(),b.len()), RmVerifyGrowth { exponent: expected.0, intercept: expected.1 }, RmVerifyGrowth { exponent: 42.0, intercept: 42.0 }, 5, .exponent.to_bits());
                            check!($growth, (a.as_ptr(),a.len(),b.as_ptr(),b.len()), RmVerifyGrowth { exponent: expected.0, intercept: expected.1 }, RmVerifyGrowth { exponent: 42.0, intercept: 42.0 }, 5, .intercept.to_bits()); seen[6] = true;
                        }
                        "write_summary" | "write_markdown" => {
                            let decoded = unescape(args); let args = decoded.as_str();
                            let (title,args) = if p[0] == "write_markdown" { args.split_once('|').unwrap() } else { ("",args) };
                            let parts: Vec<_> = args.split('|').collect(); let tiers: Vec<_> = parts[0].split(',').map(tier::<$t>).collect(); let axis: Vec<_> = parts[1].split(',').collect();
                            let cases: Vec<_> = parts[2].split(',').filter(|s| *s != "-").map(|c| { let p: Vec<_> = c.split(':').collect(); RmVerifyCase { index: p[0].parse().unwrap(), input: number::<f64>(p[1]), expected: number::<$t>(p[2]), got: number::<$t>(p[3]) } }).collect();
                            let score = RmVerifyScore { tiers: tiers.try_into().unwrap(), axis: i32::from(axis[0] == "log10"), lo: number(axis[1]), hi: number(axis[2]), cases: cases.as_ptr(), len: cases.len() };
                            let core = score_core(&raw const score).unwrap(); let mut expected = String::new(); let mut output = String::new(); let ctx = (&raw mut output).cast();
                            if p[0] == "write_summary" {
                                ricemath_verify::score::write_summary(&mut expected,&core).unwrap();
                                check!($summary, (Some(collect),ctx,&raw const score), expected.len(), usize::MAX, 4, ); seen[7] = true;
                            } else {
                                ricemath_verify::report::write_markdown(&mut expected,title,&core).unwrap();
                                check!($markdown, (Some(collect),ctx,title.as_ptr(),title.len(),&raw const score), expected.len(), usize::MAX, 6, ); seen[8] = true;
                            }
                            assert_eq!(expected, unescape(p[4])); assert_eq!(output, expected.repeat(2));
                        }
                        "l2_norm" => {
                            let x = vector::<$t>(args);
                            if let Ok(e) = ricemath_verify::vector::l1_norm(&x) { check!($l1, (x.as_ptr(),x.len()), e, 42.0, 3, .to_bits()); seen[13] = true; }
                            check!($l2, (x.as_ptr(),x.len()), ricemath_verify::vector::l2_norm(&x).unwrap(), 42.0, 3, .to_bits()); seen[9] = true;
                        }
                        "rel_l2_error" | "rel_max_error" | "max_abs_error" => {
                            let (a,b) = args.split_once('|').unwrap(); let (a,b) = (vector::<$t>(a),vector::<$t>(b));
                            if let Ok(e) = ricemath_verify::vector::rel_l2_error(&a,&b) { pair!(a,b,$rl2,e,42.0,.to_bits()); seen[10] = true; }
                            if let Ok(e) = ricemath_verify::vector::rel_max_error(&a,&b) { pair!(a,b,$rmax,e,42.0,.to_bits()); seen[11] = true; }
                            if let Ok(e) = ricemath_verify::vector::rel_l1_error(&a,&b) { pair!(a,b,$rl1,e,42.0,.to_bits()); seen[14] = true; }
                            let e = ricemath_verify::vector::max_abs_error(&a,&b).unwrap();
                            pair!(a,b,$max,RmVerifyAbsMaximum { value: e.0,index: e.1 },RmVerifyAbsMaximum { value: 42.0,index: 99 },.value.to_bits());
                            pair!(a,b,$max,RmVerifyAbsMaximum { value: e.0,index: e.1 },RmVerifyAbsMaximum { value: 42.0,index: 99 },.index); seen[12] = true;
                            let e = ricemath_verify::vector::max_ulp_distance(&a,&b).unwrap();
                            pair!(a,b,$distance,RmVerifyDistanceMaximum { value: e.0,index: e.1 },RmVerifyDistanceMaximum { value: 99,index: 99 },); seen[15] = true;
                        }
                        _ => {}
                    }
                }
                assert!(seen.into_iter().all(core::convert::identity));
            }
            #[test]
            fn $errors() {
                failure!($t, $abs, (<$t>::NAN,0.0), ricemath_verify::tolerance::min_abs(<$t>::NAN,0.0).unwrap_err(), [&["expected"][..],&["got"][..]]);
                rejected!($table, (b"".as_ptr(),0), RmVerifyTable { columns: 99,header: 99,records: 99 }, ricemath_verify::table::parse_table("").unwrap_err(), []);
                let t = RmVerifyTolerance { kind: 0, abs: -1.0, rel: 0.0, ulps: 0 };
                rejected!($check, (&raw const t,1.0,1.0), -1, ricemath_verify::tolerance::check(&Tolerance::<$t>::AbsRel { abs: -1.0,rel: 0.0 },1.0,1.0).unwrap_err(), [&["tolerance","abs","rel"][..]]);
                let x: [$t;1] = [1.0];
                rejected!($growth, (x.as_ptr(),0,x.as_ptr(),0), RmVerifyGrowth { exponent: 42.0,intercept: 42.0 }, ricemath_verify::score::growth_fit(&x[..0],&x[..0]).unwrap_err(), [&["sizes"][..]]);
                failure!($t, $l2, (x.as_ptr(),0), ricemath_verify::vector::l2_norm(&x[..0]).unwrap_err(), [&["x"][..]]);
                let mut out = 99_usize; let mut d = RmVerifyErrorDetail::default();
                let score = RmVerifyScore { tiers: [tier::<$t>("ulps:0");3], axis: 0,lo: 0.0,hi: 1.0,cases: core::ptr::NonNull::dangling().as_ptr(),len: 0 };
                // SAFETY: the descriptor and outputs are valid; rejecting callback does not use ctx.
                assert_eq!(unsafe { $summary(Some(reject),ptr::null_mut(),&raw const score,&raw mut out,&raw mut d) },4);
                assert_eq!(d, fault_of(&Error::Io { reason: "the writer failed" },&[]).detail()); assert_eq!(out,99);
                // SAFETY: title and descriptor are valid; optional detail is null.
                assert_eq!(unsafe { $markdown(Some(reject),ptr::null_mut(),b"title".as_ptr(),5,&raw const score,&raw mut out,ptr::null_mut()) },4); assert_eq!(out,99);
            }
        };
    }
        #[rustfmt::skip]
    part3_tests!(part3_f64, part3_errors_f64, f64, rm_verify_parse_table, rm_verify_read_file, rm_verify_check, rm_verify_first_passing, rm_verify_min_abs, rm_verify_min_rel, rm_verify_growth_fit, rm_verify_write_summary, rm_verify_write_markdown, rm_verify_l2_norm, rm_verify_rel_l2_error, rm_verify_rel_max_error, rm_verify_max_abs_error, rm_verify_l1_norm, rm_verify_rel_l1_error, rm_verify_max_ulp_distance);
        #[rustfmt::skip]
    part3_tests!(part3_f32, part3_errors_f32, f32, rm_verify_parse_table_f32, rm_verify_read_file_f32, rm_verify_check_f32, rm_verify_first_passing_f32, rm_verify_min_abs_f32, rm_verify_min_rel_f32, rm_verify_growth_fit_f32, rm_verify_write_summary_f32, rm_verify_write_markdown_f32, rm_verify_l2_norm_f32, rm_verify_rel_l2_error_f32, rm_verify_rel_max_error_f32, rm_verify_max_abs_error_f32, rm_verify_l1_norm_f32, rm_verify_rel_l1_error_f32, rm_verify_max_ulp_distance_f32);
        // Given core examples, when field/histogram exports run, then values and failures match.
        #[rustfmt::skip]
    macro_rules! field_histogram_tests {
        ($test:ident, $expect:ident, $list:ident, $xbin:ident, $error:ident, $repr:ident, $t:ty) => {
            #[test]
            fn $test() {
                use ricemath_verify::{field, histogram};
                let input = "InvalidInput:got";
                let expected = RmVerifyExpect::from(field::parse_expect(input).unwrap());
                check!($expect, (input.as_ptr(), input.len()), expected, expected, 3, );
                rejected!($expect, (b"bad".as_ptr(), 3), expected, field::parse_expect("bad").unwrap_err(), [&["text"][..]]);
                let axis = RmVerifyAxis { kind: 0, lo: 0.0, hi: 8.0 };
                let expected = RmVerifyXBin::from(histogram::x_bin(&Axis::Linear { lo: 0.0, hi: 8.0 }, 4, 5.0).unwrap());
                check!($xbin, (&raw const axis, 4, 5.0), expected, expected, 4, );
                rejected!($xbin, (&raw const axis, 0, 5.0), expected, histogram::x_bin(&Axis::Linear { lo: 0.0, hi: 8.0 }, 0, 5.0).unwrap_err(), [&["axis", "lo", "hi"][..], &["bins"][..]]);
                check!($error, (8, 4, 1), histogram::error_bin(8, Some(4)).unwrap(), 99, 4, );
                check!($error, (8, u64::MAX, 0), histogram::error_bin(8, None).unwrap(), 99, 4, );
                rejected!($error, (0, 4, 1), 99_usize, histogram::error_bin(0, Some(4)).unwrap_err(), [&["bins"][..]]);
                let mut items = [RmVerifyText::from(""); 2];
                check!($list, (b"a,b".as_ptr(), 3, 44, items.as_mut_ptr(), 2), 2_usize, 99, 6, );
                for (item, expected) in items.iter().zip([b"a", b"b"]) { assert_eq!(borrowed(item.data, item.len), expected); }
                let before = items;
                check!($list, (b"-".as_ptr(), 1, 59, items.as_mut_ptr(), 0), 0_usize, 99, 6, );
                rejected!($list, (b"a,b".as_ptr(), 3, 124, items.as_mut_ptr(), 2), 99_usize, field::list("a,b", '|').unwrap_err(), [&["text"][..], &[][..], &["separator"][..]]);
                rejected!($list, (b"a,,b".as_ptr(), 4, 44, items.as_mut_ptr(), 2), 99_usize, field::list("a,,b", ',').unwrap_err(), [&["text"][..]]);
                assert_eq!(items, before);
                rejected!($list, (b"a,b".as_ptr(), 3, 44, items.as_mut_ptr(), 1), 99_usize, invalid("capacity", "buffer is too small"), [&[][..], &[][..], &[][..], &[][..], &["capacity"][..]]);
                assert_eq!(items, before);
                let mut actual = String::new();
                let mut expected = String::new();
                <$t as ReprFloat>::repr(&mut expected, -0.0).unwrap();
                check!($repr, (Some(collect), (&raw mut actual).cast(), -0.0), expected.len(), 99, 4, );
                assert_eq!(actual, expected.repeat(2));
                rejected!($repr, (Some(reject), ptr::null_mut(), 1.0), 99_usize, Error::Io { reason: "the writer failed" }, []);
            }
        };
    }
        #[rustfmt::skip]
    field_histogram_tests!(field_histogram_f64, rm_verify_parse_expect, rm_verify_list, rm_verify_x_bin, rm_verify_error_bin, rm_verify_write_repr_f64, f64);
        #[rustfmt::skip]
    field_histogram_tests!(field_histogram_f32, rm_verify_parse_expect_f32, rm_verify_list_f32, rm_verify_x_bin_f32, rm_verify_error_bin_f32, rm_verify_write_repr_f32, f32);
    }
    // Given C mirrors, when inspected, then every field has its documented ABI offset.
    macro_rules! layout {
        ($test:ident, $t:ty, $size:expr, $($field:ident:$offset:expr),*) => {
            #[test] fn $test() {
                assert_eq!(size_of::<$t>(), $size);
                $(assert_eq!(core::mem::offset_of!($t,$field),$offset);)*
            }
        };
    }
    layout!(axis_layout,RmVerifyAxis,24,kind:0,lo:8,hi:16);
    layout!(xbin_layout,RmVerifyXBin,16,kind:0,index:8);
    layout!(text_layout,RmVerifyText,16,data:0,len:8);
    layout!(expect_layout,RmVerifyExpect,32,kind:0,name:8,line:24);
    layout!(table_layout,RmVerifyTable,24,columns:0,header:8,records:16);
    layout!(tier_layout,RmVerifyTier,16,value:0,present:8);
    layout!(growth_f64_layout,RmVerifyGrowth<f64>,16,exponent:0,intercept:8);
    layout!(growth_f32_layout,RmVerifyGrowth<f32>,8,exponent:0,intercept:4);
    layout!(abs_f64_layout,RmVerifyAbsMaximum<f64>,16,value:0,index:8);
    layout!(abs_f32_layout,RmVerifyAbsMaximum<f32>,16,value:0,index:8);
    layout!(distance_layout,RmVerifyDistanceMaximum,16,value:0,index:8);
    layout!(tolerance_f64_layout,RmVerifyTolerance<f64>,32,kind:0,abs:8,rel:16,ulps:24);
    layout!(tolerance_f32_layout,RmVerifyTolerance<f32>,24,kind:0,abs:4,rel:8,ulps:16);
    layout!(case_f64_layout,RmVerifyCase<f64>,32,index:0,input:8,expected:16,got:24);
    layout!(case_f32_layout,RmVerifyCase<f32>,24,index:0,input:8,expected:16,got:20);
    layout!(score_f64_layout,RmVerifyScore<f64>,136,tiers:0,axis:96,lo:104,hi:112,cases:120,len:128);
    layout!(score_f32_layout,RmVerifyScore<f32>,112,tiers:0,axis:72,lo:80,hi:88,cases:96,len:104);
}
