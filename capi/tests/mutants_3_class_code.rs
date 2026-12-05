//! Positive-normal tags remain successful classifications despite the error-kind value collision.

use core::ffi::CStr;
use ricemath_verify::metric::Class;
use ricemath_verify_capi as c;

macro_rules! normal_exponents {
    ($test:ident, $float:ty, $bits:ty, $fraction_bits:literal, $limit:literal, $export:ident) => {
        // Given every normal exponent and endpoint significands, when classified through C,
        // then the tag matches the core positive-normal class and the status remains success.
        #[test]
        fn $test() {
            for exponent in 1..$limit {
                for fraction in [0, (1 << $fraction_bits) - 1] {
                    let bits: $bits = (exponent << $fraction_bits) | fraction;
                    let x = <$float>::from_bits(bits);
                    assert_eq!(ricemath_verify::class(x), Class::PosNormal);
                    let mut tag = -1;
                    let mut detail = c::RmVerifyErrorDetail {
                        code: -1,
                        set: u32::MAX,
                        expected: u64::MAX,
                        found: u64::MAX,
                        index: u64::MAX,
                        expected_value: -1.0,
                        found_value: -1.0,
                        field: [1; 32],
                        reason: [1; 128],
                    };
                    // SAFETY: both output objects are valid, aligned, writable, and disjoint.
                    let code = unsafe { c::$export(x, &raw mut tag, &raw mut detail) };
                    assert_eq!(tag, 7);
                    assert_eq!(code, 0);
                    assert_eq!(c::rm_verify_error_kind(code), 0);
                    // SAFETY: the helper returns a static zero-terminated string.
                    let name = unsafe { CStr::from_ptr(c::rm_verify_error_kind_name(code)) };
                    assert_eq!(name.to_bytes_with_nul(), b"ok\0");
                    assert_eq!(detail, c::RmVerifyErrorDetail::default());
                    assert_eq!(detail.expected_value.to_bits(), 0);
                    assert_eq!(detail.found_value.to_bits(), 0);
                }
            }
        }
    };
}

normal_exponents!(
    f64_positive_normal_exponents_are_successful,
    f64,
    u64,
    52,
    2047,
    rm_verify_class
);
normal_exponents!(
    f32_positive_normal_exponents_are_successful,
    f32,
    u32,
    23,
    255,
    rm_verify_class_f32
);
