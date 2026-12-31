//! Coverage of the C number forms against the shared index.
use std::{fs, path::Path};

#[test]
fn indexed_forms_have_an_export_or_a_page_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_verify.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for line in index.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if row[column] != "-" {
                let name = format!("rm_verify_{}_{}", row[1], suffix);
                assert!(
                    header.contains(&format!("{name}(")) || page.contains(&format!("`{name}`: ")),
                    "missing form or reason: {name}"
                );
            }
        }
    }
}

#[test]
fn checked_integer_ratio_and_float_edges() {
    use ricemath_verify_capi::{
        RM_VERIFY_INVALID_INPUT, RM_VERIFY_NO_VALUE, RM_VERIFY_NULL_POINTER, RmRatio,
        RmVerifyErrorDetail, rm_verify_abs_error_f32, rm_verify_abs_error_i64,
        rm_verify_abs_error_ratio, rm_verify_rel_error, rm_verify_rel_error_i64,
    };
    let mut out = -7.0;
    let mut detail = RmVerifyErrorDetail::default();
    // SAFETY: output and detail point to distinct writable local objects.
    unsafe {
        assert_eq!(
            rm_verify_abs_error_i64(9_007_199_254_740_993, 1, &raw mut out, &raw mut detail) & 255,
            RM_VERIFY_INVALID_INPUT
        );
        assert_eq!(out, -7.0);
        assert_eq!(detail.code >> 8, 1);
        assert_eq!(
            rm_verify_abs_error_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1
                },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                &raw mut detail
            ) & 255,
            RM_VERIFY_INVALID_INPUT
        );
        assert_eq!(
            rm_verify_abs_error_ratio(
                RmRatio { num: 1, den: 1 },
                RmRatio { num: 1, den: 0 },
                &raw mut out,
                &raw mut detail
            ) & 255,
            RM_VERIFY_INVALID_INPUT
        );
        assert_eq!(detail.code >> 8, 2);
        assert_eq!(
            rm_verify_abs_error_i64(
                i64::from(i32::MIN),
                i64::from(i32::MAX),
                &raw mut out,
                &raw mut detail
            ),
            0
        );
        assert_eq!(out, f64::from(i32::MAX) - f64::from(i32::MIN));
        assert_eq!(detail, RmVerifyErrorDetail::default());
        let mut single = -7.0_f32;
        assert_eq!(
            rm_verify_abs_error_f32(-f32::MAX, f32::MAX, &raw mut single, &raw mut detail) & 255,
            RM_VERIFY_NO_VALUE
        );
        assert_eq!(single, -7.0);
        let mut plain_detail = RmVerifyErrorDetail::default();
        let code = rm_verify_rel_error(0.0, 1.0, &raw mut out, &raw mut plain_detail);
        assert_eq!(
            rm_verify_rel_error_i64(0, 1, &raw mut out, &raw mut detail),
            code
        );
        assert_eq!(detail, plain_detail);
        assert_eq!(
            rm_verify_abs_error_ratio(
                RmRatio { num: 1, den: -2 },
                RmRatio { num: -1, den: 2 },
                &raw mut out,
                &raw mut detail
            ),
            0
        );
        assert_eq!(out, 0.0);
        assert_eq!(
            rm_verify_abs_error_i64(
                9_007_199_254_740_993,
                1,
                core::ptr::null_mut(),
                &raw mut detail
            ) & 255,
            RM_VERIFY_NULL_POINTER
        );
    }
}
