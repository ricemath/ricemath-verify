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
}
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
