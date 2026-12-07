//! Pins the fact that makes the `Class::PosNormal` arm deletion equivalent, and
//! checks that positive and negative normals give distinct class tags.
use std::ffi::CStr;

use ricemath_verify::metric::Class;
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

// Given the class tag table, when the fallback constant is read, then it equals
// the positive-normal tag 7, and its kind name is `unknown_error`.
#[test]
fn fallback_code_equals_positive_normal_tag() {
    assert_eq!(capi::RM_VERIFY_UNKNOWN_ERROR, 7);
    assert_eq!(capi::rm_verify_error_kind(capi::RM_VERIFY_UNKNOWN_ERROR), 7);
    // SAFETY: the export returns a pointer to a static nul-terminated string.
    let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(7)) };
    assert_eq!(name.to_bytes(), b"unknown_error");
}

macro_rules! sign_test {
    ($name:ident, $float:ty, $export:ident) => {
        // Given normal values of both signs, when C classifies them, then the tags
        // match the core class (7 for positive, 2 for negative) with success code 0.
        #[test]
        fn $name() {
            let values: [$float; 4] = [<$float>::MIN_POSITIVE, 0.5, 3.0, <$float>::MAX];
            for magnitude in values {
                for (input, expected, tag) in [
                    (magnitude, Class::PosNormal, 7),
                    (-magnitude, Class::NegNormal, 2),
                ] {
                    assert_eq!(ricemath_verify::class(input), expected);
                    let mut output = -1;
                    let mut detail = RmVerifyErrorDetail::default();
                    // SAFETY: output and detail are live, aligned, writable and disjoint.
                    let code = unsafe { capi::$export(input, &raw mut output, &raw mut detail) };
                    assert_eq!(code, 0);
                    assert_eq!(output, tag, "input {input:?}");
                    assert_eq!(detail, RmVerifyErrorDetail::default());
                }
            }
        }
    };
}
sign_test!(normal_signs_f64, f64, rm_verify_class);
sign_test!(normal_signs_f32, f32, rm_verify_class_f32);
