//! The positive-normal output tag is independent of the operation's success code.
use ricemath_verify::metric::Class;
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

macro_rules! normal_boundary_test {
    ($name:ident, $float:ty, $export:ident) => {
        // Given adjacent normal-boundary values, when C classifies them, then tags match the core.
        #[test]
        fn $name() {
            let boundary = <$float>::MIN_POSITIVE.to_bits();
            let cases = [
                (<$float>::from_bits(boundary - 1), Class::PosSubnormal, 6),
                (<$float>::MIN_POSITIVE, Class::PosNormal, 7),
                (<$float>::from_bits(boundary + 1), Class::PosNormal, 7),
                (1.0, Class::PosNormal, 7),
                (<$float>::MAX, Class::PosNormal, 7),
                (<$float>::INFINITY, Class::PosInfinite, 8),
            ];
            for (input, expected, tag) in cases {
                assert_eq!(ricemath_verify::class(input), expected);
                let mut output = -1;
                let mut detail = RmVerifyErrorDetail {
                    code: -1,
                    set: u32::MAX,
                    expected: u64::MAX,
                    found: u64::MAX,
                    index: u64::MAX,
                    expected_value: 1.0,
                    found_value: 2.0,
                    field: [1; 32],
                    reason: [1; 128],
                };
                // SAFETY: output and detail are live, aligned, writable and disjoint.
                let code = unsafe { capi::$export(input, &raw mut output, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(output, tag, "core class: {expected:?}");
                assert_eq!(detail, RmVerifyErrorDetail::default());
            }
        }
    };
}
normal_boundary_test!(normal_boundaries_f64, f64, rm_verify_class);
normal_boundary_test!(normal_boundaries_f32, f32, rm_verify_class_f32);
