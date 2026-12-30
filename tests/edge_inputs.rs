//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
//! // not here: `error_kind`: C boundary only, it has no plain Rust function.
//! // not here: `error_kind_name`: C boundary only, it has no plain Rust function.
//! // not here: version: C boundary only; the Rust constant `VERSION` is the crate version.
//! // not here: `read_file`: it takes a path, not a number; see tests/table.rs.
//! // not here: new: constructor of types with no number argument beyond the covered `abs_rel` and `Histogram`.
//! // not here: add: it returns nothing and counts a case; the callers `Score` and `Histogram` are swept below.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_verify::field::write_repr_f32;
use ricemath_verify::fractional::{max_ulp_error, signed_ulp_error};
use ricemath_verify::histogram::{error_quantile, histogram_total, merge_histograms};
use ricemath_verify::score::growth_fit;
use ricemath_verify::tolerance::{min_abs, min_rel};
use ricemath_verify::vector::{l1_norm, max_ulp_distance, rel_l1_error};
use ricemath_verify::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The form of `run` for a function whose documentation permits NaN as an input or a result (it classifies,
/// compares or writes NaN): the call may not panic; the result is not checked for NaN.
fn run_nan_permitted<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    nan_permitted: bool,
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if nan_permitted {
                        run_nan_permitted(name, &a, || call(a));
                    } else {
                        run(name, &a, || call(a));
                    }
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_with(stringify!($name), [$($good),+], false, |[$($a),+]| $call);)+
    };
}

/// Same as `sweeps!`, for the functions whose documentation permits NaN (see `run_nan_permitted`).
macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_with(stringify!($name), [$($good),+], true, |[$($a),+]| $call);)+
    };
}

#[test]
fn metric_and_ulp() {
    sweeps! {
        abs_error(a = 3.0, b = 1.0) => abs_error(a, b);
        rel_error(a = 3.0, b = 1.0) => rel_error(a, b);
        abs_error_f32(a = 3.0, b = 1.0) => abs_error(narrow(a), narrow(b));
        rel_error_f32(a = 3.0, b = 1.0) => rel_error(narrow(a), narrow(b));
        ulp_size(a = 3.0) => ulp_size(a);
        ulp_size_f32(a = 3.0) => ulp_size(narrow(a));
        ulp_error(a = 3.0, b = 1.0) => ulp_error(a, b);
        ulp_error_f32(a = 3.0, b = 1.0) => ulp_error(a, narrow(b));
        signed_ulp_error(a = 3.0, b = 1.0) => signed_ulp_error(a, b);
        signed_ulp_error_f32(a = 3.0, b = 1.0) => signed_ulp_error(a, narrow(b));
        min_abs(a = 3.0, b = 1.0) => min_abs(a, b);
        min_rel(a = 3.0, b = 1.0) => min_rel(a, b);
        min_abs_f32(a = 3.0, b = 1.0) => min_abs(narrow(a), narrow(b));
        min_rel_f32(a = 3.0, b = 1.0) => min_rel(narrow(a), narrow(b));
    }
    sweeps_nan! {
        // NaN is a documented input of `class`, `class_match` and `ulp_distance`: they return a class, a bool or None.
        class(a = 3.0) => Ok::<_, Error>(class(a));
        class_match(a = 3.0, b = 1.0) => Ok::<_, Error>(class_match(a, b));
        ulp_distance(a = 3.0, b = 1.0) => Ok::<_, Error>(ulp_distance(a, b));
        ulp_distance_f32(a = 3.0, b = 1.0) => Ok::<_, Error>(ulp_distance(narrow(a), narrow(b)));
        name(a = 3.0) => Ok::<_, Error>(class(a).name());
    }
}

#[test]
fn tolerance() {
    sweeps! {
        abs_rel(a = 1e-9, b = 1e-12) => Tolerance::abs_rel(a, b);
        abs_rel_f32(a = 1e-9, b = 1e-12) => Tolerance::abs_rel(narrow(a), narrow(b));
    }
    sweeps_nan! {
        // NaN and infinity as `expected` or `got` are documented: `check` uses `class_match` for them.
        check(a = 3.0, b = 1.0, c = 1e-9, d = 1e-12) => Tolerance::abs_rel(c, d).and_then(|t| check(&t, a, b));
        check_ulps(a = 3.0, b = 1.0) => check(&Tolerance::ulps(2), a, b);
        first_passing(a = 3.0, b = 1.0, c = 1e-9) => Tolerance::abs_rel(c, 0.0)
            .and_then(|t| first_passing(&[Tolerance::ulps(1), t], a, b));
        ulps(a = 1.0) => Ok::<_, Error>(Tolerance::<f64>::ulps(a.to_bits()));
    }
}

#[test]
fn vectors() {
    sweeps! {
        l2_norm(a = 1.0, b = 2.0, c = 1.5) => l2_norm(&[a, b, c]);
        l1_norm(a = 1.0, b = 2.0, c = 1.5) => l1_norm(&[a, b, c]);
        l2_norm_f32(a = 1.0, b = 2.0, c = 1.5) => l2_norm(&[narrow(a), narrow(b), narrow(c)]);
        l1_norm_f32(a = 1.0, b = 2.0, c = 1.5) => l1_norm(&[narrow(a), narrow(b), narrow(c)]);
        rel_l2_error(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => rel_l2_error(&[a, b], &[c, d]);
        rel_l1_error(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => rel_l1_error(&[a, b], &[c, d]);
        rel_max_error(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => rel_max_error(&[a, b], &[c, d]);
        max_abs_error(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => max_abs_error(&[a, b], &[c, d]);
        rel_l2_error_f32(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => rel_l2_error(&[narrow(a), narrow(b)], &[narrow(c), narrow(d)]);
        max_abs_error_f32(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => max_abs_error(&[narrow(a), narrow(b)], &[narrow(c), narrow(d)]);
        max_ulp_distance(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => max_ulp_distance(&[a, b], &[c, d]);
        max_ulp_error(a = 1.0, b = 2.0, c = 1.5, d = 1.25) => max_ulp_error(&[a, b], &[c, d]);
        growth_fit(a = 10.0, b = 100.0, c = 1e-15, d = 4e-15) => growth_fit(&[a, b], &[c, d]);
    }
}

#[test]
fn text_and_tables() {
    sweeps_nan! {
        // NaN is a documented input of the writers: they write the text of the value.
        write_repr_f64(a = 3.0) => { let mut s = String::new(); write_repr_f64(&mut s, a).map(|()| s) };
        write_repr_f32(a = 3.0) => { let mut s = String::new(); write_repr_f32(&mut s, narrow(a)).map(|()| s) };
    }
    for text in TEXTS {
        a_text_does_not_panic(text);
    }
}

const TEXTS: [&str; 17] = [
    "",
    " ",
    "\t",
    "NaN",
    "nan",
    "inf",
    "-inf",
    "1e999",
    "-1e999",
    "1e-999",
    "-0",
    "0x10",
    "1_0",
    "+",
    "e5",
    "\u{0}",
    "99999999999999999999999999",
];

fn a_text_does_not_panic(text: &str) {
    let r = catch_unwind(|| {
        let _ = (
            parse_f64(text),
            parse_f32(text),
            parse_expect(text),
            parse_table(text).map(|t| t.records().count()),
        );
        let _ = list(text, ';').map(Iterator::count);
    });
    assert!(r.is_ok(), "panic in a parser on {text:?}");
    // NaN is the documented result of the text `NaN` only: the data files name a NaN case with it.
    let named = text.eq_ignore_ascii_case("nan");
    assert!(
        named || !parse_f64(text).is_ok_and(f64::is_nan),
        "parse_f64 gave NaN for {text:?}"
    );
    assert!(
        named || !parse_f32(text).is_ok_and(f32::is_nan),
        "parse_f32 gave NaN for {text:?}"
    );
}

#[test]
fn whole_numbers() {
    let axis = Axis::Linear { lo: 0.0, hi: 4.0 };
    for bins in [0_usize, 1, usize::MAX] {
        for x in SPECIAL {
            let r = catch_unwind(|| x_bin(&axis, bins, x));
            assert!(r.is_ok(), "panic in x_bin({bins}, {x})");
        }
    }
    for bins in [0_usize, 1, usize::MAX] {
        for ulps in [None, Some(0_u64), Some(1), Some(u64::MAX)] {
            let r = catch_unwind(|| error_bin(bins, ulps));
            assert!(r.is_ok(), "panic in error_bin({bins}, {ulps:?})");
        }
    }
    let mut h = Histogram::<4, 5>::new(axis).unwrap();
    for ulps in [None, Some(0_u64), Some(u64::MAX)] {
        for x in SPECIAL {
            let r = catch_unwind(AssertUnwindSafe(|| h.add(x, ulps)));
            assert!(r.is_ok(), "panic in add({x}, {ulps:?})");
        }
    }
    quantiles_and_merges(&h, axis);
    scores(axis);
}

fn quantiles_and_merges(h: &Histogram<4, 5>, axis: Axis) {
    let total = histogram_total(h);
    assert_eq!(total, 36);
    for (num, den) in [
        (0_u64, 0_u64),
        (1, 0),
        (0, 1),
        (1, 1),
        (2, 1),
        (u64::MAX, u64::MAX),
        (u64::MAX - 1, u64::MAX),
    ] {
        let r = catch_unwind(AssertUnwindSafe(|| error_quantile(h, num, den)));
        assert!(r.is_ok(), "panic in error_quantile({num}, {den})");
    }
    let mut other = Histogram::<4, 5>::new(Axis::Linear { lo: 0.0, hi: 8.0 }).unwrap();
    assert!(merge_histograms(&mut other, h).is_err());
    let mut same = Histogram::<4, 5>::new(axis).unwrap();
    for i in [0_usize, 1, usize::MAX] {
        for j in [0_usize, 1, usize::MAX] {
            assert!(same.cell(i, j) < u64::MAX, "cell({i}, {j})");
        }
    }
    same.add(1.0, Some(u64::MAX));
    assert!(merge_histograms(&mut same, h).is_ok());
    for (lo, hi) in SPECIAL
        .iter()
        .flat_map(|&lo| SPECIAL.iter().map(move |&hi| (lo, hi)))
    {
        for axis in [Axis::Linear { lo, hi }, Axis::Log10 { lo, hi }] {
            let r = catch_unwind(|| Histogram::<4, 5>::new(axis).map(|h| h.axis()));
            assert!(r.is_ok(), "panic in Histogram::new({axis:?})");
        }
    }
}

fn scores(axis: Axis) {
    for index in [0_usize, 1, 2, usize::MAX] {
        for input in SPECIAL {
            for value in SPECIAL {
                let tiers = [Tolerance::ulps(1), Tolerance::abs_rel(1e-9, 1e-12).unwrap()];
                let mut s = Score::new(tiers, Histogram::<4, 5>::new(axis).unwrap()).unwrap();
                let r = catch_unwind(AssertUnwindSafe(|| s.add(index, input, value, 1.0)));
                assert!(r.is_ok(), "panic in Score::add({index}, {input}, {value})");
                let mut out = String::new();
                let r = catch_unwind(AssertUnwindSafe(|| {
                    let _ = (
                        write_summary(&mut out, &s),
                        write_markdown(&mut out, "t", &s),
                    );
                }));
                assert!(r.is_ok(), "panic in write_summary or write_markdown");
            }
        }
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let empty: [f64; 0] = [];
    assert!(l2_norm(&empty).is_err());
    assert!(l1_norm(&empty).is_err());
    assert!(rel_l2_error(&empty, &empty).is_err());
    assert!(rel_l1_error(&empty, &empty).is_err());
    assert!(rel_max_error(&empty, &empty).is_err());
    assert!(max_abs_error(&empty, &empty).is_err());
    assert!(max_ulp_distance(&empty, &empty).is_err());
    assert!(max_ulp_error(&empty, &empty).is_err());
    assert!(growth_fit(&empty, &empty).is_err());
    assert!(growth_fit(&[10.0], &[1.0]).is_err());
    assert!(growth_fit(&[10.0, 100.0], &[1.0]).is_err());
    assert!(first_passing::<f64>(&[], 1.0, 1.0).is_err());
    wrong_lengths();
    assert!(parse_table("").is_err());
}

fn wrong_lengths() {
    assert!(rel_l2_error(&[1.0], &[1.0, 2.0]).is_err());
    assert!(rel_l1_error(&[1.0, 2.0], &[1.0]).is_err());
    assert!(rel_max_error(&[1.0], &[1.0, 2.0]).is_err());
    assert!(max_abs_error(&[1.0, 2.0], &[1.0]).is_err());
    assert!(max_ulp_distance(&[1.0], &[1.0, 2.0]).is_err());
    assert!(max_ulp_error(&[1.0, 2.0], &[1.0_f64]).is_err());
    assert!(list("", ';').is_err() || list("", ';').is_ok_and(|l| l.count() <= 1));
}

/// The `f32` that is nearest to `x`, by the one conversion of the library.
fn narrow(x: f64) -> f32 {
    <f32 as Float>::from_f64(x)
}
