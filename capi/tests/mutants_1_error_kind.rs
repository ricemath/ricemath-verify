//! Regression tests for error packing and the C error-kind helpers.

use core::{ffi::CStr, ptr};
use ricemath_verify::{Error, metric::Class};
use ricemath_verify_capi as c;

fn name(code: i32) -> &'static [u8] {
    // SAFETY: the exported helper returns a static, zero-terminated string.
    unsafe { CStr::from_ptr(c::rm_verify_error_kind_name(code)) }.to_bytes_with_nul()
}

// Given every defined kind and packed positions, when decoded, then names and kinds are exact.
#[test]
fn every_kind_has_its_exact_exported_name() {
    for (kind, expected) in [
        (0, b"ok\0".as_slice()),
        (1, b"invalid_input\0".as_slice()),
        (2, b"no_value\0".as_slice()),
        (3, b"format\0".as_slice()),
        (4, b"io\0".as_slice()),
        (5, b"null_pointer\0".as_slice()),
        (6, b"panic\0".as_slice()),
        (7, b"unknown_error\0".as_slice()),
        (8, b"unknown\0".as_slice()),
        (255, b"unknown\0".as_slice()),
    ] {
        for position_bits in [0, 256, 512, 0x7fff_ff00, -256] {
            let code = position_bits | kind;
            assert_eq!(c::rm_verify_error_kind(code), kind);
            assert_eq!(name(code), expected);
        }
    }
}

// Given core errors and aliases, when packed, then exact codes retain the first parameter position.
#[test]
fn error_code_preserves_kinds_positions_and_aliases() {
    let invalid = Error::InvalidInput {
        name: "got",
        reason: "bad",
    };
    for (params, expected) in [
        (&[][..], 1),
        (&[&["got"][..]][..], 257),
        (&[&["expected"][..], &["value", "got"][..]][..], 513),
        (&[&["got"][..], &["got"][..]][..], 257),
    ] {
        assert_eq!(c::error_code(&invalid, params), expected);
    }
    for (error, expected) in [
        (Error::NoValue { reason: "overflow" }, 2),
        (
            Error::Format {
                line: 17,
                reason: "row",
            },
            3,
        ),
        (Error::Io { reason: "read" }, 4),
    ] {
        assert_eq!(c::error_code(&error, &[&["got"]]), expected);
    }
}

fn text(chars: &[core::ffi::c_char]) -> Vec<u8> {
    chars.iter().map(|c| c.to_ne_bytes()[0]).collect()
}

// Given invalid input, overflow, success and null output, when called, then C results match core errors.
#[test]
fn exported_errors_preserve_details_and_output_bits() {
    let mut out = -0.0_f64;
    let mut detail = c::RmVerifyErrorDetail::default();
    for (expected, got, code) in [
        (f64::NAN, 1.0, 257),
        (1.0, f64::NAN, 513),
        (-f64::MAX, f64::MAX, 2),
    ] {
        let core_error = ricemath_verify::abs_error(expected, got).unwrap_err();
        let (field, reason) = match core_error {
            Error::InvalidInput { name, reason } => (name, reason),
            Error::NoValue { reason } => ("", reason),
            _ => ("unexpected error kind", "unexpected error kind"),
        };
        // SAFETY: both output objects are valid, aligned, and disjoint.
        let actual =
            unsafe { c::rm_verify_abs_error(expected, got, &raw mut out, &raw mut detail) };
        assert_eq!(actual, code);
        assert_eq!(c::rm_verify_error_kind(actual), code & 255);
        assert_eq!(detail.code, code);
        assert_eq!(detail.set, 0);
        assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        assert_eq!(out.to_bits(), (-0.0_f64).to_bits());
        let field_bytes = text(&detail.field);
        let reason_bytes = text(&detail.reason);
        assert!(field_bytes.starts_with(field.as_bytes()));
        assert!(field_bytes.iter().skip(field.len()).all(|&b| b == 0));
        assert!(reason_bytes.starts_with(reason.as_bytes()));
        assert!(reason_bytes.iter().skip(reason.len()).all(|&b| b == 0));
    }
}

// Given stale details and valid or null output, when called, then success clears details and null is rejected.
#[test]
fn exported_success_and_null_output() {
    let mut out = -0.0_f64;
    let mut detail = c::RmVerifyErrorDetail {
        code: 99,
        set: 31,
        expected: 99,
        found: 99,
        index: 99,
        expected_value: 99.0,
        found_value: 99.0,
        field: [1; 32],
        reason: [1; 128],
    };
    assert_eq!(
        // SAFETY: out and detail are writable and disjoint.
        unsafe { c::rm_verify_abs_error(1.0, 1.0, &raw mut out, &raw mut detail) },
        0
    );
    assert_eq!(
        Ok(out.to_bits()),
        ricemath_verify::abs_error(1.0, 1.0).map(f64::to_bits)
    );
    assert_eq!(detail, c::RmVerifyErrorDetail::default());
    assert_eq!(
        // SAFETY: the null output is rejected before use; detail is writable.
        unsafe { c::rm_verify_abs_error(1.0, 1.0, ptr::null_mut(), &raw mut detail) },
        773
    );
    assert_eq!(detail.code, 773);
    assert_eq!(c::rm_verify_error_kind(detail.code), 5);
    assert_eq!(name(detail.code), b"null_pointer\0");
}

// Given positive normal boundary values, when classified, then both C precisions return tag 7.
#[test]
fn positive_normal_tag_matches_core_at_boundaries() {
    for x in [f64::MIN_POSITIVE, 1.0, f64::MAX] {
        assert_eq!(ricemath_verify::class(x), Class::PosNormal);
        let mut out = -1;
        assert_eq!(
            // SAFETY: out is writable and null detail is permitted.
            unsafe { c::rm_verify_class(x, &raw mut out, ptr::null_mut()) },
            0
        );
        assert_eq!(out, 7);
    }
    for x in [f32::MIN_POSITIVE, 1.0, f32::MAX] {
        assert_eq!(ricemath_verify::class(x), Class::PosNormal);
        let mut out = -1;
        assert_eq!(
            // SAFETY: out is writable and null detail is permitted.
            unsafe { c::rm_verify_class_f32(x, &raw mut out, ptr::null_mut()) },
            0
        );
        assert_eq!(out, 7);
    }
}

// Given a malformed row, when either table export runs, then the core line and reason survive.
#[test]
fn exported_format_error_preserves_line_and_output() {
    let input = "a\tb\n1\t2\n3\n";
    let Error::Format { line, reason } = ricemath_verify::parse_table(input).err().unwrap() else {
        panic!("expected a core format error");
    };
    for parse in [c::rm_verify_parse_table, c::rm_verify_parse_table_f32] {
        let mut out = c::RmVerifyTable {
            columns: 11,
            header: 12,
            records: 13,
        };
        let mut detail = c::RmVerifyErrorDetail::default();
        // SAFETY: input covers its length; output and detail are writable and disjoint.
        let code = unsafe { parse(input.as_ptr(), input.len(), &raw mut out, &raw mut detail) };
        assert_eq!(code, 3);
        assert_eq!(c::rm_verify_error_kind(code), 3);
        assert_eq!(name(code), b"format\0");
        assert_eq!(detail.code, code);
        assert_eq!(detail.set, c::RM_VERIFY_DETAIL_INDEX);
        assert_eq!(detail.index, u64::try_from(line).unwrap());
        assert_eq!((detail.expected, detail.found), (0, 0));
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        assert_eq!(detail.field, [0; 32]);
        let actual_reason = text(&detail.reason);
        assert!(actual_reason.starts_with(reason.as_bytes()));
        assert!(actual_reason.iter().skip(reason.len()).all(|&b| b == 0));
        assert_eq!((out.columns, out.header, out.records), (11, 12, 13));
    }
}

// Given an invalid OS path, when read through C, then the core IO reason and untouched outputs survive.
#[cfg(feature = "std")]
#[test]
fn exported_io_error_preserves_reason_and_output() {
    let path = "\0";
    let Error::Io { reason } =
        ricemath_verify::table::read_file(std::path::Path::new(path)).unwrap_err()
    else {
        panic!("expected a core IO error");
    };
    let mut buffer = [0xa5; 1];
    let mut written = 99;
    let mut detail = c::RmVerifyErrorDetail::default();
    // SAFETY: the path and buffer cover their lengths; all output objects are disjoint.
    let code = unsafe {
        c::rm_verify_read_file(
            path.as_ptr(),
            path.len(),
            buffer.as_mut_ptr(),
            buffer.len(),
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!(code, 4);
    assert_eq!(c::rm_verify_error_kind(code), 4);
    assert_eq!(name(code), b"io\0");
    let mut expected = c::RmVerifyErrorDetail {
        code: 4,
        ..c::RmVerifyErrorDetail::default()
    };
    for (dest, byte) in expected.reason.iter_mut().zip(reason.bytes()) {
        *dest = core::ffi::c_char::from_ne_bytes([byte]);
    }
    assert_eq!(detail, expected);
    assert_eq!(buffer, [0xa5]);
    assert_eq!(written, 99);
}
