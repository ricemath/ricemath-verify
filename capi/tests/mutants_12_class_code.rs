//! Checks the positive normal tag of `rm_verify_class` and
//! `rm_verify_class_f32` at both bounds of the positive normal range, and pins
//! the fact that makes the deletion of the `Class::PosNormal` arm equivalent:
//! the fallback code `RM_VERIFY_UNKNOWN_ERROR` is also 7.
use std::ffi::CStr;

use ricemath_verify::metric::Class;
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

// Given the fallback constant of `class_code`, when a C caller reads it, then
// the code is 7, the kind (`code & 255`) is 7 and the kind name is
// `unknown_error`; the code equals the positive normal tag.
#[test]
fn fallback_constant_equals_positive_normal_tag() {
    let code = capi::RM_VERIFY_UNKNOWN_ERROR;
    assert_eq!(code, 7);
    assert_eq!(code & 255, 7);
    assert_eq!(capi::rm_verify_error_kind(code), 7);
    // SAFETY: the export returns a pointer to a static nul-terminated string.
    let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(code)) };
    assert_eq!(name.to_bytes(), b"unknown_error");
}

macro_rules! positive_normal_test {
    ($name:ident, $float:ty, $export:ident) => {
        // Given a value exactly at each bound of the positive normal range and
        // inside it, when C classifies it, then the core class is PosNormal,
        // the return code is 0, the tag is 7 and the detail stays zero.
        #[test]
        fn $name() {
            let inputs: [$float; 5] = [
                <$float>::MIN_POSITIVE,
                <$float>::from_bits(<$float>::MIN_POSITIVE.to_bits() + 1),
                1.0,
                <$float>::from_bits(<$float>::MAX.to_bits() - 1),
                <$float>::MAX,
            ];
            for input in inputs {
                assert_eq!(
                    ricemath_verify::class(input),
                    Class::PosNormal,
                    "input {input:?}"
                );
                let mut output = -1;
                let mut detail = RmVerifyErrorDetail::default();
                // SAFETY: output and detail are live, aligned, writable and disjoint.
                let code = unsafe { capi::$export(input, &raw mut output, &raw mut detail) };
                assert_eq!(code, 0, "input {input:?}");
                assert_eq!(output, 7, "input {input:?}");
                assert_eq!(detail, RmVerifyErrorDetail::default(), "input {input:?}");
            }
            // The values just outside the range get other tags.
            let below = <$float>::from_bits(<$float>::MIN_POSITIVE.to_bits() - 1);
            let above = <$float>::INFINITY;
            for (input, class, tag) in [
                (below, Class::PosSubnormal, 6),
                (above, Class::PosInfinite, 8),
            ] {
                assert_eq!(ricemath_verify::class(input), class, "input {input:?}");
                let mut output = -1;
                // SAFETY: output is live, aligned and writable; detail may be null.
                let code = unsafe { capi::$export(input, &raw mut output, core::ptr::null_mut()) };
                assert_eq!(code, 0, "input {input:?}");
                assert_eq!(output, tag, "input {input:?}");
            }
        }
    };
}
positive_normal_test!(positive_normal_bounds_f64, f64, rm_verify_class);
positive_normal_test!(positive_normal_bounds_f32, f32, rm_verify_class_f32);
