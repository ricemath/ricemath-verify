//! Checks the positive-normal class tag through both exported C functions.
use core::{ffi::CStr, ptr};
use ricemath_verify::metric::{Class, class};
use ricemath_verify_capi::{self as capi, RmVerifyErrorDetail};

macro_rules! positive_normal_test {
    ($test:ident, $float:ty, $export:ident) => {
        // Given positive normals at both bounds, when classified by C, then the core class and ABI tag agree.
        #[test]
        fn $test() {
            for input in [<$float>::MIN_POSITIVE, 1.0, <$float>::MAX] {
                assert_eq!(class(input), Class::PosNormal);
                let mut out = -1;
                let mut detail = RmVerifyErrorDetail {
                    code: -1,
                    set: u32::MAX,
                    expected: 1,
                    found: 2,
                    index: 3,
                    expected_value: 4.0,
                    found_value: 5.0,
                    field: [1; 32],
                    reason: [1; 128],
                };
                // SAFETY: output and detail are aligned, writable, live and disjoint.
                let code = unsafe { capi::$export(input, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out, 7);
                assert_eq!(detail, RmVerifyErrorDetail::default());

                out = -1;
                // SAFETY: output is valid and writable; the optional detail is null.
                let code = unsafe { capi::$export(input, &raw mut out, ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(out, 7);
            }

            // Given the adjacent subnormal, when classified, then its tag is distinct from the normal tag.
            let input = <$float>::from_bits(<$float>::MIN_POSITIVE.to_bits() - 1);
            assert_eq!(class(input), Class::PosSubnormal);
            let mut out = -1;
            // SAFETY: output is valid and writable; the optional detail is null.
            let code = unsafe { capi::$export(input, &raw mut out, ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(out, 6);

            // Given a null output, when classifying a normal, then C returns the exact positioned error.
            let mut detail = RmVerifyErrorDetail::default();
            // SAFETY: the null output is rejected before access; detail is valid and writable.
            let code = unsafe { capi::$export(1.0, ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 517);
            assert_eq!(capi::rm_verify_error_kind(code), 5);
            // SAFETY: the helper returns a static nul-terminated string.
            let name = unsafe { CStr::from_ptr(capi::rm_verify_error_kind_name(code)) };
            assert_eq!(name.to_bytes(), b"null_pointer");
            assert_eq!(
                detail,
                RmVerifyErrorDetail {
                    code,
                    field: {
                        let mut field = [0; 32];
                        for (slot, byte) in field.iter_mut().zip(b"out") {
                            *slot = core::ffi::c_char::from_ne_bytes([*byte]);
                        }
                        field
                    },
                    reason: {
                        let mut reason = [0; 128];
                        for (slot, byte) in reason.iter_mut().zip(b"the pointer is null") {
                            *slot = core::ffi::c_char::from_ne_bytes([*byte]);
                        }
                        reason
                    },
                    ..RmVerifyErrorDetail::default()
                }
            );
        }
    };
}
positive_normal_test!(positive_normals_f64, f64, rm_verify_class);
positive_normal_test!(positive_normals_f32, f32, rm_verify_class_f32);
