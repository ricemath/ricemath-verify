//! Coverage of the C number forms against the shared index.
use ricemath_verify_capi as c;
use std::{fs, path::Path};

#[test]
fn indexed_forms_have_an_export_or_a_page_reason() {
    // Given the shared index, when checked, then each form is exported or explained on both pages.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_verify.h")).unwrap();
    let pages = ["docs/c-api.md", "capi/README.md"]
        .map(|path| (path, fs::read_to_string(root.join(path)).unwrap()));
    for line in index.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if row[column] != "-" {
                let name = format!("rm_verify_{}_{}", row[1], suffix);
                for (path, page) in &pages {
                    assert!(
                        header.contains(&format!("{name}("))
                            || page.contains(&format!("`{name}`: ")),
                        "{path}: missing form or reason: {name}"
                    );
                }
            }
        }
    }
}

#[test]
fn checked_integer_ratio_and_float_edges() {
    // Given 2^53 + 1, when passed to rounded forms, then both reject it without writing output.
    let mut out = -7.0;
    let mut detail = c::RmVerifyErrorDetail::default();
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_i64(9_007_199_254_740_993, 1, &raw mut out, &raw mut detail)
        } & 255,
        c::RM_VERIFY_INVALID_INPUT
    );
    assert_eq!(out, -7.0);
    assert_eq!(detail.code >> 8, 1);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_ratio(
                c::RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1,
                },
                c::RmRatio { num: 1, den: 1 },
                &raw mut out,
                &raw mut detail,
            )
        } & 255,
        c::RM_VERIFY_INVALID_INPUT
    );
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_ratio(
                c::RmRatio { num: 1, den: 1 },
                c::RmRatio { num: 1, den: 0 },
                &raw mut out,
                &raw mut detail,
            )
        } & 255,
        c::RM_VERIFY_INVALID_INPUT
    );
    assert_eq!(detail.code >> 8, 2);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_i64(
                i64::from(i32::MIN),
                i64::from(i32::MAX),
                &raw mut out,
                &raw mut detail,
            )
        },
        0
    );
    assert_eq!(out, f64::from(i32::MAX) - f64::from(i32::MIN));
    assert_eq!(detail, c::RmVerifyErrorDetail::default());
}

#[test]
fn float_overflow_and_error_details() {
    let mut out = -7.0;
    let mut detail = c::RmVerifyErrorDetail::default();
    let mut single = -7.0_f32;
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_f32(-f32::MAX, f32::MAX, &raw mut single, &raw mut detail)
        } & 255,
        c::RM_VERIFY_NO_VALUE
    );
    assert_eq!(single, -7.0);
    let mut plain_detail = c::RmVerifyErrorDetail::default();
    // SAFETY: output and detail are valid distinct local objects.
    let code = unsafe { c::rm_verify_rel_error(0.0, 1.0, &raw mut out, &raw mut plain_detail) };
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe { c::rm_verify_rel_error_i64(0, 1, &raw mut out, &raw mut detail) },
        code
    );
    assert_eq!(detail, plain_detail);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_ratio(
                c::RmRatio { num: 1, den: -2 },
                c::RmRatio { num: -1, den: 2 },
                &raw mut out,
                &raw mut detail,
            )
        },
        0
    );
    assert_eq!(out, 0.0);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_abs_error_i64(
                9_007_199_254_740_993,
                1,
                core::ptr::null_mut(),
                &raw mut detail,
            )
        } & 255,
        c::RM_VERIFY_NULL_POINTER
    );
}

#[test]
fn float_forms_use_the_index_examples() {
    let detail = core::ptr::null_mut();
    let mut out = 0.0_f32;
    macro_rules! real {
        ($name:ident, ($($arg:expr),*), $expected:expr) => {
            // SAFETY: the output is a valid local object; inputs are local slices.
            unsafe { assert_eq!(c::$name($($arg,)* &raw mut out, detail), 0); }
            assert_eq!(out, $expected);
        };
    }
    real!(
        rm_verify_abs_error_f32,
        (1.0, 1.5),
        ricemath_verify::abs_error(1.0_f32, 1.5).unwrap()
    );
    real!(
        rm_verify_rel_error_f32,
        (4.0, 5.0),
        ricemath_verify::rel_error(4.0_f32, 5.0).unwrap()
    );
    real!(
        rm_verify_min_abs_f32,
        (1.0, 1.25),
        ricemath_verify::tolerance::min_abs(1.0_f32, 1.25).unwrap()
    );
    real!(
        rm_verify_min_rel_f32,
        (2.0, 3.0),
        ricemath_verify::tolerance::min_rel(2.0_f32, 3.0).unwrap()
    );
    real!(
        rm_verify_ulp_size_f32,
        (1.0),
        ricemath_verify::ulp_size(1.0_f32).unwrap()
    );
}

#[test]
fn float_vector_examples() {
    let detail = core::ptr::null_mut();
    let mut out = 0.0_f32;
    macro_rules! real {
        ($name:ident, ($($arg:expr),*), $expected:expr) => {
            // SAFETY: the output is a valid local object; inputs are local slices.
            unsafe { assert_eq!(c::$name($($arg,)* &raw mut out, detail), 0); }
            assert_eq!(out, $expected);
        };
    }
    let vector = [3.0_f32, -4.0];
    real!(
        rm_verify_l2_norm_f32,
        (vector.as_ptr(), vector.len()),
        ricemath_verify::vector::l2_norm(&vector).unwrap()
    );
    real!(
        rm_verify_l1_norm_f32,
        (vector.as_ptr(), vector.len()),
        ricemath_verify::vector::l1_norm(&vector).unwrap()
    );
    let positive = [3.0_f32, 4.0];
    real!(
        rm_verify_rel_l2_error_f32,
        (positive.as_ptr(), 2, positive.as_ptr(), 2),
        0.0
    );
    real!(
        rm_verify_rel_l1_error_f32,
        (positive.as_ptr(), 2, positive.as_ptr(), 2),
        0.0
    );
    real!(
        rm_verify_rel_max_error_f32,
        (positive.as_ptr(), 2, positive.as_ptr(), 2),
        0.0
    );
}

#[test]
fn float_class_and_fractional_examples() {
    let detail = core::ptr::null_mut();
    let mut out = 0.0_f32;
    let mut tag = -1;
    let mut distance = 0;
    let mut present = 0;
    let mut double = 0.0;
    // SAFETY: every pointer refers to an initialized local with the required extent.

    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe { c::rm_verify_parse_f32(b"1.25".as_ptr(), 4, &raw mut out, detail) },
        0
    );
    assert_eq!(out, 1.25);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe { c::rm_verify_class_f32(-0.0, &raw mut tag, detail) },
        0
    );
    assert_eq!(tag, 4);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe { c::rm_verify_class_match_f32(1.0, 0.0, &raw mut tag, detail) },
        0
    );
    assert_eq!(tag, i32::from(ricemath_verify::class_match(1.0_f32, 0.0)));
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe {
            c::rm_verify_ulp_distance_f32(1.0, 1.5, &raw mut distance, &raw mut present, detail)
        },
        0
    );
    assert_eq!(Some(distance), ricemath_verify::ulp_distance(1.0_f32, 1.5));
    assert_eq!(present, 1);
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe { c::rm_verify_ulp_error_f32(1.0, 1.5, &raw mut double, detail) },
        0
    );
    assert_eq!(
        double,
        ricemath_verify::fractional::ulp_error(1.0, 1.5_f32).unwrap()
    );
    assert_eq!(
        // SAFETY: all non-null pointers refer to valid distinct local storage.
        unsafe { c::rm_verify_signed_ulp_error_f32(1.0, 1.5, &raw mut double, detail) },
        0
    );
    assert_eq!(
        double,
        ricemath_verify::fractional::signed_ulp_error(1.0, 1.5_f32).unwrap()
    );
}

#[test]
fn float_structured_examples() {
    let detail = core::ptr::null_mut();
    let expected = [1.0_f32, 2.0, 3.0];
    let got = [1.5_f32, 2.0, 2.5];
    let mut maximum = c::RmVerifyAbsMaximum {
        value: 0.0_f32,
        index: 0,
    };
    // SAFETY: the slices and output have valid extents and are disjoint.
    let code = unsafe {
        c::rm_verify_max_abs_error_f32(
            expected.as_ptr(),
            3,
            got.as_ptr(),
            3,
            &raw mut maximum,
            detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        (maximum.value, maximum.index),
        ricemath_verify::vector::max_abs_error(&expected, &got).unwrap()
    );
    let mut distance = c::RmVerifyDistanceMaximum { value: 1, index: 1 };
    // SAFETY: both input arrays and the output are valid local objects.
    let code = unsafe {
        c::rm_verify_max_ulp_distance_f32(
            [0.0_f32].as_ptr(),
            1,
            [-0.0_f32].as_ptr(),
            1,
            &raw mut distance,
            detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!((distance.value, distance.index), (0, 0));
    let oracle = [1.0_f64, 2.0];
    let got = [1.5_f32, 2.0];
    let mut ulps = c::RmVerifyUlpMaximum {
        value: 0.0,
        index: 0,
    };
    // SAFETY: input lengths match the local arrays and output is writable.
    let code = unsafe {
        c::rm_verify_max_ulp_error_f32(oracle.as_ptr(), 2, got.as_ptr(), 2, &raw mut ulps, detail)
    };
    assert_eq!(code, 0);
    assert_eq!(
        (ulps.value, ulps.index),
        ricemath_verify::fractional::max_ulp_error(&oracle, &got).unwrap()
    );
}

#[test]
fn float_tolerance_and_growth_examples() {
    let detail = core::ptr::null_mut();
    let tolerance = c::RmVerifyTolerance {
        kind: 0,
        abs: 0.25_f32,
        rel: 0.0,
        ulps: 0,
    };
    let mut passed = 0;
    // SAFETY: the tolerance and output are valid disjoint objects.
    let code =
        unsafe { c::rm_verify_check_f32(&raw const tolerance, 1.0, 1.25, &raw mut passed, detail) };
    assert_eq!(code, 0);
    assert_eq!(passed, 1);
    let mut tier = c::RmVerifyTier {
        value: 99,
        present: 0,
    };
    // SAFETY: the single-element tier list and the output are valid.
    let code = unsafe {
        c::rm_verify_first_passing_f32(&raw const tolerance, 1, 1.0, 1.25, &raw mut tier, detail)
    };
    assert_eq!(code, 0);
    assert_eq!((tier.value, tier.present), (0, 1));
    let sizes = [1.0_f32, 2.0, 4.0];
    let errors = [2.0_f32, 4.0, 8.0];
    let mut growth = c::RmVerifyGrowth {
        exponent: 0.0_f32,
        intercept: 0.0,
    };
    // SAFETY: both arrays have three elements and output is a valid local.
    let code = unsafe {
        c::rm_verify_growth_fit_f32(
            sizes.as_ptr(),
            3,
            errors.as_ptr(),
            3,
            &raw mut growth,
            detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        (growth.exponent, growth.intercept),
        ricemath_verify::score::growth_fit(&sizes, &errors).unwrap()
    );
}
