//! C classification tags, checked against the core classes at IEEE boundaries.

use core::{ffi::CStr, ptr};
use ricemath_verify::metric::Class;
use ricemath_verify_capi as c;

fn stale_detail() -> c::RmVerifyErrorDetail {
    c::RmVerifyErrorDetail {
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

fn assert_success(code: i32, out: i32, tag: i32, detail: c::RmVerifyErrorDetail) {
    assert_eq!(code, 0);
    assert_eq!(c::rm_verify_error_kind(code), 0);
    assert_eq!(
        // SAFETY: the helper returns a static, zero-terminated string.
        unsafe { CStr::from_ptr(c::rm_verify_error_kind_name(code)) }.to_bytes_with_nul(),
        b"ok\0"
    );
    assert_eq!(out, tag);
    assert_eq!(detail, c::RmVerifyErrorDetail::default());
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
}

// Given all classes and adjacent boundaries, when classified, then f64 C tags match core classes.
#[test]
fn f64_class_tags_and_details_at_boundaries() {
    for (x, expected, tag) in [
        (f64::NAN, Class::Nan, 0),
        (-f64::NAN, Class::Nan, 0),
        (f64::NEG_INFINITY, Class::NegInfinite, 1),
        (-f64::MAX, Class::NegNormal, 2),
        (-f64::MIN_POSITIVE, Class::NegNormal, 2),
        (
            -f64::from_bits(f64::MIN_POSITIVE.to_bits() - 1),
            Class::NegSubnormal,
            3,
        ),
        (-f64::from_bits(1), Class::NegSubnormal, 3),
        (-0.0, Class::NegZero, 4),
        (0.0, Class::PosZero, 5),
        (f64::from_bits(1), Class::PosSubnormal, 6),
        (
            f64::from_bits(f64::MIN_POSITIVE.to_bits() - 1),
            Class::PosSubnormal,
            6,
        ),
        (f64::MIN_POSITIVE, Class::PosNormal, 7),
        (1.0, Class::PosNormal, 7),
        (f64::MAX, Class::PosNormal, 7),
        (f64::INFINITY, Class::PosInfinite, 8),
    ] {
        assert_eq!(ricemath_verify::class(x), expected);
        let mut out = -1;
        let mut detail = stale_detail();
        // SAFETY: out and detail are aligned, writable, and disjoint.
        let code = unsafe { c::rm_verify_class(x, &raw mut out, &raw mut detail) };
        assert_success(code, out, tag, detail);
    }
}

// Given all classes and adjacent boundaries, when classified, then f32 C tags match core classes.
#[test]
fn f32_class_tags_and_details_at_boundaries() {
    for (x, expected, tag) in [
        (f32::NAN, Class::Nan, 0),
        (-f32::NAN, Class::Nan, 0),
        (f32::NEG_INFINITY, Class::NegInfinite, 1),
        (-f32::MAX, Class::NegNormal, 2),
        (-f32::MIN_POSITIVE, Class::NegNormal, 2),
        (
            -f32::from_bits(f32::MIN_POSITIVE.to_bits() - 1),
            Class::NegSubnormal,
            3,
        ),
        (-f32::from_bits(1), Class::NegSubnormal, 3),
        (-0.0, Class::NegZero, 4),
        (0.0, Class::PosZero, 5),
        (f32::from_bits(1), Class::PosSubnormal, 6),
        (
            f32::from_bits(f32::MIN_POSITIVE.to_bits() - 1),
            Class::PosSubnormal,
            6,
        ),
        (f32::MIN_POSITIVE, Class::PosNormal, 7),
        (1.0, Class::PosNormal, 7),
        (f32::MAX, Class::PosNormal, 7),
        (f32::INFINITY, Class::PosInfinite, 8),
    ] {
        assert_eq!(ricemath_verify::class(x), expected);
        let mut out = -1;
        let mut detail = stale_detail();
        // SAFETY: out and detail are aligned, writable, and disjoint.
        let code = unsafe { c::rm_verify_class_f32(x, &raw mut out, &raw mut detail) };
        assert_success(code, out, tag, detail);
    }
}

// Given a null class output, when either export runs, then position two and its details are exact.
#[test]
fn null_class_outputs_report_the_output_parameter() {
    let mut detail = stale_detail();
    // SAFETY: null output is rejected before writing; detail is writable.
    let code = unsafe { c::rm_verify_class(1.0, ptr::null_mut(), &raw mut detail) };
    check_null(code, detail);
    detail = stale_detail();
    // SAFETY: null output is rejected before writing; detail is writable.
    let code = unsafe { c::rm_verify_class_f32(1.0, ptr::null_mut(), &raw mut detail) };
    check_null(code, detail);
}

fn check_null(code: i32, detail: c::RmVerifyErrorDetail) {
    assert_eq!(code, 517);
    assert_eq!(c::rm_verify_error_kind(code), 5);
    assert_eq!(
        // SAFETY: the helper returns a static, zero-terminated string.
        unsafe { CStr::from_ptr(c::rm_verify_error_kind_name(code)) }.to_bytes_with_nul(),
        b"null_pointer\0"
    );
    let mut expected = c::RmVerifyErrorDetail {
        code: 517,
        ..c::RmVerifyErrorDetail::default()
    };
    for (dest, byte) in expected.field.iter_mut().zip(b"out") {
        *dest = core::ffi::c_char::from_ne_bytes([*byte]);
    }
    for (dest, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
        *dest = core::ffi::c_char::from_ne_bytes([*byte]);
    }
    assert_eq!(detail, expected);
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
}
