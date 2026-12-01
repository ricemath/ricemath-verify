//! The fixture files hold rows for every function of the plan, in the layout of `PLAN.md`,
//! and `fft.tsv` (the input of the report harness) has outputs of the stated lengths.

mod common;

use std::collections::BTreeMap;
use std::fs;

/// `(function, type, rows)` of every function of the plan (both fixture files).
const PLAN: &[(&str, &str, usize)] = &[
    ("ulp_distance", "f64", 864),
    ("ulp_distance", "f32", 864),
    ("ulp_size", "f64", 68),
    ("ulp_size", "f32", 68),
    ("class", "f64", 68),
    ("class", "f32", 68),
    ("class_match", "f64", 794),
    ("class_match", "f32", 794),
    ("abs_error", "f64", 173),
    ("abs_error", "f32", 173),
    ("rel_error", "f64", 133),
    ("rel_error", "f32", 133),
    ("check", "f64", 653),
    ("check", "f32", 653),
    ("first_passing", "f64", 120),
    ("first_passing", "f32", 120),
    ("x_bin", "-", 848),
    ("error_bin", "-", 98),
    ("parse_table", "-", 20),
    ("read_file", "-", 4),
    ("parse_f64", "f64", 82),
    ("parse_f32", "f32", 82),
    ("parse_expect", "-", 17),
    ("list", "-", 11),
    ("write_repr_f64", "-", 63),
    ("l2_norm", "f64", 26),
    ("l2_norm", "f32", 26),
    ("rel_l2_error", "f64", 47),
    ("rel_l2_error", "f32", 47),
    ("rel_max_error", "f64", 47),
    ("rel_max_error", "f32", 47),
    ("max_abs_error", "f64", 47),
    ("max_abs_error", "f32", 47),
    ("ulp_error", "f64", 51),
    ("ulp_error", "f32", 51),
    ("write_summary", "f64", 8),
    ("write_summary", "f32", 8),
    ("write_markdown", "f64", 8),
    ("write_markdown", "f32", 8),
];

#[test]
fn every_planned_function_has_its_rows() {
    let mut seen: BTreeMap<(String, String), usize> = BTreeMap::new();
    for r in common::exact_rows() {
        *seen.entry((r.function, r.ty)).or_default() += 1;
    }
    for r in common::value_rows() {
        *seen.entry((r.function, r.ty)).or_default() += 1;
    }
    for &(f, t, n) in PLAN {
        assert_eq!(
            seen.remove(&(f.to_string(), t.to_string())),
            Some(n),
            "{f} {t}"
        );
    }
    assert!(
        seen.is_empty(),
        "rows of functions not in the plan: {seen:?}"
    );
    let r = common::replay_exact("read_file", "-", |s| {
        Ok(fs::read(common::repo_path(s)).map_or_else(
            |_| "missing".to_string(),
            |d| {
                format!(
                    "bytes={};lines={}",
                    d.len(),
                    d.split(|&b| b == b'\n').count() - 1
                )
            },
        ))
        .and_then(|v| {
            if v == "missing" {
                Err(ricemath_verify::Error::Io { reason: "test" })
            } else {
                Ok(v)
            }
        })
    });
    assert_eq!(r.counts(), (4, 2, 0));
}

#[test]
fn fft_rows_have_outputs_of_the_stated_length() {
    let text = fs::read_to_string(common::repo_path("tests/fixtures/fft.tsv"))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("transform\tcase\tn\tedge\tinput\to"));
    let mut rows = 0;
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 6, "{l}");
        let n: usize = f[2].parse().unwrap_or_else(|e| panic!("{e}"));
        let (len_in, len_out) = match f[0] {
            "dft" => (2 * n, 2 * n),
            "rfft" => (n, 2 * (n / 2 + 1)),
            "dct2" => (n, n),
            other => panic!("transform {other}"),
        };
        let count = |s: &str| if s == "-" { 0 } else { s.split(';').count() };
        assert_eq!(count(f[4]), len_in, "{} {}", f[0], f[1]);
        if f[3] == "E06" || n == 0 {
            assert_eq!(f[5], "-");
        } else {
            assert_eq!(count(f[5]), len_out, "{} {}", f[0], f[1]);
        }
        rows += 1;
    }
    assert_eq!(rows, 213);
}
