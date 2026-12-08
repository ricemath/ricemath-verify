//! Checks every class tag of `rm_verify_class` and `rm_verify_class_f32`
//! against the core class, and pins the fact that makes the deletion of the
//! `Class::PosNormal` arm equivalent: the fallback code is also 7.
use std::ffi::CStr;

use ricemath_verify::metric::Class;
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

// Given the fallback constant, when a C caller reads its kind and kind name,
// then the code is 7, the kind (`code & 255`) is 7 and the name is `unknown_error`.
#[test]
fn fallback_code_is_the_positive_normal_tag() {
    assert_eq!(capi::RM_VERIFY_UNKNOWN_ERROR, 7);
    assert_eq!(capi::RM_VERIFY_UNKNOWN_ERROR & 255, 7);
    assert_eq!(capi::rm_verify_error_kind(capi::RM_VERIFY_UNKNOWN_ERROR), 7);
    // SAFETY: the export returns a pointer to a static nul-terminated string.
    let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(7)) };
    assert_eq!(name.to_bytes(), b"unknown_error");
}

macro_rules! all_classes_test {
    ($name:ident, $float:ty, $export:ident) => {
        // Given one value of each of the nine classes, when C classifies it, then
        // the return code is 0, the detail stays zero and the tag is the index of
        // the core class in core Class order.
        #[test]
        fn $name() {
            let cases: [($float, Class, i32); 9] = [
                (<$float>::NAN, Class::Nan, 0),
                (<$float>::NEG_INFINITY, Class::NegInfinite, 1),
                (-1.0, Class::NegNormal, 2),
                (-<$float>::from_bits(1), Class::NegSubnormal, 3),
                (-0.0, Class::NegZero, 4),
                (0.0, Class::PosZero, 5),
                (<$float>::from_bits(1), Class::PosSubnormal, 6),
                (<$float>::MIN_POSITIVE, Class::PosNormal, 7),
                (<$float>::INFINITY, Class::PosInfinite, 8),
            ];
            for (input, class, tag) in cases {
                assert_eq!(ricemath_verify::class(input), class, "input {input:?}");
                let mut output = -1;
                let mut detail = RmVerifyErrorDetail::default();
                // SAFETY: output and detail are live, aligned, writable and disjoint.
                let code = unsafe { capi::$export(input, &raw mut output, &raw mut detail) };
                assert_eq!(code, 0, "input {input:?}");
                assert_eq!(output, tag, "input {input:?}");
                assert_eq!(detail, RmVerifyErrorDetail::default());
            }
        }
    };
}
all_classes_test!(all_class_tags_f64, f64, rm_verify_class);
all_classes_test!(all_class_tags_f32, f32, rm_verify_class_f32);
