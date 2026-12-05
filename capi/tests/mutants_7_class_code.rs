//! Observes class tags independently of the private C tag conversion.
use core::ffi::CStr;
use ricemath_verify::metric::{Class, class};
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

fn dirty_detail() -> RmVerifyErrorDetail {
    RmVerifyErrorDetail {
        code: 99,
        set: u32::MAX,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: 4.0,
        found_value: 5.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

macro_rules! class_test {
    ($name:ident, $float:ty, $export:ident) => {
        // Given all classes and their boundaries, when C classifies them, then tags match the core class and the ABI.
        #[test]
        fn $name() {
            let cases = [
                (<$float>::NAN, Class::Nan, 0),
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
            for (input, expected_class, expected_tag) in cases {
                assert_eq!(class(input), expected_class);
                let mut out = -1;
                let mut detail = dirty_detail();
                // SAFETY: output and detail are valid, aligned, writable and disjoint.
                let code = unsafe { capi::$export(input, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out, expected_tag, "core class: {expected_class:?}");
                assert_eq!(detail, RmVerifyErrorDetail::default());
            }
        }
    };
}
class_test!(class_tags_f64, f64, rm_verify_class);
class_test!(class_tags_f32, f32, rm_verify_class_f32);

// Given each kind with packed parameter bits, when the helpers run, then both the exact kind and name are preserved.
#[test]
fn packed_error_kinds_and_names() {
    let names: [&[u8]; 8] = [
        b"ok",
        b"invalid_input",
        b"no_value",
        b"format",
        b"io",
        b"null_pointer",
        b"panic",
        b"unknown_error",
    ];
    for (kind, name) in (0..8).zip(names) {
        for position_bits in [0, 256, 512, 0x7f_ff_ff_00] {
            let code = position_bits | kind;
            assert_eq!(capi::rm_verify_error_kind(code), kind);
            // SAFETY: the exported helper returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name);
        }
    }
}
