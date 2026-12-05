//! Positive-normal class tags across every finite normal exponent in both C exports.

use core::ffi::CStr;
use ricemath_verify::metric::Class;
use ricemath_verify_capi as capi;

macro_rules! normal_exponents {
    ($test:ident, $float:ty, $bits:ty, $fraction:expr, $max_exponent:expr, $export:ident) => {
        // Given both mantissa bounds of every positive normal exponent, when the C export
        // classifies them, then its tag agrees with the core and success clears all details.
        #[test]
        fn $test() {
            for exponent in 1..$max_exponent {
                let lower: $bits = exponent << $fraction;
                let upper: $bits = ((exponent + 1) << $fraction) - 1;
                for bits in [lower, upper] {
                    let input = <$float>::from_bits(bits);
                    assert_eq!(ricemath_verify::class(input), Class::PosNormal);
                    let mut output = -1;
                    let mut detail = capi::RmVerifyErrorDetail {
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
                    // SAFETY: output and detail are aligned, writable, and disjoint.
                    let code = unsafe { capi::$export(input, &raw mut output, &raw mut detail) };
                    assert_eq!(output, 7, "input bits: {bits:x}");
                    assert_eq!(code, 0);
                    assert_eq!(code & 255, 0);
                    assert_eq!(capi::rm_verify_error_kind(code), 0);
                    // SAFETY: the helper returns a static nul-terminated string.
                    let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(code)) };
                    assert_eq!(name.to_bytes_with_nul(), b"ok\0");
                    assert_eq!(detail, capi::RmVerifyErrorDetail::default());
                    assert_eq!(detail.expected_value.to_bits(), 0);
                    assert_eq!(detail.found_value.to_bits(), 0);
                }
            }
        }
    };
}

normal_exponents!(
    positive_normal_exponents_f64,
    f64,
    u64,
    52,
    2047,
    rm_verify_class
);
normal_exponents!(
    positive_normal_exponents_f32,
    f32,
    u32,
    23,
    255,
    rm_verify_class_f32
);
