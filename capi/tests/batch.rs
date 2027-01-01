//! C table batches preserve scalar bits and caller-owned error details.
use ricemath_verify::{Error, abs_error, fractional, rel_error, ulp_size};
use ricemath_verify_capi as c;

type Call = unsafe extern "C" fn(
    *const f64,
    usize,
    *const f64,
    usize,
    *mut f64,
    usize,
    *mut c::RmVerifyErrorDetail,
) -> i32;
type Scalar = fn(f64, f64) -> Result<f64, Error>;

fn calls() -> [(Call, Scalar); 4] {
    [
        (c::rm_verify_abs_error_batch, abs_error),
        (c::rm_verify_rel_error_batch, rel_error),
        (c::rm_verify_ulp_error_batch, fractional::ulp_error),
        (
            c::rm_verify_signed_ulp_error_batch,
            fractional::signed_ulp_error,
        ),
    ]
}

#[test]
fn c_batches_match_scalar_and_clear_details() {
    let calls = calls();
    for len in [0, 1, 63, 64, 65, 200] {
        let expected = vec![1.0; len];
        let got = vec![1.0 + f64::EPSILON; len];
        let mut output = vec![0.0; len];
        let mut detail = c::RmVerifyErrorDetail {
            code: 9,
            set: 31,
            index: 9,
            ..Default::default()
        };
        for (call, scalar) in calls {
            // SAFETY: all buffers are valid and output and detail are disjoint.
            let code = unsafe {
                call(
                    expected.as_ptr(),
                    len,
                    got.as_ptr(),
                    len,
                    output.as_mut_ptr(),
                    len,
                    &raw mut detail,
                )
            };
            assert_eq!(code, 0);
            assert_eq!(detail, c::RmVerifyErrorDetail::default());
            for value in &output {
                assert_eq!(
                    Ok(value.to_bits()),
                    scalar(1.0, 1.0 + f64::EPSILON).map(f64::to_bits)
                );
            }
        }
        // SAFETY: all buffers are valid and disjoint, even for an empty batch.
        let code = unsafe {
            c::rm_verify_ulp_size_batch(
                expected.as_ptr(),
                len,
                output.as_mut_ptr(),
                len,
                &raw mut detail,
            )
        };
        assert_eq!(code, 0);
        for value in output {
            assert_eq!(Ok(value.to_bits()), ulp_size(1.0).map(f64::to_bits));
        }
    }
}

#[test]
fn c_element_failures_and_length_errors() {
    for (call, scalar) in calls() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let expected = [1.0, bad, bad, 1.0];
            let got = [2.0; 4];
            let mut output = [0.0; 4];
            let mut detail = c::RmVerifyErrorDetail::default();
            // SAFETY: inputs are readable and output and detail are valid and disjoint.
            let code = unsafe {
                call(
                    expected.as_ptr(),
                    4,
                    got.as_ptr(),
                    4,
                    output.as_mut_ptr(),
                    4,
                    &raw mut detail,
                )
            };
            assert_eq!(code & 255, c::RM_VERIFY_INVALID_INPUT);
            assert_eq!(detail.index, 1);
            assert_eq!(detail.set, c::RM_VERIFY_DETAIL_INDEX);
            assert!(output.iter().skip(1).take(2).all(|v| v.is_nan()));
            assert_eq!(
                output.last().map(|v| v.to_bits()),
                scalar(1.0, 2.0).ok().map(f64::to_bits)
            );
        }
        for (left, right, out_len) in [
            (0, 1, 1),
            (2, 1, 1),
            (1, 0, 1),
            (1, 2, 1),
            (1, 1, 0),
            (1, 1, 2),
        ] {
            let expected = [1.0; 2];
            let got = [2.0; 2];
            let mut output = [-7.0; 2];
            // SAFETY: declared lengths fit the buffers; all required objects are disjoint.
            let code = unsafe {
                call(
                    expected.as_ptr(),
                    left,
                    got.as_ptr(),
                    right,
                    output.as_mut_ptr(),
                    out_len,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(code & 255, c::RM_VERIFY_INVALID_INPUT);
            assert!(output.iter().all(|v| v.to_bits() == (-7.0_f64).to_bits()));
        }
        // SAFETY: null inputs are rejected before any buffer is accessed.
        let code = unsafe {
            call(
                core::ptr::null(),
                0,
                core::ptr::null(),
                0,
                core::ptr::null_mut(),
                0,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, c::RM_VERIFY_NULL_POINTER + 256);
    }
}

#[test]
fn c_unary_failures_preserve_first_index_and_finish_output() {
    for len in [1, 63, 64, 65, 200] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let position = len / 2;
            let mut input = vec![1.0; len];
            input[position] = bad;
            let mut output = vec![0.0; len];
            let mut detail = c::RmVerifyErrorDetail::default();
            // SAFETY: all buffers fit their lengths and output and detail are disjoint.
            let code = unsafe {
                c::rm_verify_ulp_size_batch(
                    input.as_ptr(),
                    len,
                    output.as_mut_ptr(),
                    len,
                    &raw mut detail,
                )
            };
            assert_eq!(code, c::RM_VERIFY_INVALID_INPUT + 256);
            assert_eq!(detail.code, code);
            assert_eq!(detail.set, c::RM_VERIFY_DETAIL_INDEX);
            assert_eq!(usize::try_from(detail.index), Ok(position));
            for (index, value) in output.into_iter().enumerate() {
                if index == position {
                    assert!(value.is_nan());
                } else {
                    assert_eq!(Ok(value.to_bits()), ulp_size(1.0).map(f64::to_bits));
                }
            }
        }
    }
}

#[test]
fn c_unary_lengths_and_nulls_are_checked_before_writing() {
    let input = [1.0; 2];
    for (input_len, output_len) in [(0, 1), (1, 0), (1, 2), (2, 1)] {
        let mut output = [-7.0; 2];
        let mut detail = c::RmVerifyErrorDetail::default();
        // SAFETY: declared lengths fit the disjoint buffers and detail is writable.
        let code = unsafe {
            c::rm_verify_ulp_size_batch(
                input.as_ptr(),
                input_len,
                output.as_mut_ptr(),
                output_len,
                &raw mut detail,
            )
        };
        assert_eq!(code, c::RM_VERIFY_INVALID_INPUT + 3 * 256);
        assert_eq!(detail.set, 0);
        assert!(output.iter().all(|v| v.to_bits() == (-7.0_f64).to_bits()));
    }
    for (pointer, parameter) in [(core::ptr::null(), 1), (input.as_ptr(), 3)] {
        // SAFETY: null pointers must be rejected before slices are constructed.
        let code = unsafe {
            c::rm_verify_ulp_size_batch(
                pointer,
                0,
                core::ptr::null_mut(),
                0,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, c::RM_VERIFY_NULL_POINTER + parameter * 256);
    }
}

#[test]
fn python_buffers_match_scalar() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let status = std::process::Command::new("python3")
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .arg("python/tests/batch_buffers/__init__.py")
        .status()
        .unwrap();
    assert!(status.success());
}
