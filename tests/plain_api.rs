//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! // not here: `error_kind`: C boundary only, it has no plain Rust function.
//! // not here: `error_kind_name`: C boundary only, it has no plain Rust function.
//! // not here: version: C boundary only; the Rust constant `VERSION` is the crate version.
//! // not here: `read_file`: it reads a file of the machine, see tests/table.rs.

use core::fmt::Debug;
use ricemath_verify::field::write_repr_f32;
use ricemath_verify::fractional::{max_ulp_error, signed_ulp_error};
use ricemath_verify::histogram::{error_quantile, histogram_total, merge_histograms};
use ricemath_verify::score::growth_fit;
use ricemath_verify::tolerance::{min_abs, min_rel};
use ricemath_verify::vector::{l1_norm, max_ulp_distance, rel_l1_error};
use ricemath_verify::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// The text that a writer call makes.
fn written(call: impl FnOnce(&mut String) -> core::fmt::Result) -> String {
    let mut s = String::new();
    let result = call(&mut s);
    format!("{result:?} {s}")
}

fn histogram() -> Histogram<4, 5> {
    let mut h = Histogram::<4, 5>::new(Axis::Linear { lo: 0.0, hi: 4.0 }).unwrap();
    for (x, u) in [
        (0.3, Some(0)),
        (1.7, Some(3)),
        (2.2, Some(9)),
        (3.9, None),
        (7.1, Some(1)),
    ] {
        h.add(x, u);
    }
    h
}

fn score() -> Score<f64, 2, 4, 5> {
    let tiers = [Tolerance::ulps(1), Tolerance::abs_rel(1e-9, 1e-12).unwrap()];
    let mut s = Score::new(
        tiers,
        Histogram::new(Axis::Linear { lo: 0.0, hi: 4.0 }).unwrap(),
    )
    .unwrap();
    for (x, e, g) in [
        (0.5, 1.1, 1.1),
        (1.5, 2.3, 2.300_000_000_000_000_3),
        (2.5, 7.7, 7.9),
        (3.5, f64::NAN, 1.0),
    ] {
        s.add(0, x, e, g);
    }
    s
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn scalar_calls() -> Vec<(&'static str, String)> {
    pins! {
        abs_error(1.234_567_890_123_456_7_f64, 1.234_567_890_123_457);
        abs_error(3.333_333_3_f32, 3.333_333_5);
        rel_error(1.234_567_890_123_456_7_f64, 1.234_567_890_123_457);
        rel_error(3.333_333_3_f32, 3.333_333_5);
        class(0.1_f64);
        class(f64::NAN);
        class(-0.0_f64);
        class(f32::INFINITY);
        class(0.1_f64).name();
        class_match(0.7_f64, 0.700_000_000_000_000_1);
        class_match(f64::NAN, 1.1_f64);
        ulp_distance(0.1_f64 + 0.2, 0.3);
        ulp_distance(1.1_f32, 1.100_000_1);
        ulp_size(310.7_f64);
        ulp_size(1.7e-3_f32);
        ulp_error(0.1 + 0.2, 0.3_f64);
        ulp_error(2.618_033_988_749_894, 2.618_034_f32);
        signed_ulp_error(0.1 + 0.2, 0.3_f64);
        signed_ulp_error(1.732_050_807_568_877_2, 1.732_050_8_f32);
        min_abs(310.7_f64, 310.700_000_000_000_05);
        min_abs(0.3_f32, 0.300_000_04);
        min_rel(310.7_f64, 310.700_000_000_000_05);
        min_rel(0.3_f32, 0.300_000_04);
        Tolerance::<f64>::ulps(3);
        Tolerance::abs_rel(1.5e-9_f64, 2.5e-12);
        Tolerance::abs_rel(-1.0_f64, 0.0);
        check(&Tolerance::ulps(2), 0.1_f64 + 0.2, 0.3);
        check(&Tolerance::abs_rel(1e-9, 1e-12).unwrap(), 310.7_f64, 310.700_000_1);
        check(&Tolerance::abs_rel(1e-6_f32, 1e-5).unwrap(), 3.333_333_3_f32, 3.333_333_5);
        first_passing(&[Tolerance::ulps(0), Tolerance::ulps(4), Tolerance::abs_rel(1e-3, 0.0).unwrap()], 0.1_f64 + 0.2, 0.3);
        first_passing(&[Tolerance::ulps(0), Tolerance::abs_rel(1e-3_f32, 0.0).unwrap()], 1.37_f32, 1.3701);
        x_bin(&Axis::Linear { lo: -1.5, hi: 7.25 }, 7, 2.997_924_5);
        x_bin(&Axis::Log10 { lo: 1e-6, hi: 1e6 }, 12, 0.00731);
        x_bin(&Axis::Linear { lo: 0.0, hi: 4.0 }, 4, f64::NAN);
        error_bin(8, Some(5));
        error_bin(8, None);
        parse_f64("3.141592653589793238");
        parse_f64("-1.7976931348623157e308");
        parse_f32("0.30000001192092896");
        parse_f32("1.17549435e-38");
        parse_expect("NoValue");
        parse_expect("1.2345678901234567");
        list("1.5;2.25;-3.125", ';').map(Iterator::count);
        list("1.5,2.25,abc", ',').map(Iterator::count);
        written(|w| write_repr_f64(w, 0.1 + 0.2));
        written(|w| write_repr_f64(w, 5.0e-324));
        written(|w| write_repr_f32(w, 0.1_f32 + 0.2));
        written(|w| write_repr_f32(w, 3.402_823_5e38));
    }
    .to_vec()
}

fn vector_calls() -> Vec<(&'static str, String)> {
    let x = [0.1_f64, -2.618_033_988_749_894, 2.997_924_58, 1e-3];
    let y = [
        0.100_000_000_000_000_1_f64,
        -2.618_033_988_749,
        2.997_924_5,
        1.1e-3,
    ];
    let xf = [0.1_f32, -2.718_281_7, 2.997_924_5, 1e-3];
    let yf = [0.100_000_01_f32, -2.718_281_3, 2.997_924_5, 1.1e-3];
    pins! {
        l2_norm(&x);
        l2_norm(&xf);
        l1_norm(&x);
        l1_norm(&xf);
        rel_l2_error(&x, &y);
        rel_l2_error(&xf, &yf);
        rel_l1_error(&x, &y);
        rel_l1_error(&xf, &yf);
        rel_max_error(&x, &y);
        rel_max_error(&xf, &yf);
        max_abs_error(&x, &y);
        max_abs_error(&xf, &yf);
        max_ulp_distance(&x, &y);
        max_ulp_distance(&xf, &yf);
        max_ulp_error(&[0.1 + 0.2, 1.732_050_807_568_877_2], &[0.3_f64, 1.732_050_807_568_877_4]);
        max_ulp_error(&[0.1 + 0.2, 1.732_050_807_568_877_2], &[0.3_f32, 1.732_050_8]);
        growth_fit(&[10.0_f64, 100.0, 1000.0, 10000.0], &[1.3e-15, 4.1e-15, 1.2e-14, 4.4e-14]);
        growth_fit(&[10.0_f32, 100.0, 1000.0], &[1.3e-6, 4.1e-6, 1.2e-5]);
    }
    .to_vec()
}

fn table_calls() -> Vec<(&'static str, String)> {
    let h = histogram();
    pins! {
        parse_table("a\tb\n1.5\t2.5\n3.5\t4.5\n").map(|t| (t.column_count(), t.column("b"), t.records().count()));
        parse_table("a\tb\n1.5\n").map(|t| t.column_count());
        histogram_total(&h);
        error_quantile(&h, 1, 2);
        error_quantile(&h, 99, 100);
        with(&[0_u64; 1], |_| {
            let mut a = histogram();
            let r = merge_histograms(&mut a, &h);
            (r, histogram_total(&a), a.under(), a.over(), a.nan(), a.cell(1, 1))
        });
        written(|w| write_markdown(w, "pins", &score()));
        written(|w| write_summary(w, &score()));
        score().max_ulps();
        score().max_abs();
        score().passed(0);
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [scalar_calls(), vector_calls(), table_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
