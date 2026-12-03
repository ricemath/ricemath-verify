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
    reason: Error,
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
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_VERIFY_INVALID_INPUT, Some(*name)),
        Error::NoValue { .. } => (RM_VERIFY_NO_VALUE, None),
        Error::Format { .. } => (RM_VERIFY_FORMAT, None),
        Error::Io { .. } => (RM_VERIFY_IO, None),
        _ => (RM_VERIFY_UNKNOWN_ERROR, None),
    };
    positioned(
        kind,
        name.and_then(|n| params.iter().position(|aliases| aliases.contains(&n))),
    )
}
/// Preserves a core error's field, reason and numeric information.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    Fault {
        code: error_code(e, params),
        field: if let Error::InvalidInput { name, .. } = e {
            name
        } else {
            ""
        },
        reason: *e,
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
        let reason = match &self.reason {
            Error::InvalidInput { reason, .. }
            | Error::NoValue { reason }
            | Error::Io { reason } => *reason,
            Error::Format { line, reason } => {
                d.index = u64::try_from(*line).unwrap_or(u64::MAX);
                d.set = RM_VERIFY_DETAIL_INDEX;
                reason
            }
            _ => "unknown error",
        };
        d.reason = copy_text(reason);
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
            reason: Error::InvalidInput {
                name,
                reason: "the pointer is null",
            },
        });
    }
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_VERIFY_PANIC,
            field: "",
            reason: Error::NoValue {
                reason: "the library had an internal error",
            },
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
macro_rules! abi {
    (float, $float:ty) => { $float }; (out_i32, $float:ty) => { *mut i32 };
}
macro_rules! null {
    ($p:ident, float) => {
        false
    };
    ($p:ident, out_i32) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($p:ident, $kind:ident) => {
        &[stringify!($p)]
    };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Non-null pointers must be aligned, writable and valid for their types.
        /// Output and detail objects must be disjoint. Detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64($($p: abi!($kind, f64)),*, detail: *mut RmVerifyErrorDetail) -> i32 {
            finish(run(&[$((null!($p, $kind), stringify!($p))),*], &[$(names!($p, $kind)),*], || ($body)($($p),*)), detail)
        }
        #[doc = $doc]
        /// # Safety
        /// Non-null pointers must be aligned, writable and valid for their types.
        /// Output and detail objects must be disjoint. Detail may be null.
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
        Class::PosNormal => 7,
        Class::PosInfinite => 8,
        _ => RM_VERIFY_UNKNOWN_ERROR,
    }
}
export!("Classifies x; output is a dimensionless tag 0..8 in core Class order.", rm_verify_class, rm_verify_class_f32, (x: float, out: out_i32), |x, out| put(out, Ok(class_code(ricemath_verify::class(x)))));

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
const fn version_bytes() -> [u8; ricemath_verify::VERSION.len() + 1] {
    let mut bytes = [0; ricemath_verify::VERSION.len() + 1];
    let mut src = ricemath_verify::VERSION.as_bytes();
    let mut dest: &mut [u8] = &mut bytes;
    while let (Some((byte, rest)), Some((slot, tail))) = (src.split_first(), dest.split_first_mut())
    {
        *slot = *byte;
        src = rest;
        dest = tail;
    }
    bytes
}
static VERSION: [u8; ricemath_verify::VERSION.len() + 1] = version_bytes();
/// Returns the core version as a static terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmVerifyErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmVerifyErrorDetail, code),
                offset_of!(RmVerifyErrorDetail, set),
                offset_of!(RmVerifyErrorDetail, expected),
                offset_of!(RmVerifyErrorDetail, found),
                offset_of!(RmVerifyErrorDetail, index),
                offset_of!(RmVerifyErrorDetail, expected_value),
                offset_of!(RmVerifyErrorDetail, found_value),
                offset_of!(RmVerifyErrorDetail, field),
                offset_of!(RmVerifyErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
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
                    let mut detail = RmVerifyErrorDetail::default();
                    detail.code = 99;
                    // SAFETY: both output objects are valid and disjoint.
                    assert_eq!(unsafe { $func(x, &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(out, class_code(ricemath_verify::class(x)));
                    assert_eq!(detail, RmVerifyErrorDetail::default());
                    // SAFETY: a null detail is permitted; out is valid.
                    assert_eq!(unsafe { $func(x, &raw mut out, ptr::null_mut()) }, 0);
                    // SAFETY: null output pointers are checked before use.
                    assert_eq!(unsafe { $func(x, ptr::null_mut(), &raw mut detail) }, 517);
                    assert_eq!(detail.code, 517);
                    assert_eq!(text(&detail.field), "out");
                    assert_eq!(text(&detail.reason), "the pointer is null");
                    // SAFETY: null pointers are checked or optional.
                    assert_eq!(unsafe { $func(x, ptr::null_mut(), ptr::null_mut()) }, 517);
                    count += 1;
                }
                assert_eq!(count, 68);
            }
        };
    }
    fn text(chars: &[c_char]) -> &str {
        let end = chars.iter().position(|&c| c == 0).unwrap();
        // SAFETY: c_char has byte alignment and the slice has end initialized bytes.
        let bytes = unsafe { core::slice::from_raw_parts(chars.as_ptr().cast::<u8>(), end) };
        core::str::from_utf8(bytes).unwrap()
    }
    precision_test!(class_f64, f64, u64, rm_verify_class);
    precision_test!(class_f32, f32, u32, rm_verify_class_f32);
    #[test]
    fn errors_and_write_order() {
        let mut out = 42;
        let mut detail = RmVerifyErrorDetail::default();
        let result = run(&[(false, "out")], &[&["expected"], &["got"]], || {
            ricemath_verify::abs_error(f64::NAN, 0.0).map(|v| {
                out = v.to_bits();
            })
        });
        assert_eq!(finish(result, &raw mut detail), 257);
        assert_eq!(out, 42);
        assert_eq!(text(&detail.field), "expected");
        assert_eq!(text(&detail.reason), "must be finite");
        let result = run(&[(true, "a"), (true, "b")], &[], || -> Result<(), Error> {
            panic!("must not run")
        });
        assert_eq!(finish(result, &raw mut detail), 261);
        assert_eq!(text(&detail.field), "a");
    }
    #[test]
    fn fixed_functions_and_details() {
        for (kind, name) in [
            "ok",
            "invalid_input",
            "no_value",
            "format",
            "io",
            "null_pointer",
            "panic",
            "unknown_error",
        ]
        .iter()
        .enumerate()
        {
            let code = i32::try_from(kind).unwrap() + 512;
            assert_eq!(rm_verify_error_kind(code), i32::try_from(kind).unwrap());
            // SAFETY: the fixed function returns a static terminated string.
            assert_eq!(
                // SAFETY: the kind name is a static terminated string.
                unsafe { CStr::from_ptr(rm_verify_error_kind_name(code)) }
                    .to_str()
                    .unwrap(),
                *name
            );
        }
        // SAFETY: the version is a static terminated string.
        assert_eq!(
            // SAFETY: the version is a static terminated string.
            unsafe { CStr::from_ptr(rm_verify_version()) }
                .to_str()
                .unwrap(),
            ricemath_verify::VERSION
        );
        let fault = fault_of(
            &Error::Format {
                line: 12,
                reason: "bad row",
            },
            &[],
        )
        .detail();
        assert_eq!(
            (fault.code, fault.set, fault.index),
            (3, RM_VERIFY_DETAIL_INDEX, 12)
        );
        for error in [
            Error::NoValue { reason: "overflow" },
            Error::Io {
                reason: "read failed",
            },
        ] {
            assert_eq!(fault_of(&error, &[]).detail().code, error_code(&error, &[]));
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_and_utf8() {
        let mut detail = RmVerifyErrorDetail::default();
        let result = run(&[], &[], || -> Result<(), Error> { panic!("test panic") });
        assert_eq!(finish(result, &raw mut detail), RM_VERIFY_PANIC);
        assert_eq!(text(&detail.reason), "the library had an internal error");
        let fault = fault_of(
            &Error::InvalidInput {
                name: "éééééééééééééééé",
                reason: "bad",
            },
            &[],
        )
        .detail();
        assert_eq!(text(&fault.field).len(), 30);
        assert_eq!(fault.field.last(), Some(&0));
    }
}
