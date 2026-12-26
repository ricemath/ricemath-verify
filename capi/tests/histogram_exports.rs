//! The histogram exports against the reference data of `tests/data/histogram_merge.tsv`.
#![cfg(test)]
use ricemath_verify_capi::{
    RmVerifyAxis, RmVerifyErrorDetail, RmVerifyHistCase, RmVerifyTier, rm_verify_error_quantile,
    rm_verify_histogram_total, rm_verify_merge_histograms,
};

const DATA: &str = include_str!("../../tests/data/histogram_merge.tsv");

fn cases(text: &str) -> Vec<RmVerifyHistCase> {
    text.split(',')
        .filter(|s| !s.is_empty() && *s != "-")
        .map(|case| {
            let (x, d) = case.split_once(':').unwrap();
            let none = d == "none";
            RmVerifyHistCase {
                x: x.parse().unwrap(),
                ulps: if none { 0 } else { d.parse().unwrap() },
                present: i32::from(!none),
            }
        })
        .collect()
}

fn axis(hi: f64) -> RmVerifyAxis {
    RmVerifyAxis {
        kind: 0,
        lo: 0.0,
        hi,
    }
}

fn name(d: &RmVerifyErrorDetail) -> String {
    let end = d.field.iter().position(|&b| b == 0).unwrap();
    String::from_utf8(d.field[..end].iter().map(|&b| b.to_ne_bytes()[0]).collect()).unwrap()
}

// Given each reference row, when the export runs, then value or error token matches.
#[test]
fn rows_match_reference_data() {
    let mut seen = [0_usize; 3];
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let (a, b) = f[2].split_once('|').unwrap_or((f[2], ""));
        let ca = cases(a);
        let mut d = RmVerifyErrorDetail::default();
        let ax = axis(4.0);
        let (code, got) = match f[0] {
            "merge_histograms" => {
                let (cb, bx) = (cases(b), axis(if f[3] == "-" { 4.0 } else { 8.0 }));
                let mut out = [0_u64; 35];
                // SAFETY: all pointers are valid for their lengths; out has 35 values.
                let code = unsafe {
                    rm_verify_merge_histograms(
                        &raw const ax,
                        ca.as_ptr(),
                        ca.len(),
                        &raw const bx,
                        cb.as_ptr(),
                        cb.len(),
                        out.as_mut_ptr(),
                        &raw mut d,
                    )
                };
                seen[0] += 1;
                (code, out.map(|v| v.to_string()).join(","))
            }
            "histogram_total" => {
                let mut out = 0_u64;
                // SAFETY: all pointers are valid.
                let code = unsafe {
                    rm_verify_histogram_total(
                        &raw const ax,
                        ca.as_ptr(),
                        ca.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                seen[1] += 1;
                (code, out.to_string())
            }
            "error_quantile" => {
                let (num, den) = b.split_once('/').unwrap();
                let mut out = RmVerifyTier {
                    value: 0,
                    present: 0,
                };
                // SAFETY: all pointers are valid.
                let code = unsafe {
                    rm_verify_error_quantile(
                        &raw const ax,
                        ca.as_ptr(),
                        ca.len(),
                        num.parse().unwrap(),
                        den.parse().unwrap(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                seen[2] += 1;
                (
                    code,
                    if out.present == 0 {
                        "none".into()
                    } else {
                        out.value.to_string()
                    },
                )
            }
            other => panic!("unknown function {other}"),
        };
        if f[3] == "-" {
            assert_eq!(code, 0, "{line}");
            assert_eq!(got, f[4], "{line}");
        } else {
            assert_eq!(code & 255, 1, "{line}");
            let want = f[3].strip_prefix("InvalidInput:").unwrap();
            assert_eq!(name(&d), want, "{line}");
        }
    }
    assert_eq!(seen, [10, 8, 20]);
}

// Given a null case pointer, when an export runs, then it returns the null-pointer code.
#[test]
fn null_input_is_reported() {
    let ax = axis(4.0);
    let mut out = 0_u64;
    // SAFETY: the null pointer is the case under test; the others are valid.
    let code = unsafe {
        rm_verify_histogram_total(
            &raw const ax,
            core::ptr::null(),
            0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, 5);
}
