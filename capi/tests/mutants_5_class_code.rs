//! Class tags observed through the C exports, independently of their private mapper.
use core::{ffi::CStr, ptr};
use ricemath_verify::metric::{Class, class};
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

fn dirty_detail() -> RmVerifyErrorDetail {
    RmVerifyErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: -1.0,
        found_value: -1.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

macro_rules! class_contract {
    ($test:ident, $float:ty, $export:ident) => {
        // Given all classes and normal boundaries, when classified, then C tags agree with the core.
        #[test]
        fn $test() {
            let cases = [
                (<$float>::NAN, Class::Nan, 0),
                (-<$float>::NAN, Class::Nan, 0),
                (<$float>::NEG_INFINITY, Class::NegInfinite, 1),
                (-<$float>::MAX, Class::NegNormal, 2),
                (-<$float>::MIN_POSITIVE, Class::NegNormal, 2),
                (
                    -<$float>::from_bits(<$float>::MIN_POSITIVE.to_bits() - 1),
                    Class::NegSubnormal,
                    3,
                ),
                (-<$float>::from_bits(1), Class::NegSubnormal, 3),
                (-0.0, Class::NegZero, 4),
                (0.0, Class::PosZero, 5),
                (<$float>::from_bits(1), Class::PosSubnormal, 6),
                (
                    <$float>::from_bits(<$float>::MIN_POSITIVE.to_bits() - 1),
                    Class::PosSubnormal,
                    6,
                ),
                (<$float>::MIN_POSITIVE, Class::PosNormal, 7),
                (1.0, Class::PosNormal, 7),
                (<$float>::MAX, Class::PosNormal, 7),
                (<$float>::INFINITY, Class::PosInfinite, 8),
            ];
            for (input, expected, tag) in cases {
                assert_eq!(class(input), expected);
                let mut out = -1;
                let mut detail = dirty_detail();
                // SAFETY: output and detail are writable, aligned and disjoint.
                let code = unsafe { capi::$export(input, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(capi::rm_verify_error_kind(code), 0);
                // SAFETY: the helper returns a static nul-terminated string.
                let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(code)) };
                assert_eq!(name.to_bytes_with_nul(), b"ok\0");
                assert_eq!(out, tag, "core class: {expected:?}");
                assert_eq!(detail, RmVerifyErrorDetail::default());
                // SAFETY: out is writable and a null detail is permitted.
                let code = unsafe { capi::$export(input, &raw mut out, ptr::null_mut()) };
                assert_eq!((code, out), (0, tag));
            }
        }
    };
}
class_contract!(class_tags_f64, f64, rm_verify_class);
class_contract!(class_tags_f32, f32, rm_verify_class_f32);

// Given a positive normal and a null output, when classified, then the exact pointer fault is returned.
#[test]
fn positive_normal_null_output() {
    let mut detail = dirty_detail();
    for single_precision in [false, true] {
        let code = if single_precision {
            // SAFETY: the null output is checked before use; detail is valid and writable.
            unsafe {
                capi::rm_verify_class_f32(f32::MIN_POSITIVE, ptr::null_mut(), &raw mut detail)
            }
        } else {
            // SAFETY: the null output is checked before use; detail is valid and writable.
            unsafe {
                capi::rm_verify_class(f64::MIN_POSITIVE, ptr::null_mut(), &raw mut detail)
            }
        };
        assert_eq!(code, 517);
        assert_eq!(code & 255, 5);
        assert_eq!(capi::rm_verify_error_kind(code), 5);
        // SAFETY: the helper returns a static nul-terminated string.
        let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(code)) };
        assert_eq!(name.to_bytes_with_nul(), b"null_pointer\0");
        let mut expected = RmVerifyErrorDetail {
            code: 517,
            ..RmVerifyErrorDetail::default()
        };
        for (dest, byte) in expected.field.iter_mut().zip(b"out") {
            *dest = core::ffi::c_char::from_ne_bytes([*byte]);
        }
        for (dest, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
            *dest = core::ffi::c_char::from_ne_bytes([*byte]);
        }
        assert_eq!(detail, expected);
    }
}
