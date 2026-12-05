//! Positive-normal classification succeeds with optional caller-owned error details.

use core::{ffi::CStr, ptr};
use ricemath_verify::metric::Class;
use ricemath_verify_capi as c;

macro_rules! optional_detail {
    ($test:ident, $float:ty, $export:ident) => {
        // Given positive normals at bounds and near one, when C details are optional,
        // then both calls return the core class tag and success, clearing supplied details.
        #[test]
        fn $test() {
            let one: $float = 1.0;
            for x in [
                <$float>::MIN_POSITIVE,
                <$float>::from_bits(one.to_bits() - 1),
                one,
                <$float>::from_bits(one.to_bits() + 1),
                <$float>::MAX,
            ] {
                assert_eq!(ricemath_verify::class(x), Class::PosNormal);
                let mut with_detail = -1;
                let mut without_detail = -1;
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
                // SAFETY: output and detail are aligned, writable, and disjoint.
                let code = unsafe { c::$export(x, &raw mut with_detail, &raw mut detail) };
                let optional_code = {
                    // SAFETY: output is writable and aligned; null detail is permitted.
                    unsafe { c::$export(x, &raw mut without_detail, ptr::null_mut()) }
                };
                assert_eq!((with_detail, without_detail), (7, 7));
                assert_eq!((code, optional_code), (0, 0));
                assert_eq!(c::rm_verify_error_kind(code), 0);
                assert_eq!(c::rm_verify_error_kind(optional_code), 0);
                // SAFETY: the helper returns a static, zero-terminated string.
                let name = unsafe { CStr::from_ptr(c::rm_verify_error_kind_name(code)) };
                assert_eq!(name.to_bytes_with_nul(), b"ok\0");
                assert_eq!(detail, c::RmVerifyErrorDetail::default());
                assert_eq!(detail.expected_value.to_bits(), 0);
                assert_eq!(detail.found_value.to_bits(), 0);
            }
        }
    };
}

optional_detail!(
    positive_normals_f64_with_optional_detail,
    f64,
    rm_verify_class
);
optional_detail!(
    positive_normals_f32_with_optional_detail,
    f32,
    rm_verify_class_f32
);
