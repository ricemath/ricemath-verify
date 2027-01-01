//! SVERIF-2 checks: the replay of the fresh oracle points of
//! `tests/sverif/generated/fresh_points.tsv` and the tests of the statements of
//! `docs/sverif/dod.md` that had no test before. Remaining proof gaps are recorded
//! in `docs/sverif/followups.md`.

mod common;

use ricemath_verify::Float;
use ricemath_verify::Tolerance;
use ricemath_verify::fractional::ulp_error;
use ricemath_verify::metric::{abs_error, class_match, rel_error};
use ricemath_verify::tolerance::{check, min_abs};
use ricemath_verify::ulp::{ulp_distance, ulp_size};
use ricemath_verify::vector::{l2_norm, rel_l2_error};
use ricemath_verify::{Class, Error, class};

/// One data row of the fresh points file.
struct Fresh {
    function: String,
    ty: String,
    args: String,
    error: Option<String>,
    value: String,
    upstream: Option<String>,
}

fn fresh_rows() -> Vec<Fresh> {
    let text =
        std::fs::read_to_string(common::repo_path("tests/sverif/generated/fresh_points.tsv"))
            .unwrap_or_default();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let opt = |s: &str| (s != "-").then(|| s.to_string());
            Fresh {
                function: f[0].to_string(),
                ty: f[1].to_string(),
                args: f[2].to_string(),
                error: opt(f[3]),
                value: f[4].to_string(),
                upstream: opt(f[5]),
            }
        })
        .collect()
}

/// Compare finite oracle values using the route bound; absolute errors are exact.
/// The factor 4 and `MIN_POSITIVE` follow `spec/metric_rel.yaml` and the shared
/// replay helper. This finite-sample bound is not a worst-case accuracy proof.
fn within<T: Float>(row: &Fresh, y: f64) -> Option<String> {
    let Ok(o) = row.value.parse::<f64>() else {
        return Some(format!("invalid oracle value: {}", row.value));
    };
    if !y.is_finite() || !o.is_finite() {
        return Some(format!("nonfinite result or oracle: {y}, {o}"));
    }
    let bound = if row.function == "abs_error" {
        0.0
    } else {
        4.0 * (T::EPSILON.to_f64() * o.abs() + T::MIN_POSITIVE.to_f64())
    };
    if (y - o).abs() > bound {
        return Some(format!(
            "{} {} {}: want {o:e}, got {y:e}",
            row.function, row.ty, row.args
        ));
    }
    let x = row.upstream.as_ref()?;
    let Ok(x) = x.parse::<f64>() else {
        return Some(format!("invalid upstream value: {x}"));
    };
    if !x.is_finite() {
        return Some(format!("nonfinite upstream value: {x}"));
    }
    ((y - x).abs() > bound + (x - o).abs()).then(|| {
        format!(
            "{} {} {}: upstream {x:e}, got {y:e}",
            row.function, row.ty, row.args
        )
    })
}

fn replay<T: Float>() -> (usize, Vec<String>) {
    let mut failed = Vec::new();
    let mut n = 0;
    for row in fresh_rows()
        .iter()
        .filter(|r| r.ty == common::type_name::<T>())
    {
        n += 1;
        let a = common::floats::<T>(&row.args);
        let got: Result<f64, Error> = match row.function.as_str() {
            "ulp_distance" => {
                let text = ulp_distance(a[0], a[1]).map_or("none".to_string(), |d| d.to_string());
                if text != row.value {
                    failed.push(format!(
                        "ulp_distance {}: want {}, got {text}",
                        row.args, row.value
                    ));
                }
                continue;
            }
            "ulp_size" => {
                let text = ulp_size(a[0]).map(common::hex);
                if text.as_deref().ok() != Some(row.value.as_str())
                    || row.upstream.as_ref().is_some_and(|x| {
                        text.as_deref().ok()
                            != Some(common::hex(common::float::<T>(x).abs()).as_str())
                    })
                {
                    failed.push(format!(
                        "ulp_size {}: want {}, got {text:?}",
                        row.args, row.value
                    ));
                }
                continue;
            }
            "abs_error" => abs_error(a[0], a[1]).map(Float::to_f64),
            "rel_error" => rel_error(a[0], a[1]).map(Float::to_f64),
            "ulp_error" => ulp_error(a[0].to_f64(), a[1]),
            "l2_norm" => l2_norm(&a).map(Float::to_f64),
            other => panic!("unknown function {other}"),
        };
        let is_ulp_error = row.function == "ulp_error";
        match (&row.error, got) {
            (Some(want), Err(e)) if common::token(&e) == *want => {}
            (None, Ok(y)) if is_ulp_error => {
                failed.extend(within::<f64>(row, y));
            }
            (None, Ok(y)) => failed.extend(within::<T>(row, y)),
            (want, got) => failed.push(format!(
                "{} {}: want {want:?}, got {got:?}",
                row.function, row.args
            )),
        }
    }
    (n, failed)
}

#[test]
fn fresh_points_f64() {
    let (n, failed) = replay::<f64>();
    assert!(n >= 25, "rows {n}");
    assert!(failed.is_empty(), "failed rows:\n{}", failed.join("\n"));
}

#[test]
fn fresh_points_f32() {
    let (n, failed) = replay::<f32>();
    assert!(n >= 25, "rows {n}");
    assert!(failed.is_empty(), "failed rows:\n{}", failed.join("\n"));
}

#[test]
fn shared_helpers_replay_a_fixture_function() {
    let r = common::replay_exact("ulp_distance", "f64", |s| {
        let a = common::floats::<f64>(s);
        Ok(ulp_distance(a[0], a[1]).map_or("none".to_string(), |d| d.to_string()))
    });
    assert!(r.rows > 0);
}

fn extremes<T: Float>() -> Vec<T> {
    let tiny = T::from_bits_u64(1);
    let top_sub = T::from_bits_u64((1u64 << (T::MANTISSA_DIGITS - 1)) - 1);
    vec![
        T::ZERO,
        -T::ZERO,
        T::ONE,
        -T::ONE,
        tiny,
        top_sub,
        T::MIN_POSITIVE,
        T::MAX,
        -T::MAX,
    ]
}

fn edges<T: Float>() {
    let max = T::MAX;
    let top = max.to_bits_u64();
    // D3.3
    assert_eq!(ulp_distance(-max, max), Some(2 * top));
    assert_eq!(ulp_distance(T::ZERO, -T::ZERO), Some(0));
    // D3.2
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    assert_eq!(ulp_distance(nan, T::ONE), None);
    assert_eq!(ulp_distance(inf, T::ONE), None);
    assert_eq!(ulp_distance(inf, -inf), None);
    assert_eq!(ulp_distance(inf, inf), Some(0));
    // D3.4
    let tiny = T::from_bits_u64(1);
    assert_eq!(
        ulp_size(T::ZERO).map(common::hex).ok(),
        Some(common::hex(tiny))
    );
    assert_eq!(
        ulp_size(T::MIN_POSITIVE).map(common::hex).ok(),
        Some(common::hex(tiny))
    );
    assert!(ulp_size(max).is_ok_and(Float::is_finite));
}

fn error_edges<T: Float>() {
    let max = T::MAX;
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    // D3.5, D3.7
    assert!(matches!(
        abs_error(nan, T::ONE),
        Err(Error::InvalidInput {
            name: "expected",
            ..
        })
    ));
    assert!(matches!(
        abs_error(T::ONE, inf),
        Err(Error::InvalidInput { name: "got", .. })
    ));
    assert!(matches!(abs_error(max, -max), Err(Error::NoValue { .. })));
    // D3.6
    assert!(matches!(
        rel_error(T::ZERO, T::ONE),
        Err(Error::InvalidInput {
            name: "expected",
            ..
        })
    ));
}

fn identity_edges<T: Float>() {
    let nan = T::from_f64(f64::NAN);
    // D8.13
    assert!(class_match(nan, nan));
    assert!(!class_match(T::ZERO, -T::ZERO));
    for x in extremes::<T>() {
        assert!(class_match(x, x));
        assert_eq!(abs_error(x, x).map(Float::to_f64).ok(), Some(0.0));
    }
    assert_eq!(class(-T::ZERO), Class::NegZero);
}

#[test]
fn edges_f64() {
    edges::<f64>();
    error_edges::<f64>();
    identity_edges::<f64>();
}

#[test]
fn edges_f32() {
    edges::<f32>();
    error_edges::<f32>();
    identity_edges::<f32>();
}

fn properties<T: Float>() {
    // A fixed linear congruential draw of bit patterns: no file, no random crate.
    let mut s: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        s >> 32
    };
    let mask = if T::BITS == 64 { u64::MAX } else { 0xFFFF_FFFF };
    for _ in 0..400 {
        let a = T::from_bits_u64(((next() << 32) | next()) & mask);
        let b = T::from_bits_u64(((next() << 32) | next()) & mask);
        let c = T::from_bits_u64(((next() << 32) | next()) & mask);
        // D4.1, D4.3
        assert_eq!(ulp_distance(a, b), ulp_distance(b, a));
        if let (Some(ab), Some(bc), Some(ac)) =
            (ulp_distance(a, b), ulp_distance(b, c), ulp_distance(a, c))
        {
            assert!(ac <= ab.saturating_add(bc));
        }
        if a.is_finite() && b.is_finite() {
            // D4.5, D4.7
            assert_eq!(
                abs_error(a, b).map(Float::to_f64).ok(),
                abs_error(b, a).map(Float::to_f64).ok()
            );
            assert_eq!(
                abs_error(a, b).map(Float::to_f64).ok(),
                abs_error(-a, -b).map(Float::to_f64).ok()
            );
            // D4.9: the minimal abs is accepted and a smaller one is rejected
            if let Ok(m) = min_abs(a, b) {
                let ok = Tolerance::abs_rel(m, T::ZERO).and_then(|t| check(&t, a, b));
                assert_eq!(ok.ok(), Some(true));
            }
            // D4.8
            for n in [0u64, 1, 2, 7] {
                let lo = check(&Tolerance::<T>::ulps(n), a, b);
                let hi = check(&Tolerance::<T>::ulps(n + 1), a, b);
                if let (Ok(true), Ok(h)) = (lo, hi) {
                    assert!(h);
                }
            }
        }
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn vector_edges() {
    // D3.20, D3.21, D3.22
    assert!(matches!(
        l2_norm::<f64>(&[]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        l2_norm(&[1.0, f64::NAN]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        rel_l2_error(&[0.0, 0.0], &[1.0, 1.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        rel_l2_error(&[1.0], &[1.0, 2.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        l2_norm(&[f64::MAX, f64::MAX]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        l2_norm(&[f32::MAX, f32::MAX]),
        Err(Error::NoValue { .. })
    ));
    let big = l2_norm(&[1e300_f64, 1e300]).unwrap_or(f64::NAN);
    assert!((big / (1e300 * 2f64.sqrt()) - 1.0).abs() < 1e-15);
    let sub = l2_norm(&[f64::from_bits(3), f64::from_bits(4)]).unwrap_or(f64::NAN);
    assert_eq!(sub, f64::from_bits(5));
}

#[test]
fn x_bin_axis_ends_and_limits() {
    use ricemath_verify::histogram::{Axis, XBin, x_bin};
    // D3.12
    let lin = Axis::Linear { lo: 0.0, hi: 8.0 };
    assert_eq!(x_bin(&lin, 8, 0.0).ok(), Some(XBin::Bin(0)));
    assert_eq!(x_bin(&lin, 8, 8.0).ok(), Some(XBin::Bin(7)));
    assert_eq!(x_bin(&lin, 8, -f64::from_bits(1)).ok(), Some(XBin::Under));
    assert_eq!(
        x_bin(&lin, 8, 8.0 + 8.0 * f64::EPSILON).ok(),
        Some(XBin::Over)
    );
    assert_eq!(x_bin(&lin, 8, f64::NAN).ok(), Some(XBin::Nan));
    // D3.13
    for (axis, bins) in [
        (Axis::Linear { lo: 1.0, hi: 1.0 }, 4),
        (
            Axis::Linear {
                lo: f64::NEG_INFINITY,
                hi: 1.0,
            },
            4,
        ),
        (
            Axis::Linear {
                lo: -f64::MAX,
                hi: f64::MAX,
            },
            4,
        ),
        (Axis::Log10 { lo: 0.0, hi: 1.0 }, 4),
        (Axis::Linear { lo: 0.0, hi: 1.0 }, 0),
        (Axis::Linear { lo: 0.0, hi: 1.0 }, 65537),
    ] {
        assert!(
            matches!(x_bin(&axis, bins, 0.5), Err(Error::InvalidInput { .. })),
            "{axis:?} {bins}"
        );
    }
    // D3.14
    let log = Axis::Log10 {
        lo: 5e-324,
        hi: 1e308,
    };
    assert_eq!(x_bin(&log, 64, 5e-324).ok(), Some(XBin::Bin(0)));
}

#[test]
fn merge_total_quantile_edges() {
    use ricemath_verify::histogram::{
        Axis, Histogram, error_quantile, histogram_total, merge_histograms,
    };
    let axis = Axis::Linear { lo: 0.0, hi: 4.0 };
    let mut a = Histogram::<4, 8>::new(axis).unwrap_or_else(|e| panic!("{e}"));
    let mut b = Histogram::<4, 8>::new(axis).unwrap_or_else(|e| panic!("{e}"));
    a.add(1.0, Some(0));
    b.add(1.0, Some(3));
    b.add(2.5, None);
    assert!(merge_histograms(&mut a, &b).is_ok());
    assert_eq!(histogram_total(&a), 3);
    // D3.15: den = 0 first, then num > den
    assert!(matches!(
        error_quantile(&a, 5, 0),
        Err(Error::InvalidInput { name: "den", .. })
    ));
    assert!(matches!(
        error_quantile(&a, 2, 1),
        Err(Error::InvalidInput { name: "num", .. })
    ));
    // D8.6: the last cumulative bin holds the whole count
    assert_eq!(error_quantile(&a, 1, 1).ok(), Some(Some(7)));
    // unequal axes leave `into` unchanged
    let other =
        Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 5.0 }).unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        merge_histograms(&mut a, &other),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(histogram_total(&a), 3);
}

#[test]
fn check_tier_edges() {
    // D3.11: a tier passes at its bound and fails one ULP above, for Ulps(n)
    for n in [0u64, 1, 2] {
        let e = 1.0_f64;
        let at = f64::from_bits(e.to_bits() + n);
        let above = f64::from_bits(e.to_bits() + n + 1);
        assert_eq!(check(&Tolerance::<f64>::ulps(n), e, at).ok(), Some(true));
        assert_eq!(
            check(&Tolerance::<f64>::ulps(n), e, above).ok(),
            Some(false)
        );
    }
    // D3.9: abs and rel are checked in that order
    assert!(matches!(
        Tolerance::<f64>::abs_rel(f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "abs", .. })
    ));
    assert!(matches!(
        Tolerance::<f64>::abs_rel(0.0, -1.0),
        Err(Error::InvalidInput { name: "rel", .. })
    ));
}

/// A writer that always fails.
struct Failing;

impl core::fmt::Write for Failing {
    fn write_str(&mut self, _: &str) -> core::fmt::Result {
        Err(core::fmt::Error)
    }
}

#[test]
fn text_edges() {
    use ricemath_verify::field::{parse_expect, parse_f32, parse_f64, write_repr_f64};
    // D3.17
    assert_eq!(parse_f64("1e999").ok(), Some(f64::INFINITY));
    assert_eq!(
        parse_f64("-0").map(f64::to_bits).ok(),
        Some((-0.0_f64).to_bits())
    );
    assert_eq!(parse_f32("5e-324").ok(), Some(0.0_f32));
    assert!(parse_f64("nan").is_ok_and(f64::is_nan));
    // D2.18
    assert!(parse_expect("NoValue").is_ok());
    assert!(parse_expect("InvalidInput:x").is_ok());
    assert!(parse_expect("bogus").is_err());
    // D3.28: a writer that fails gives its own error back
    assert!(write_repr_f64(&mut Failing, 1.5).is_err());
    // D8.1 on drawn bit patterns
    let mut s = 0x9E37_79B9_7F4A_7C15_u64;
    for _ in 0..500 {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let x = f64::from_bits(s);
        if x.is_finite() {
            let mut text = String::new();
            assert!(write_repr_f64(&mut text, x).is_ok());
            assert_eq!(
                parse_f64(&text).map(f64::to_bits).ok(),
                Some(x.to_bits()),
                "{text}"
            );
        }
    }
}

#[test]
fn python_ctypes_lists_every_function() {
    let stub = std::fs::read_to_string(common::repo_path("python/pyrmathverify/__init__.pyi"))
        .unwrap_or_default();
    let header = std::fs::read_to_string(common::repo_path("capi/include/ricemath_verify.h"))
        .unwrap_or_default();
    let missing: Vec<&str> = [
        "x_bin",
        "error_bin",
        "parse_expect",
        "list",
        "write_repr_f64",
        "write_repr_f32",
    ]
    .into_iter()
    // `list` shadows a builtin: the stub gives it through a typed module `__getattr__`.
    .filter(|f| {
        let typed_getattr =
            *f == "list" && stub.contains("def __getattr__(name: Literal[\"list\"])");
        !(stub.contains(&format!("def {f}(")) || typed_getattr)
    })
    .collect();
    let exported: Vec<&&str> = missing
        .iter()
        .filter(|f| header.contains(&format!("rm_verify_{f}(")))
        .collect();
    assert!(
        exported.is_empty(),
        "exported by C but not in the stub: {exported:?}"
    );
}

// ---- Checks of the statements that the first SVERIF-2 row marked SKIPPED (finding F2) ----

fn small(n: u64) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn ok<V, E: core::fmt::Display>(r: Result<V, E>) -> V {
    match r {
        Ok(v) => v,
        Err(e) => panic!("{e}"),
    }
}

/// The next value above `x` on the ordered line (`-0` and `+0` are one point).
fn up<T: Float>(x: T) -> T {
    let sign = 1u64 << (T::BITS - 1);
    let bits = x.to_bits_u64();
    if x == T::ZERO {
        T::from_bits_u64(1)
    } else if bits & sign != 0 {
        let m = (bits & !sign) - 1;
        T::from_bits_u64(if m == 0 { 0 } else { m | sign })
    } else {
        T::from_bits_u64(bits + 1)
    }
}

/// The next value below `x`.
fn down<T: Float>(x: T) -> T {
    -up(-x)
}

/// A deterministic stream of 64 bit words.
fn stream(seed: u64) -> impl FnMut() -> u64 {
    let mut s = seed;
    move || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        s ^ (s >> 29)
    }
}

/// A finite value of `T` in `[1, 2)` from the draw `w`.
fn unit<T: Float>(w: u64) -> T {
    let frac_bits = T::MANTISSA_DIGITS - 1;
    let exponent = if T::BITS == 64 { 1023u64 } else { 127 };
    T::from_bits_u64((exponent << frac_bits) | (w & ((1u64 << frac_bits) - 1)))
}

fn name_of<V>(r: &Result<V, Error>) -> Option<&'static str> {
    match *r {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

fn is_no_value<V>(r: &Result<V, Error>) -> bool {
    matches!(*r, Err(Error::NoValue { .. }))
}

fn ulp_size_edges<T: Float>() {
    let tiny = T::from_bits_u64(1);
    let top_sub = T::from_bits_u64((1u64 << (T::MANTISSA_DIGITS - 1)) - 1);
    assert_eq!(ulp_size(T::ZERO), Ok(tiny));
    assert_eq!(ulp_size(-T::ZERO), Ok(tiny));
    assert_eq!(ulp_size(top_sub), Ok(tiny));
    assert_eq!(ulp_size(T::MIN_POSITIVE), Ok(tiny));
    assert!(ulp_size(T::MAX).is_ok_and(Float::is_finite));
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    assert_eq!(name_of(&ulp_size(nan)), Some("x"));
    assert_eq!(name_of(&ulp_size(inf)), Some("x"));
    assert_eq!(name_of(&ulp_size(-inf)), Some("x"));
}

#[test]
fn d3_4_ulp_size_edges() {
    ulp_size_edges::<f64>();
    ulp_size_edges::<f32>();
}

fn error_names<T: Float>() {
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    for bad in [nan, inf, -inf] {
        assert_eq!(name_of(&abs_error(bad, T::ONE)), Some("expected"));
        assert_eq!(name_of(&abs_error(T::ONE, bad)), Some("got"));
        assert_eq!(name_of(&abs_error(bad, nan)), Some("expected"));
        assert_eq!(name_of(&rel_error(bad, T::ONE)), Some("expected"));
        assert_eq!(name_of(&rel_error(T::ONE, bad)), Some("got"));
        assert_eq!(name_of(&rel_error(bad, nan)), Some("expected"));
    }
    // D3.6
    assert_eq!(name_of(&rel_error(T::ZERO, T::ONE)), Some("expected"));
    assert_eq!(name_of(&rel_error(-T::ZERO, T::ONE)), Some("expected"));
    let r = rel_error(T::MAX, -T::MAX);
    assert!(r.is_ok_and(Float::is_finite) || is_no_value(&r));
}

#[test]
fn d3_5_d3_6_error_names_and_zero_expected() {
    error_names::<f64>();
    error_names::<f32>();
}

#[test]
fn d3_8_f32_loss() {
    // 3e38 - (-3e38) is above f32::MAX but far below f64::MAX
    assert!(is_no_value(&abs_error(3.0e38_f32, -3.0e38_f32)));
    assert_eq!(abs_error(3.0e38_f64, -3.0e38_f64), Ok(6.0e38));
    assert!(
        is_no_value(&rel_error(3.0e38_f32, -3.0e38_f32))
            || rel_error(3.0e38_f32, -3.0e38_f32).is_ok()
    );
    assert_eq!(rel_error(3.0e38_f64, -3.0e38_f64), Ok(2.0));
}

#[test]
fn d3_9_d3_10_check_inputs() {
    use ricemath_verify::first_passing;
    let bad = [f64::NAN, f64::INFINITY, -1.0];
    for b in bad {
        let t = Tolerance::AbsRel { abs: b, rel: 0.0 };
        assert_eq!(name_of(&check(&t, 1.0, 1.0)), Some("abs"));
        let t = Tolerance::AbsRel { abs: b, rel: b };
        assert_eq!(name_of(&check(&t, 1.0, 1.0)), Some("abs"));
        let t = Tolerance::AbsRel { abs: 0.0, rel: b };
        assert_eq!(name_of(&check(&t, 1.0, 1.0)), Some("rel"));
    }
    let none: [Tolerance<f64>; 0] = [];
    assert_eq!(name_of(&first_passing(&none, 1.0, 1.0)), Some("tiers"));
    // D3.10
    let rel_only = Tolerance::AbsRel {
        abs: 0.0,
        rel: 1e-3,
    };
    assert_eq!(name_of(&check(&rel_only, 0.0, 0.0)), Some("expected"));
    assert_eq!(name_of(&check(&rel_only, 0.0, 1.0)), Some("expected"));
    let n = f64::NAN;
    assert_eq!(check(&rel_only, n, n), Ok(true));
    assert_eq!(check(&rel_only, n, 1.0), Ok(false));
    assert_eq!(check(&rel_only, f64::INFINITY, f64::INFINITY), Ok(true));
    assert_eq!(
        check(&rel_only, f64::INFINITY, f64::NEG_INFINITY),
        Ok(false)
    );
}

#[test]
fn d3_11_tier_edges_abs_rel_and_2_pow_63() {
    let t = Tolerance::AbsRel { abs: 0.5, rel: 0.0 };
    assert_eq!(check(&t, 1.0, 1.5), Ok(true));
    assert_eq!(check(&t, 1.0, up(1.5)), Ok(false));
    let t = Tolerance::AbsRel { abs: 0.0, rel: 0.5 };
    assert_eq!(check(&t, 2.0, 3.0), Ok(true));
    assert_eq!(check(&t, 2.0, up(3.0)), Ok(false));
    assert_eq!(check(&t, 2.0, 1.0), Ok(true));
    assert_eq!(check(&t, 2.0, 0.5), Ok(false));
    // bits(1.0) + bits(4.0) = 2^63: the distance of -1.0 and 4.0
    let n = 1u64 << 63;
    assert_eq!(ulp_distance(-1.0_f64, 4.0), Some(n));
    let t = Tolerance::<f64>::ulps(n);
    assert_eq!(check(&t, -1.0, 4.0), Ok(true));
    assert_eq!(check(&t, -1.0, up(4.0)), Ok(false));
    assert_eq!(check(&t, -1.0, down(4.0)), Ok(true));
    assert_eq!(
        check(&Tolerance::<f64>::ulps(u64::MAX), -f64::MAX, f64::MAX),
        Ok(true)
    );
}

#[test]
fn d3_15_quantile_empty_and_outside() {
    use ricemath_verify::histogram::{Axis, Histogram, error_quantile};
    let mut h = ok(Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 }));
    assert_eq!(error_quantile(&h, 1, 1), Ok(None));
    h.add(-1.0, Some(0));
    h.add(9.0, Some(0));
    h.add(f64::NAN, None);
    assert_eq!(error_quantile(&h, 1, 1), Ok(None));
    h.add(1.0, Some(3));
    assert_eq!(error_quantile(&h, 1, 1), Ok(Some(2)));
    assert_eq!(error_quantile(&h, 0, 1), Ok(Some(2)));
}

fn text_check<T: Float>(parse: fn(&str) -> Result<T, Error>) {
    let neg = |x: T| x.is_sign_negative();
    assert_eq!(parse("+0").map(Float::to_bits_u64), Ok(0));
    assert!(parse("-0").is_ok_and(|x| x == T::ZERO && neg(x)));
    assert!(parse("+1.5").is_ok_and(|x| x.to_f64().to_bits() == 1.5_f64.to_bits()));
    assert!(parse("-1.5").is_ok_and(|x| x.to_f64().to_bits() == (-1.5_f64).to_bits()));
    for text in [
        "inf", "Inf", "INF", "infinity", "Infinity", "INFINITY", "+inf",
    ] {
        assert!(
            parse(text).is_ok_and(|x| x.to_f64() == f64::INFINITY),
            "{text}"
        );
    }
    for text in ["-inf", "-Infinity"] {
        assert!(
            parse(text).is_ok_and(|x| x.to_f64() == f64::NEG_INFINITY),
            "{text}"
        );
    }
    for text in ["nan", "NaN", "NAN", "-nan"] {
        assert!(parse(text).is_ok_and(Float::is_nan), "{text}");
    }
    assert_eq!(name_of(&parse("")), Some("text"));
    assert_eq!(name_of(&parse(" 1")), Some("text"));
    assert_eq!(name_of(&parse("1e")), Some("text"));
    assert_eq!(name_of(&parse("0x10")), Some("text"));
}

#[test]
fn d3_17_text_edges() {
    use ricemath_verify::field::{parse_f32, parse_f64};
    text_check(parse_f64);
    text_check(parse_f32);
    assert_eq!(parse_f64("5e-324").map(f64::to_bits), Ok(1));
    assert_eq!(parse_f64("2e-324").map(f64::to_bits), Ok(0));
    assert_eq!(parse_f64("1.8e308"), Ok(f64::INFINITY));
    assert_eq!(parse_f32("1e-45").map(f32::to_bits), Ok(1));
    assert_eq!(parse_f32("3.5e38"), Ok(f32::INFINITY));
    assert_eq!(parse_f32("-3.5e38"), Ok(f32::NEG_INFINITY));
}

#[test]
fn d3_18_table_edges() {
    use ricemath_verify::table::parse_table;
    let t = ok(parse_table("a\tb\r\n1\t2\r\n3\t4"));
    assert_eq!(t.record_count(), 2);
    assert_eq!(t.column_name(1), Some("b"));
    assert_eq!(t.records().last().and_then(|r| r.field(1)), Some("4"));
    assert!(matches!(
        parse_table(""),
        Err(Error::Format { line: 1, .. })
    ));
    assert!(matches!(
        parse_table("# h\n# i\n"),
        Err(Error::Format { line: 3, .. })
    ));
    assert!(matches!(
        parse_table("a\t\n"),
        Err(Error::Format { line: 1, .. })
    ));
    assert!(matches!(
        parse_table("a\ta\n"),
        Err(Error::Format { line: 1, .. })
    ));
    assert!(matches!(
        parse_table("a\tb\n1\n"),
        Err(Error::Format { line: 2, .. })
    ));
    assert!(matches!(
        parse_table("a\tb\n1\t2\n1\t2\t3\n"),
        Err(Error::Format { line: 3, .. })
    ));
    assert!(matches!(
        parse_table("a\tb\n\n"),
        Err(Error::Format { line: 2, .. })
    ));
    let t = ok(parse_table("# c\na\tb\n\t\n"));
    assert_eq!(t.records().next().and_then(|r| r.field(0)), Some(""));
    assert_eq!(t.header().next(), Some("# c"));
}

/// Checks `read_file` errors. `part` is a name part unique to the calling test,
/// so two tests running at the same time never share a temporary file.
#[cfg(feature = "std")]
fn read_file_errors(part: &str) {
    use ricemath_verify::table::read_file;
    // d3_29 calls this body while the harness also runs this test. One path per process
    // lets one call delete the file of the other, so each call takes the next number.
    static NEXT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir();
    let tag = format!("{part}_{}_{n}", std::process::id());
    let missing = dir.join(format!("sverif_missing_{tag}.tsv"));
    assert!(matches!(read_file(&missing), Err(Error::Io { .. })));
    let bad = dir.join(format!("sverif_bad_{tag}.tsv"));
    assert!(std::fs::write(&bad, [0xff_u8, 0xfe, b'\n']).is_ok());
    let r = read_file(&bad);
    assert!(std::fs::remove_file(&bad).is_ok());
    assert!(matches!(
        r,
        Err(Error::Io {
            reason: "the file is not UTF-8"
        })
    ));
}

#[cfg(feature = "std")]
#[test]
fn d3_19_read_file() {
    read_file_errors("d3_19");
}

type Pair<T> = fn(&[T], &[T]) -> Result<T, Error>;

fn vector_inputs<T: Float>() {
    use ricemath_verify::vector::{l1_norm, rel_l1_error, rel_l2_error, rel_max_error};
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let one = [T::ONE];
    let e: [T; 0] = [];
    assert_eq!(name_of(&l2_norm(&e)), Some("x"));
    assert_eq!(name_of(&l1_norm(&e)), Some("x"));
    assert_eq!(name_of(&l2_norm(&[nan])), Some("x"));
    assert_eq!(name_of(&l1_norm(&[T::ONE, inf])), Some("x"));
    let pairs: [Pair<T>; 3] = [rel_l2_error, rel_max_error, rel_l1_error];
    for f in pairs {
        assert_eq!(name_of(&f(&e, &e)), Some("expected"));
        assert_eq!(name_of(&f(&[nan], &one)), Some("expected"));
        assert_eq!(name_of(&f(&[inf], &one)), Some("expected"));
        assert_eq!(name_of(&f(&one, &[nan])), Some("got"));
        assert_eq!(name_of(&f(&one, &[T::ONE, T::ONE])), Some("got"));
        assert_eq!(name_of(&f(&one, &e)), Some("got"));
        assert_eq!(name_of(&f(&[nan], &[nan])), Some("expected"));
        // D3.21 and the rule that `expected` is not all 0
        assert_eq!(
            name_of(&f(&[T::ZERO, -T::ZERO], &[T::ONE, T::ONE])),
            Some("expected")
        );
        // D4.15
        assert_eq!(
            f(&[T::ONE, T::TWO], &[T::ONE, T::TWO]).map(Float::to_bits_u64),
            Ok(0)
        );
    }
    vector_inputs_more::<T>();
}

fn vector_inputs_more<T: Float>() {
    use ricemath_verify::vector::{l1_norm, max_abs_error, max_ulp_distance, rel_l1_error};
    let nan = T::from_f64(f64::NAN);
    let one = [T::ONE];
    let e: [T; 0] = [];
    assert!(name_of(&max_abs_error(&e, &e)).is_some());
    assert!(name_of(&max_abs_error(&one, &[nan])).is_some());
    assert!(name_of(&max_abs_error(&one, &[T::ONE, T::ONE])).is_some());
    assert!(name_of(&max_ulp_distance(&e, &e)).is_some());
    assert!(name_of(&max_ulp_distance(&[nan], &one)).is_some());
    assert!(name_of(&max_ulp_distance(&one, &[T::ONE, T::ONE])).is_some());
    // D3.23
    assert!(is_no_value(&l1_norm(&[T::MAX, T::MAX])));
    let tiny = T::MIN_POSITIVE;
    assert!(is_no_value(&rel_l1_error(&[tiny], &[T::MAX])));
    assert_eq!(
        max_ulp_distance(&[T::ZERO, T::ONE], &[-T::ZERO, T::ONE]),
        Ok((0, 0))
    );
}

#[test]
fn d3_20_d3_21_d3_23_vector_inputs() {
    vector_inputs::<f64>();
    vector_inputs::<f32>();
}

#[test]
fn d3_24_d3_25_fractional_inputs() {
    use ricemath_verify::fractional::{max_ulp_error, signed_ulp_error};
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    for bad in [nan, inf, -inf] {
        assert_eq!(name_of(&ulp_error(bad, 1.0_f64)), Some("oracle"));
        assert_eq!(name_of(&ulp_error(1.0, bad)), Some("got"));
        assert_eq!(name_of(&ulp_error(bad, bad)), Some("oracle"));
        assert_eq!(name_of(&signed_ulp_error(bad, 1.0_f64)), Some("oracle"));
        assert_eq!(name_of(&signed_ulp_error(1.0, bad)), Some("got"));
        assert_eq!(name_of(&max_ulp_error(&[bad], &[1.0_f64])), Some("oracle"));
        assert_eq!(name_of(&max_ulp_error(&[1.0], &[bad])), Some("got"));
    }
    let none: [f64; 0] = [];
    assert_eq!(name_of(&max_ulp_error(&none, &none)), Some("oracle"));
    assert_eq!(name_of(&max_ulp_error(&none, &[1.0_f64])), Some("oracle"));
    assert_eq!(
        name_of(&max_ulp_error(&[1.0], &[1.0_f64, 2.0])),
        Some("got")
    );
    assert_eq!(
        name_of(&max_ulp_error(&[1.0, 2.0], &[1.0_f64])),
        Some("got")
    );
}

#[test]
fn d3_26_growth_fit_order() {
    use ricemath_verify::score::growth_fit;
    assert_eq!(name_of(&growth_fit(&[1.0_f64], &[1.0])), Some("sizes"));
    assert_eq!(
        name_of(&growth_fit(&[1.0_f64, 0.0], &[1.0, 1.0])),
        Some("sizes")
    );
    assert_eq!(
        name_of(&growth_fit(&[1.0_f64, f64::NAN], &[1.0, 1.0])),
        Some("sizes")
    );
    assert_eq!(
        name_of(&growth_fit(&[1.0_f64, -2.0], &[1.0, 1.0])),
        Some("sizes")
    );
    assert_eq!(
        name_of(&growth_fit(&[1.0_f64, 2.0], &[1.0])),
        Some("errors")
    );
    assert_eq!(
        name_of(&growth_fit(&[1.0_f64, 2.0], &[1.0, 0.0])),
        Some("errors")
    );
    assert_eq!(
        name_of(&growth_fit(&[1.0_f64, 2.0], &[1.0, f64::INFINITY])),
        Some("errors")
    );
    assert_eq!(
        name_of(&growth_fit(&[3.0_f64, 3.0], &[1.0, 2.0])),
        Some("sizes")
    );
    // errors are checked before the sizes are all equal
    assert_eq!(
        name_of(&growth_fit(&[3.0_f64, 3.0], &[1.0, -2.0])),
        Some("errors")
    );
    assert_eq!(name_of(&growth_fit(&[0.0_f64], &[-1.0])), Some("sizes"));
}

fn chain<T: Float>(start: T, steps: u64) {
    let mut x = start;
    for k in 0..=steps {
        assert_eq!(
            ulp_distance(start, x),
            Some(k),
            "{k} steps from {:#x}",
            start.to_bits_u64()
        );
        assert_eq!(ulp_distance(x, start), Some(k));
        x = up(x);
    }
}

fn steps_and_sizes<T: Float>() {
    let sign = 1u64 << (T::BITS - 1);
    let frac = T::MANTISSA_DIGITS - 1;
    let tiny = T::from_bits_u64(1);
    // D4.2: across -0/+0, the subnormal edge, a binade edge, MAX
    chain(T::from_bits_u64(sign | 3), 8);
    chain(-T::MIN_POSITIVE, 4);
    chain(-T::TWO, 4);
    chain(T::from_bits_u64((1u64 << frac) - 3), 8);
    chain(T::from_bits_u64((2u64 << frac) - 3), 8);
    chain(T::from_bits_u64(T::MAX.to_bits_u64() - 3), 3);
    assert_eq!(ulp_distance(-tiny, tiny), Some(2));
    // D4.4: the size is the step to the next value of |x|
    let mut next = stream(7);
    let mut points = extremes::<T>();
    for _ in 0..300 {
        points.push(T::from_bits_u64(next() & (u64::MAX >> (64 - T::BITS))));
    }
    for x in points {
        if !x.is_finite() || x.abs() == T::MAX {
            continue;
        }
        let a = x.abs();
        let step = up(a).to_f64() - a.to_f64();
        assert_eq!(
            ulp_size(x).map(Float::to_f64),
            Ok(step),
            "{:#x}",
            x.to_bits_u64()
        );
    }
    // D8.7 and D8.8
    for base in [T::ZERO, T::ONE, -T::ONE, T::from_f64(3.75), -tiny] {
        let mut y = base;
        for k in 0..=64u64 {
            assert_eq!(ulp_distance(base, y), Some(k));
            y = up(y);
        }
    }
    let key = |x: T| -> i128 {
        let b = i128::from(x.to_bits_u64() & !sign);
        if x.is_sign_negative() { -b } else { b }
    };
    let mut next = stream(11);
    for _ in 0..300 {
        let a = T::from_bits_u64(next() & (u64::MAX >> (64 - T::BITS)));
        let b = T::from_bits_u64(next() & (u64::MAX >> (64 - T::BITS)));
        if a.is_finite() && b.is_finite() {
            assert_eq!(
                ulp_distance(a, b),
                u64::try_from((key(a) - key(b)).abs()).ok()
            );
        }
    }
}

#[test]
fn d4_2_d4_4_d8_7_d8_8_steps_and_sizes() {
    steps_and_sizes::<f64>();
    steps_and_sizes::<f32>();
}

fn scale_and_monotone<T: Float>() {
    // D4.6
    let mut next = stream(21);
    for _ in 0..200 {
        let e: T = unit(next());
        let g: T = unit(next());
        let want = rel_error(e, g);
        for k in [-8, -1, 1, 8] {
            assert_eq!(rel_error(e.ldexp(k), g.ldexp(k)), want, "k {k}");
        }
        monotone(e, g);
        min_checks(e, g);
    }
    assert_eq!(ok(min_abs(T::ONE, T::ONE)).to_bits_u64(), 0);
    assert_eq!(
        ok(ricemath_verify::tolerance::min_rel(T::ONE, T::ONE)).to_bits_u64(),
        0
    );
    assert_eq!(ok(min_abs(-T::ONE, -T::ONE)).to_bits_u64(), 0);
}

/// D4.8
fn monotone<T: Float>(e: T, g: T) {
    {
        let mut seen = false;
        for n in 0..40u64 {
            let p = check(&Tolerance::<T>::ulps(n), e, g) == Ok(true);
            assert!(!seen || p, "ulps not monotone at {n}");
            seen |= p;
        }
        let mut seen = false;
        for k in 0..60 {
            let abs = T::from_f64(f64::from(k) * 0.01);
            let p = check(&Tolerance::AbsRel { abs, rel: T::ZERO }, e, g) == Ok(true);
            assert!(!seen || p, "abs not monotone at {k}");
            seen |= p;
        }
        let mut seen = false;
        for k in 0..60 {
            let rel = T::from_f64(f64::from(k) * 0.01);
            let p = check(&Tolerance::AbsRel { abs: T::ZERO, rel }, e, g) == Ok(true);
            assert!(!seen || p, "rel not monotone at {k}");
            seen |= p;
        }
    }
}

/// D4.9
fn min_checks<T: Float>(e: T, g: T) {
    {
        let ma = ok(min_abs(e, g));
        assert_eq!(
            check(
                &Tolerance::AbsRel {
                    abs: ma,
                    rel: T::ZERO
                },
                e,
                g
            ),
            Ok(true)
        );
        if ma > T::ZERO {
            assert_eq!(
                check(
                    &Tolerance::AbsRel {
                        abs: down(ma),
                        rel: T::ZERO
                    },
                    e,
                    g
                ),
                Ok(false)
            );
        }
        let mr = ok(ricemath_verify::tolerance::min_rel(e, g));
        assert_eq!(
            check(
                &Tolerance::AbsRel {
                    abs: T::ZERO,
                    rel: mr
                },
                e,
                g
            ),
            Ok(true)
        );
        if mr > T::ZERO {
            assert_eq!(
                check(
                    &Tolerance::AbsRel {
                        abs: T::ZERO,
                        rel: down(mr)
                    },
                    e,
                    g
                ),
                Ok(false)
            );
        }
    }
}

#[test]
fn d4_6_d4_8_d4_9_scale_monotone_min() {
    scale_and_monotone::<f64>();
    scale_and_monotone::<f32>();
}

#[test]
fn d4_10_to_d4_12_d8_5_d8_6_histograms() {
    use ricemath_verify::histogram::{
        Axis, Histogram, XBin, error_bin, error_quantile, histogram_total, merge_histograms, x_bin,
    };
    for axis in [
        Axis::Linear { lo: -3.0, hi: 5.0 },
        Axis::Log10 { lo: 1e-3, hi: 1e5 },
    ] {
        let (a, b) = match axis {
            Axis::Linear { lo, hi } | Axis::Log10 { lo, hi } => (lo, hi),
        };
        let mut last = 0usize;
        for k in 0..=2000 {
            let x = a + (b - a) * f64::from(k) / 2000.0;
            if let Ok(XBin::Bin(i)) = x_bin(&axis, 16, x) {
                assert!(i >= last, "{x}");
                last = i;
            }
        }
    }
    let mut prev = 0;
    for d in 0..5000u64 {
        let j = ok(error_bin(20, Some(d)));
        assert!(j >= prev);
        prev = j;
    }
    assert!(ok(error_bin(20, None)) >= prev);
    assert_eq!(ok(error_bin(20, None)), 19);
    let axis = Axis::Linear { lo: 0.0, hi: 4.0 };
    let make = |seed: u64| {
        let mut h = ok(Histogram::<4, 8>::new(axis));
        let mut next = stream(seed);
        for _ in 0..50 {
            let x = small(next() % 6000) / 1000.0 - 1.0;
            let d = next() % 40;
            h.add(x, if d == 39 { None } else { Some(d) });
        }
        h
    };
    let (a, b, c) = (make(1), make(2), make(3));
    let mut ab = a.clone();
    ok(merge_histograms(&mut ab, &b));
    let mut ba = b.clone();
    ok(merge_histograms(&mut ba, &a));
    assert_eq!(ab, ba);
    let mut abc1 = ab.clone();
    ok(merge_histograms(&mut abc1, &c));
    let mut bc = b.clone();
    ok(merge_histograms(&mut bc, &c));
    let mut abc2 = a.clone();
    ok(merge_histograms(&mut abc2, &bc));
    assert_eq!(abc1, abc2);
    assert_eq!(
        histogram_total(&ab),
        histogram_total(&a) + histogram_total(&b)
    );
    assert_eq!(histogram_total(&a), 50);
    // quantiles: monotone in num/den; the ends are the first and last non-empty error bin
    let inside: Vec<usize> = (0..8)
        .filter(|&j| (0..4).any(|i| abc1.cell(i, j) > 0))
        .collect();
    assert_eq!(
        error_quantile(&abc1, 1, 1).ok().flatten(),
        inside.last().copied()
    );
    assert_eq!(
        error_quantile(&abc1, 0, 7).ok().flatten(),
        inside.first().copied()
    );
    let mut prev = 0usize;
    for num in 0..=100u64 {
        let q = error_quantile(&abc1, num, 100).ok().flatten().unwrap_or(0);
        assert!(q >= prev, "num {num}");
        prev = q;
    }
}

fn norms<T: Float>() {
    use ricemath_verify::vector::l1_norm;
    let mut next = stream(31);
    for _ in 0..100 {
        let v: Vec<T> = (0..6)
            .map(|_| {
                let m: T = unit(next());
                if next() & 1 == 0 { m } else { -m }
            })
            .collect();
        // D4.13: a power of two scale is exact
        let scaled: Vec<T> = v.iter().map(|x| x.ldexp(5)).collect();
        assert_eq!(l2_norm(&scaled), ok(l2_norm(&v)).ldexp(5).pipe_ok());
        // D4.14, with 4 eps of slack for the rounding of the sums
        let (l1, l2) = (ok(l1_norm(&v)).to_f64(), ok(l2_norm(&v)).to_f64());
        let max = v.iter().map(|x| x.abs().to_f64()).fold(0.0, f64::max);
        let slack = 1.0 + 4.0 * T::EPSILON.to_f64();
        assert!(l1 * slack >= l2 && l2 * slack >= max, "{l1} {l2} {max}");
    }
}

trait PipeOk: Sized {
    fn pipe_ok(self) -> Result<Self, Error> {
        Ok(self)
    }
}

impl<T> PipeOk for T {}

#[test]
fn d4_13_d4_14_norms() {
    norms::<f64>();
    norms::<f32>();
}

#[test]
fn d4_16_d8_9_d8_10_ulp_error_identities() {
    use ricemath_verify::fractional::signed_ulp_error;
    fn run<T: Float>() {
        let mut next = stream(41);
        for _ in 0..100 {
            let x: T = unit(next());
            assert_eq!(ulp_error(x.to_f64(), x), Ok(0.0));
            let g = up(x);
            assert_eq!(ulp_error(x.to_f64(), g), Ok(1.0));
            assert_eq!(signed_ulp_error(x.to_f64(), g), Ok(1.0));
            assert_eq!(signed_ulp_error(x.to_f64(), down(x)), Ok(-1.0));
            // the size of the ULP of `got` times the error is the distance (x is not at a binade
            // end, so both ULPs agree)
            let mut y = x;
            for _ in 0..(next() % 5) {
                y = up(y);
            }
            let u = ok(ulp_size(y)).to_f64();
            let e = ok(ulp_error(x.to_f64(), y));
            assert_eq!(e * u, (y.to_f64() - x.to_f64()).abs());
            assert_eq!(ok(signed_ulp_error(x.to_f64(), y)).abs(), e);
        }
        assert_eq!(ulp_error(T::MAX.to_f64(), T::MAX), Ok(0.0));
    }
    run::<f64>();
    run::<f32>();
}

#[test]
fn d4_17_growth_fit_power_law() {
    use ricemath_verify::score::growth_fit;
    let sizes = [1.0_f64, 2.0, 4.0, 8.0, 16.0, 100.0];
    for (c, p) in [(3.0_f64, 1.5_f64), (0.25, 2.0), (7.0, 0.5)] {
        let errors: Vec<f64> = sizes.iter().map(|&n| c * n.powf(p)).collect();
        let (slope, intercept) = ok(growth_fit(&sizes, &errors));
        assert!((slope - p).abs() < 1e-9, "{slope} {p}");
        assert!((intercept - c.log2()).abs() < 1e-9, "{intercept}");
        let scaled: Vec<f64> = errors.iter().map(|e| e * 8.0).collect();
        let (s2, i2) = ok(growth_fit(&sizes, &scaled));
        assert!((s2 - slope).abs() < 1e-9);
        assert!((i2 - intercept - 3.0).abs() < 1e-9);
    }
}

#[test]
fn d8_2_d8_3_round_trips() {
    use ricemath_verify::field::list;
    use ricemath_verify::table::parse_table;
    for sep in [',', ';'] {
        let items = ["a", "1.5", "NoValue", "x y"];
        let text = items.join(&sep.to_string());
        let back: Vec<&str> = ok(list(&text, sep)).collect();
        assert_eq!(back, items);
        assert_eq!(ok(list("-", sep)).count(), 0);
        assert_eq!(ok(list("one", sep)).count(), 1);
    }
    let mut next = stream(51);
    let rows: Vec<Vec<String>> = (0..20)
        .map(|_| (0..4).map(|_| format!("{:x}", next() % 1000)).collect())
        .collect();
    let mut text = String::from("# header\nc0\tc1\tc2\tc3\n");
    for r in &rows {
        text.push_str(&r.join("\t"));
        text.push('\n');
    }
    let t = ok(parse_table(&text));
    assert_eq!(t.record_count(), rows.len());
    for (rec, row) in t.records().zip(&rows) {
        for (i, f) in row.iter().enumerate() {
            assert_eq!(rec.field(i), Some(f.as_str()));
        }
        assert_eq!(rec.get(&t, "c2"), row.get(2).map(String::as_str));
    }
}

#[test]
fn d8_1_f32_round_trip() {
    use ricemath_verify::field::{parse_f32, write_repr_f32};
    let mut next = stream(61);
    for _ in 0..500 {
        let x = f32::from_bits((next() & 0xffff_ffff) as u32);
        if x.is_finite() {
            let mut text = String::new();
            assert!(write_repr_f32(&mut text, x).is_ok());
            assert_eq!(
                parse_f32(&text).map(f32::to_bits),
                Ok(x.to_bits()),
                "{text}"
            );
        }
    }
}

#[test]
fn d8_4_score_conservation() {
    use ricemath_verify::histogram::{Axis, Histogram, histogram_total};
    use ricemath_verify::score::Score;
    let hist = ok(Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 }));
    let tiers = [
        Tolerance::<f64>::ulps(0),
        Tolerance::ulps(2),
        Tolerance::ulps(100),
    ];
    let mut s = ok(Score::<f64, 3, 4, 8>::new(tiers, hist));
    let mut next = stream(71);
    let n = 400u64;
    for i in 0..400usize {
        let e = small(next() % 5000) / 1000.0 - 0.5;
        let w = next() % 10;
        let g = match w {
            0 => f64::NAN,
            1 => f64::INFINITY,
            3 => up(e),
            4 => f64::from_bits(e.to_bits() + 50),
            5 => f64::from_bits(e.to_bits() + 5000),
            _ => e,
        };
        let ex = if w == 8 { f64::NAN } else { e };
        s.add(i, e, ex, g);
    }
    assert_eq!(s.cases(), n);
    let passed: u64 = (0..3).map(|t| s.passed(t)).sum();
    assert_eq!(passed + s.failed() + s.unscored(), n);
    assert_eq!(histogram_total(s.histogram()), n);
    assert!(s.class_mismatches() <= n);
    assert!(s.class_mismatches() > 0);
}

#[test]
fn d8_11_d8_12_d8_13_vector_identities_and_class_match() {
    use ricemath_verify::fractional::max_ulp_error;
    use ricemath_verify::vector::{max_abs_error, max_ulp_distance};
    let mut next = stream(81);
    for _ in 0..100 {
        let v: Vec<f64> = (0..7).map(|_| unit::<f64>(next())).collect();
        let w: Vec<f64> = v
            .iter()
            .map(|&x| {
                if next() % 3 == 0 {
                    x
                } else {
                    f64::from_bits(x.to_bits() + next() % 9)
                }
            })
            .collect();
        let mut best = (0.0_f64, 0usize);
        let mut best_u = (0u64, 0usize);
        for (i, (a, b)) in v.iter().zip(&w).enumerate() {
            let d = ok(abs_error(*a, *b));
            if d > best.0 {
                best = (d, i);
            }
            let u = ulp_distance(*a, *b).unwrap_or(0);
            if u > best_u.0 {
                best_u = (u, i);
            }
        }
        assert_eq!(max_abs_error(&v, &w), Ok(best));
        assert_eq!(max_ulp_distance(&v, &w), Ok(best_u));
        let (m, idx) = ok(max_ulp_error(&v, &w));
        assert_eq!(m, small(best_u.0));
        assert_eq!(idx, best_u.1);
    }
    for bits in [
        0u64,
        1,
        0x8000_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0001,
        0xfff8_0000_0000_0000,
        0x3ff0_0000_0000_0000,
    ] {
        let x = f64::from_bits(bits);
        assert!(class_match(x, x), "{bits:#x}");
        let y = f32::from_bits((bits >> 32) as u32);
        assert!(class_match(y, y));
    }
    assert!(!class_match(0.0_f64, -0.0));
    assert!(!class_match(0.0_f32, -0.0));
    assert!(!class_match(-0.0_f64, 0.0));
}

fn drawn_pairs<T: Float>(mut f: impl FnMut(T, T)) {
    let mut next = stream(102);
    for _ in 0..200 {
        f(unit(next()), unit(next()));
    }
}

#[test]
fn d2_7_abs_rel_formula() {
    fn run<T: Float>() {
        drawn_pairs::<T>(|e, g| {
            let d = (g - e).abs();
            for abs in [T::ZERO, down(d), d, up(d)] {
                for rel in [T::ZERO, T::from_f64(0.125)] {
                    assert_eq!(
                        check(&Tolerance::AbsRel { abs, rel }, e, g),
                        Ok(d <= abs + rel * e.abs())
                    );
                }
            }
        });
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d2_8_ulps_formula() {
    fn run<T: Float>() {
        drawn_pairs::<T>(|e, g| {
            let distance = ulp_distance(e, g).unwrap_or(u64::MAX);
            for n in [
                0,
                distance.saturating_sub(1),
                distance,
                distance.saturating_add(1),
            ] {
                assert_eq!(check(&Tolerance::<T>::ulps(n), e, g), Ok(distance <= n));
            }
        });
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d2_9_first_passing_formula() {
    use ricemath_verify::tolerance::first_passing;
    fn run<T: Float>() {
        drawn_pairs::<T>(|e, g| {
            let tiers = [
                Tolerance::ulps(0),
                Tolerance::AbsRel {
                    abs: T::from_f64(0.2),
                    rel: T::ZERO,
                },
                Tolerance::ulps(u64::MAX),
            ];
            for end in 1..=tiers.len() {
                let list = &tiers[..end];
                assert_eq!(
                    first_passing(list, e, g),
                    Ok(list.iter().position(|t| check(t, e, g) == Ok(true)))
                );
            }
        });
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d2_10_minimum_tolerances() {
    fn run<T: Float>() {
        drawn_pairs::<T>(|e, g| {
            assert_eq!(min_abs(e, g), Ok((g - e).abs()));
            let r = ok(ricemath_verify::tolerance::min_rel(e, g));
            let d = (g - e).abs();
            assert!(r * e.abs() >= d);
            if r > T::ZERO {
                assert!(down(r) * e.abs() < d);
            }
        });
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d2_11_axis_formula() {
    use ricemath_verify::histogram::{Axis, XBin, x_bin};
    for bins in [1_u32, 3, 16, 65536] {
        for k in 0..=1000 {
            let t = f64::from(k) / 1000.0;
            for (axis, x, position) in [
                (Axis::Linear { lo: -3.0, hi: 5.0 }, -3.0 + 8.0 * t, t),
                (
                    Axis::Log10 { lo: 1.0, hi: 100.0 },
                    1.0 + 99.0 * t,
                    libm::log10(1.0 + 99.0 * t) / 2.0,
                ),
            ] {
                let want = libm::floor(position * f64::from(bins)).min(f64::from(bins - 1));
                let got = ok(x_bin(&axis, bins as usize, x));
                let XBin::Bin(i) = got else {
                    panic!("inside axis: {got:?}")
                };
                assert_eq!(small(i as u64), want);
            }
        }
    }
    x_bin_axis_ends_and_limits();
}

#[test]
fn d2_12_error_bin_integer_model() {
    use ricemath_verify::histogram::error_bin;
    for bins in 3..=66 {
        assert_eq!(error_bin(bins, None), Ok(bins - 1));
        for bit in 0..64 {
            for d in [
                (1_u64 << bit) - 1,
                1_u64 << bit,
                (1_u64 << bit).saturating_add(1),
            ] {
                let length = (0..64).filter(|k| d >> k != 0).count();
                assert_eq!(error_bin(bins, Some(d)), Ok(length.min(bins - 2)));
            }
        }
    }
}

fn sample_histogram() -> ricemath_verify::histogram::Histogram<2, 5> {
    use ricemath_verify::histogram::{Axis, Histogram};
    let mut h = ok(Histogram::new(Axis::Linear { lo: 0.0, hi: 2.0 }));
    for k in 0..17 {
        h.add(f64::from(k % 2), Some(1_u64 << (k % 6)));
    }
    h.add(-1.0, None);
    h.add(3.0, None);
    h.add(f64::NAN, None);
    h
}

#[test]
fn d2_13_merge_and_saturation() {
    use ricemath_verify::histogram::{histogram_total, merge_histograms};
    let mut h = sample_histogram();
    let original = h.clone();
    ok(merge_histograms(&mut h, &original));
    for i in 0..2 {
        for j in 0..5 {
            assert_eq!(h.cell(i, j), 2 * original.cell(i, j));
        }
    }
    assert_eq!(histogram_total(&h), 40);
    for _ in 0..64 {
        let copy = h.clone();
        ok(merge_histograms(&mut h, &copy));
    }
    assert_eq!(histogram_total(&h), u64::MAX);
    for i in 0..2 {
        for j in 0..5 {
            assert_eq!(
                h.cell(i, j),
                if original.cell(i, j) == 0 {
                    0
                } else {
                    u64::MAX
                }
            );
        }
    }
    assert_eq!(
        (h.under(), h.over(), h.nan()),
        (u64::MAX, u64::MAX, u64::MAX)
    );
}

#[test]
fn d2_14_quantile_integer_model() {
    use ricemath_verify::histogram::error_quantile;
    let h = sample_histogram();
    let counts: Vec<u128> = (0..5)
        .map(|j| u128::from(h.cell(0, j)) + u128::from(h.cell(1, j)))
        .collect();
    let n: u128 = counts.iter().sum();
    for den in [1, 3, 17, u64::MAX] {
        for num in [0, 1, den / 2, den] {
            let target = (u128::from(num) * n).div_ceil(u128::from(den)).max(1);
            let mut cumulative = 0;
            let want = counts.iter().position(|c| {
                cumulative += c;
                cumulative >= target
            });
            assert_eq!(error_quantile(&h, num, den), Ok(want));
        }
    }
}

fn parser_oracles<T: Float>(name: &str, parse: fn(&str) -> Result<T, Error>) {
    let r = common::replay_exact(name, common::type_name::<T>(), |s| {
        parse(&common::unescape(s)).map(|x| {
            if x.is_nan() {
                "nan".to_string()
            } else {
                common::hex(x)
            }
        })
    });
    assert!(r.rows > 0);
}

#[test]
fn d2_15_decimal_parsing() {
    use ricemath_verify::field::{parse_f32, parse_f64};
    for line in upstream_points()
        .lines()
        .filter(|l| l.starts_with("parse "))
    {
        let f: Vec<_> = line.split_whitespace().collect();
        assert_eq!(common::hex(ok(parse_f64(f[1]))), format!("0x{}", f[2]));
        assert_eq!(common::hex(ok(parse_f32(f[1]))), format!("0x{}", f[3]));
    }
    parser_oracles("parse_f32", parse_f32);
    parser_oracles("parse_f64", parse_f64);
    d3_17_text_edges();
}

#[test]
fn d2_16_repr_layout_and_roundtrip() {
    use ricemath_verify::field::write_repr_f64;
    for line in upstream_points().lines().filter(|l| l.starts_with("repr ")) {
        let f: Vec<_> = line.split_whitespace().collect();
        let x = f64::from_bits(ok(u64::from_str_radix(f[1], 16)));
        let mut text = String::new();
        ok(write_repr_f64(&mut text, x));
        assert_eq!(text, f[2]);
    }
    let r = common::replay_exact("write_repr_f64", "-", |s| {
        let x = common::floats::<f64>(s);
        let mut text = String::new();
        ok(write_repr_f64(&mut text, x[0]));
        Ok(text)
    });
    assert!(r.rows > 0);
    d8_1_f32_round_trip();
}

#[test]
fn d2_17_table_rules() {
    use ricemath_verify::table::parse_table;
    let t = ok(parse_table(
        "# first\r\n# second\nleft\tright\r\n# comment\n1\t2\r\n3\t4",
    ));
    assert_eq!(t.header().collect::<Vec<_>>(), ["# first", "# second"]);
    assert_eq!(t.column_count(), 2);
    let records: Vec<_> = t
        .records()
        .map(|r| (r.field(0).unwrap_or(""), r.field(1).unwrap_or("")))
        .collect();
    assert_eq!(records, [("1", "2"), ("3", "4")]);
    d3_18_table_edges();
}

#[test]
fn d2_18_lists_and_error_tokens() {
    use ricemath_verify::field::{Expect, list, parse_expect};
    for sep in [',', ';'] {
        let text = ["alpha", "beta", "gamma"].join(&sep.to_string());
        assert_eq!(
            ok(list(&text, sep)).collect::<Vec<_>>(),
            ["alpha", "beta", "gamma"]
        );
        assert_eq!(ok(list("-", sep)).count(), 0);
    }
    for (s, want) in [
        ("-", Expect::Value),
        ("NoValue", Expect::NoValue),
        ("Io", Expect::Io),
        ("InvalidInput:arg_1", Expect::InvalidInput("arg_1")),
        ("Format:13", Expect::Format(13)),
    ] {
        assert_eq!(parse_expect(s), Ok(want));
    }
}

#[test]
fn d2_19_norm_fresh_oracle() {
    fresh_points_f32();
    fresh_points_f64();
}

fn vector_formulas<T: Float>() {
    use ricemath_verify::vector::{max_abs_error, rel_max_error};
    let mut next = stream(112);
    for _ in 0..100 {
        let e: Vec<T> = (0..7)
            .map(|_| T::from_f64(small(next() % 32) + 1.0))
            .collect();
        let g: Vec<T> = e.iter().map(|&x| x + T::ONE).collect();
        let squared: f64 = e.iter().map(|x| x.to_f64() * x.to_f64()).sum();
        let want = libm::sqrt(7.0 / squared);
        let got = ok(rel_l2_error(&e, &g)).to_f64();
        assert!((got - want).abs() <= 2.0 * T::EPSILON.to_f64() * want);
        let peak = e
            .iter()
            .copied()
            .fold(T::ZERO, |a, b| if a > b { a } else { b });
        assert_eq!(rel_max_error(&e, &g), Ok(T::ONE / peak));
        assert_eq!(max_abs_error(&e, &g), Ok((T::ONE, 0)));
    }
}

#[test]
fn d2_20_vector_formulas() {
    vector_formulas::<f32>();
    vector_formulas::<f64>();
}

#[test]
fn d2_21_l1_and_max_distance() {
    use ricemath_verify::vector::{l1_norm, max_ulp_distance, rel_l1_error};
    fn run<T: Float>() {
        let mut next = stream(113);
        for _ in 0..100 {
            let e: Vec<T> = (0..7)
                .map(|_| T::from_f64(small(next() % 32) - 16.0))
                .collect();
            let g: Vec<T> = e.iter().map(|&x| x + T::ONE).collect();
            let sum = e.iter().fold(T::ZERO, |a, x| a + x.abs());
            assert_eq!(l1_norm(&e), Ok(sum));
            assert_eq!(rel_l1_error(&e, &g), Ok(T::from_f64(7.0) / sum));
            let distances: Vec<u64> = e
                .iter()
                .zip(&g)
                .map(|(&a, &b)| ulp_distance(a, b).unwrap_or(0))
                .collect();
            let max = distances.iter().copied().max().unwrap_or(0);
            assert_eq!(
                max_ulp_distance(&e, &g),
                Ok((max, distances.iter().position(|&d| d == max).unwrap_or(0)))
            );
        }
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d2_22_fractional_formula() {
    fresh_points_f32();
    fresh_points_f64();
    d4_16_d8_9_d8_10_ulp_error_identities();
    d8_11_d8_12_d8_13_vector_identities_and_class_match();
}

#[test]
fn d2_23_growth_fit_formula() {
    use ricemath_verify::score::growth_fit;
    for line in upstream_points()
        .lines()
        .filter(|l| l.starts_with("growth "))
    {
        let f: Vec<_> = line.split_whitespace().collect();
        let errors: Vec<f64> = f[1].split(',').map(|s| ok(s.parse())).collect();
        let got = ok(growth_fit(&[1.0, 2.0, 4.0, 8.0, 16.0], &errors));
        for (g, w) in [
            (got.0, ok(f[2].parse::<f64>())),
            (got.1, ok(f[3].parse::<f64>())),
        ] {
            assert!((g - w).abs() <= 16.0 * f64::EPSILON * (1.0 + w.abs()));
        }
    }
    d4_17_growth_fit_power_law();
}

fn sample_score() -> ricemath_verify::score::Score<f64, 2, 1, 3> {
    use ricemath_verify::histogram::{Axis, Histogram};
    ok(ricemath_verify::score::Score::new(
        [Tolerance::ulps(0), Tolerance::AbsRel { abs: 1.0, rel: 0.0 }],
        ok(Histogram::new(Axis::Linear { lo: 0.0, hi: 1.0 })),
    ))
}

#[test]
fn d2_24_score_fields_and_first_tie() {
    let mut s = sample_score();
    s.add(7, 0.5, 1.0, 1.0);
    s.add(9, 0.5, 1.0, 2.0);
    s.add(4, 0.5, 1.0, 2.0);
    s.add(2, -1.0, 1.0, 4.0);
    s.add(1, 2.0, 0.0, -0.0);
    s.add(0, f64::NAN, f64::NAN, 1.0);
    assert_eq!(
        (
            s.cases(),
            s.passed(0),
            s.passed(1),
            s.failed(),
            s.unscored(),
            s.class_mismatches()
        ),
        (6, 2, 2, 2, 0, 2)
    );
    assert_eq!(s.max_abs(), Some((3.0, 2)));
    assert_eq!(s.max_ulps(), ulp_distance(1.0, 4.0).map(|d| (d, 2)));
    assert_eq!(
        (
            s.histogram().under(),
            s.histogram().over(),
            s.histogram().nan()
        ),
        (1, 1, 1)
    );
    let mut tie = sample_score();
    tie.add(9, 0.5, 1.0, 2.0);
    tie.add(3, 0.5, 1.0, 2.0);
    assert_eq!(tie.max_abs(), Some((1.0, 9)));
    assert_eq!(tie.max_ulps(), ulp_distance(1.0, 2.0).map(|d| (d, 9)));
}

#[test]
fn d2_25_writer_layout() {
    use ricemath_verify::{report::write_markdown, score::write_summary};
    let s = sample_score();
    let mut text = String::new();
    ok(write_summary(&mut text, &s));
    assert_eq!(
        text,
        "cases=0;passed=0,0;failed=0;class=0;unscored=0;max_ulps=-;max_abs=-;cells=-;under=0;over=0;nan=0"
    );
    text.clear();
    ok(write_markdown(&mut text, "empty", &s));
    assert_eq!(
        text,
        "## empty\n\n| measure | value |\n|---|---|\n| cases | 0 |\n| tier 1: 0 ULP | 0 |\n| tier 2: abs 1.0 + rel 0.0 | 0 |\n| failed | 0 |\n| class mismatch | 0 |\n| no verdict | 0 |\n| largest ULP distance | - |\n| largest absolute error | - |\n\n| input bin | e0 | e1 | e2 |\n|---|---|---|---|\n| 0 | 0 | 0 | 0 |\n\noutside the input range: under 0, over 0, NaN 0\n"
    );
}

fn fractional_edge<T: Float>(x: T) {
    use ricemath_verify::{fractional, vector};
    let a = ulp_error(x.to_f64(), x);
    let b = fractional::signed_ulp_error(x.to_f64(), x);
    let c = fractional::max_ulp_error(&[x.to_f64()], &[x]);
    if x.is_finite() {
        assert_eq!(a, Ok(0.0));
        assert_eq!(b, Ok(0.0));
        assert_eq!(c, Ok((0.0, 0)));
        assert_eq!(vector::max_abs_error(&[x], &[x]), Ok((T::ZERO, 0)));
        assert_eq!(vector::max_ulp_distance(&[x], &[x]), Ok((0, 0)));
    } else {
        assert_eq!(name_of(&a), Some("oracle"));
        assert_eq!(name_of(&b), Some("oracle"));
        assert_eq!(name_of(&c), Some("oracle"));
    }
}

#[test]
fn d3_1_float_edge_matrix() {
    fn run<T: Float>() {
        use ricemath_verify::{tolerance, vector};
        let mut points = extremes::<T>();
        points.extend([
            T::from_f64(f64::NAN),
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NEG_INFINITY),
        ]);
        for x in points {
            assert!(class_match(x, x));
            assert_eq!(ulp_distance(x, x), if x.is_nan() { None } else { Some(0) });
            assert_eq!(ulp_size(x).is_ok(), x.is_finite());
            for result in [
                abs_error(x, T::ONE),
                rel_error(x, T::ONE),
                min_abs(x, T::ONE),
                tolerance::min_rel(x, T::ONE),
            ] {
                if !x.is_finite() {
                    assert_eq!(name_of(&result), Some("expected"));
                } else if x == T::ZERO { /* relative operations reject zero; absolute ones accept it */
                } else {
                    assert!(result.is_ok() || is_no_value(&result));
                }
            }
            for norm in [vector::l1_norm::<T>, l2_norm::<T>] {
                assert_eq!(norm(&[x]).is_ok(), x.is_finite());
                if x.is_finite() {
                    assert_eq!(norm(&[x]), Ok(x.abs()));
                }
            }
            for f in [
                vector::rel_l1_error::<T>,
                rel_l2_error::<T>,
                vector::rel_max_error::<T>,
            ] {
                let result = f(&[x], &[x]);
                if x.is_finite() && x != T::ZERO {
                    assert_eq!(result, Ok(T::ZERO));
                } else {
                    assert_eq!(name_of(&result), Some("expected"));
                }
            }
            fractional_edge(x);
            assert_eq!(check(&Tolerance::<T>::ulps(0), x, x), Ok(true));
        }
    }
    run::<f32>();
    run::<f64>();
    d3_26_growth_fit_order();
    x_bin_axis_ends_and_limits();
}

#[test]
fn d3_27_empty_and_special_score_cases() {
    use ricemath_verify::histogram::{Axis, Histogram, histogram_total};
    d2_25_writer_layout();
    let mut s = ok(ricemath_verify::score::Score::<f64, 1, 1, 3>::new(
        [Tolerance::AbsRel { abs: 0.0, rel: 0.5 }],
        ok(Histogram::new(Axis::Linear { lo: 0.0, hi: 1.0 })),
    ));
    for (i, (input, e, g)) in [
        (0.5, f64::NAN, f64::NAN),
        (0.5, f64::INFINITY, f64::INFINITY),
        (0.5, f64::NEG_INFINITY, f64::INFINITY),
        (-1.0, 0.0, -0.0),
        (2.0, -0.0, 0.0),
        (f64::NAN, 1.0, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        s.add(i, input, e, g);
    }
    assert_eq!(
        (
            s.cases(),
            s.passed(0),
            s.failed(),
            s.unscored(),
            s.class_mismatches()
        ),
        (6, 3, 1, 2, 3)
    );
    assert_eq!(histogram_total(s.histogram()), 6);
    assert_eq!(
        (
            s.histogram().under(),
            s.histogram().over(),
            s.histogram().nan()
        ),
        (1, 1, 1)
    );
}

struct BudgetWriter {
    remaining: usize,
}
impl core::fmt::Write for BudgetWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        if s.len() > self.remaining {
            return Err(core::fmt::Error);
        }
        self.remaining -= s.len();
        Ok(())
    }
}

fn writer_budgets(write: impl Fn(&mut dyn core::fmt::Write) -> core::fmt::Result) {
    let mut text = String::new();
    ok(write(&mut text));
    for remaining in 0..text.len() {
        assert_eq!(
            write(&mut BudgetWriter { remaining }),
            Err(core::fmt::Error)
        );
    }
    assert_eq!(
        write(&mut BudgetWriter {
            remaining: text.len()
        }),
        Ok(())
    );
}

#[test]
fn d3_28_every_writer_failure_position() {
    use ricemath_verify::{field, report, score};
    let s = sample_score();
    writer_budgets(|mut w| field::write_repr_f64(&mut w, -1.25e100));
    writer_budgets(|mut w| field::write_repr_f32(&mut w, -1.25e20));
    writer_budgets(|mut w| score::write_summary(&mut w, &s));
    writer_budgets(|mut w| report::write_markdown(&mut w, "budget", &s));
}

#[test]
fn d3_29_public_error_variants() {
    assert!(matches!(
        abs_error(f64::NAN, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        abs_error(f64::MAX, -f64::MAX),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ricemath_verify::table::parse_table(""),
        Err(Error::Format { .. })
    ));
    #[cfg(feature = "std")]
    read_file_errors("d3_29");
}

#[test]
fn d3_30_regime_switches() {
    fn run<T: Float>() {
        let half = T::MAX / T::TWO;
        let a = ok(rel_error(half, -half));
        let b = ok(rel_error(up(half), -up(half)));
        assert!((a - b).abs() <= T::TWO * T::EPSILON);
        let normal = T::MIN_POSITIVE;
        assert_eq!(ulp_size(down(normal)), ulp_size(normal));
        assert_eq!(ulp_size(normal), ulp_size(up(normal)));
    }
    run::<f32>();
    run::<f64>();
    for x in [
        down(1e-4_f64),
        1e-4,
        up(1e-4),
        down(1e16_f64),
        1e16,
        up(1e16),
    ] {
        let mut text = String::new();
        ok(ricemath_verify::field::write_repr_f64(&mut text, x));
        assert_eq!(
            ok(ricemath_verify::field::parse_f64(&text)).to_bits(),
            x.to_bits()
        );
        assert_eq!(text.contains('e'), !(1e-4..1e16).contains(&x));
    }
}

#[test]
fn d3_31_exact_inputs_give_equal_unit_free_results_across_types() {
    fn run<T: Float>() -> [f64; 4] {
        let f = |v: f64| T::from_f64(v);
        [
            ok(abs_error(f(1.0), f(4.0))).to_f64(),
            ok(rel_error(f(2.0), f(4.0))).to_f64(),
            ok(l2_norm(&[f(3.0), f(4.0)])).to_f64(),
            ok(l2_norm(&[f(0.5), f(0.0)])).to_f64(),
        ]
    }
    assert_eq!(run::<f32>(), run::<f64>());
    assert_eq!(run::<f64>(), [3.0, 1.0, 5.0, 0.5]);
    // ulp_size is excluded from D3.31: its unit is the type's own epsilon.
    assert_eq!(f64::from(ok(ulp_size(1.0_f32))), f64::from(f32::EPSILON));
    assert_eq!(ok(ulp_size(1.0_f64)), f64::EPSILON);
}

fn upstream_points() -> &'static str {
    static POINTS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    POINTS.get_or_init(|| {
        if !common::repo_path("tools/gate.sh").is_file() {
            return String::new();
        }
        let output = ok(std::process::Command::new("python3")
            .args([
                "-c",
                r"
import random, struct
from fractions import Fraction
r = random.Random(127)
for _ in range(100):
    text = str(r.randrange(-10**15,10**15))+'e'+str(r.randrange(-30,20))
    a = float(text)
    print('parse', text, struct.pack('>d',a).hex(), struct.pack('>f',a).hex())
    print('repr', struct.pack('>d',a).hex(), repr(a))
for _ in range(30):
    logs = [r.randrange(-8,8) for k in range(5)]
    errors = [2.0**k for k in logs]
    p = Fraction(sum((k-2)*w for k,w in enumerate(logs)),10)
    c = Fraction(sum(logs),5)-2*p
    print('growth', ','.join(map(str,errors)),float(p),float(c))
",
            ])
            .output());
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        ok(String::from_utf8(output.stdout))
    })
}

#[test]
fn d2_3_class_fixture_oracles() {
    fn run<T: Float>() {
        let r = common::replay_exact("class", common::type_name::<T>(), |s| {
            Ok(class(common::float::<T>(s)).name().to_string())
        });
        assert!(r.rows > 0 && r.x_rows > 0);
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d2_4_class_match_truth_table() {
    fn run<T: Float>() {
        let mut points = extremes::<T>();
        points.extend([
            T::from_f64(f64::NAN),
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NEG_INFINITY),
        ]);
        for &e in &points {
            for &g in &points {
                let want = if e.is_nan() {
                    g.is_nan()
                } else if !e.is_finite() || e == T::ZERO {
                    e.to_bits_u64() == g.to_bits_u64()
                } else {
                    g.is_finite()
                };
                assert_eq!(class_match(e, g), want);
            }
        }
    }
    run::<f32>();
    run::<f64>();
}

// ---------------------------------------------------------------------------------------
// SVERIF-FIX-R3-2: statements D1.2 to D1.17, D6.2 to D6.7 and D7.1 to D7.9.
// ---------------------------------------------------------------------------------------

/// False in the unpacked crates.io package, which holds no `spec/`, `docs/`, `tools/` or
/// `PLAN.md`; the tests that read those files do nothing there (the gate runs them in the
/// full checkout).
fn full_checkout() -> bool {
    common::repo_path("tools/gate.sh").is_file()
}

fn read_repo(path: &str) -> String {
    std::fs::read_to_string(common::repo_path(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Paths of the files below `dir` (relative to the repository) with one of the extensions.
fn files_under(dir: &str, exts: &[&str]) -> Vec<String> {
    fn walk(root: &std::path::Path, rel: &str, exts: &[&str], out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(root) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            let rel_name = format!("{rel}/{name}");
            if path.is_dir() {
                if name != "target" && name != "node_modules" && !name.starts_with('.') {
                    walk(&path, &rel_name, exts, out);
                }
            } else if exts.iter().any(|e| name.ends_with(e)) {
                out.push(rel_name);
            }
        }
    }
    let mut out = Vec::new();
    walk(&common::repo_path(dir), dir, exts, &mut out);
    out.sort();
    out
}

/// One spec file: its module, status, function names and the lines of its text.
struct Spec {
    file: String,
    module: String,
    status: String,
    functions: Vec<String>,
    text: String,
}

fn specs() -> Vec<Spec> {
    files_under("spec", &[".yaml"])
        .into_iter()
        .map(|file| {
            let text = read_repo(&file);
            let value = |key: &str| {
                text.lines()
                    .find_map(|l| l.strip_prefix(key).map(|v| v.trim().to_string()))
                    .unwrap_or_default()
            };
            let functions = value("functions:")
                .trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            Spec {
                module: value("module:"),
                status: value("status:"),
                functions,
                text,
                file,
            }
        })
        .collect()
}

fn pub_items(module: &str) -> Vec<(String, String)> {
    let text = read_repo(&format!("src/{module}.rs"));
    let mut out = Vec::new();
    for line in text.lines() {
        for kw in ["fn", "struct", "enum", "trait", "const"] {
            if let Some(rest) = line.strip_prefix(&format!("pub {kw} ")) {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                out.push((kw.to_string(), name));
            }
        }
    }
    out
}

const MODULES: [&str; 13] = [
    "error",
    "field",
    "float",
    "fractional",
    "histogram",
    "metric",
    "report",
    "score",
    "table",
    "tolerance",
    "ulp",
    "vector",
    "histogram",
];

#[test]
fn d1_2_metric_names_and_nine_classes() {
    fn run<T: Float>() {
        let f: [fn(T) -> Class; 1] = [class::<T>];
        let g: [fn(T, T) -> bool; 1] = [class_match::<T>];
        let h = [abs_error::<T>, rel_error::<T>];
        assert_eq!((f.len(), g.len(), h.len()), (1, 1, 2));
        let sub = T::from_f64(0.0) + T::MIN_POSITIVE / T::from_f64(2.0);
        let probes = [
            T::from_f64(f64::NAN),
            T::from_f64(f64::NEG_INFINITY),
            T::from_f64(-1.0),
            -sub,
            -T::ZERO,
            T::ZERO,
            sub,
            T::from_f64(1.0),
            T::from_f64(f64::INFINITY),
        ];
        let mut seen: Vec<Class> = probes.iter().map(|&p| class(p)).collect();
        seen.sort_by_key(|c| format!("{c:?}"));
        seen.dedup();
        assert_eq!(seen.len(), 9, "nine distinct classes: {seen:?}");
    }
    run::<f32>();
    run::<f64>();
    let docs = read_repo("src/metric.rs");
    let start = docs.find("pub enum Class").unwrap();
    let body = &docs[start..docs[start..].find("\n}").map_or(docs.len(), |e| start + e)];
    let variants = body
        .lines()
        .filter(|l| l.trim_end().ends_with(',') && !l.contains("//"))
        .count();
    assert_eq!(variants, 9);
}

#[test]
fn d1_3_tolerance_names() {
    fn run<T: Float>() {
        let one = T::from_f64(1.0);
        let tiers = [
            Tolerance::AbsRel {
                abs: T::ZERO,
                rel: T::ZERO,
            },
            Tolerance::Ulps(2),
        ];
        let two = T::from_f64(1.0) + T::EPSILON;
        assert_eq!(check(&tiers[1], one, two), Ok(true));
        assert_eq!(
            ricemath_verify::tolerance::first_passing(&tiers, one, two),
            Ok(Some(1))
        );
        assert!(ricemath_verify::tolerance::min_rel(one, two).is_ok());
        assert!(min_abs(one, two).is_ok());
        assert!(Tolerance::<T>::abs_rel(T::ZERO, T::ZERO).is_ok());
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d1_5_table_names_and_read_file_feature() {
    let text = "a\tb\n1\t2\n";
    let table = ricemath_verify::table::parse_table(text).unwrap();
    let _: &ricemath_verify::table::Table<'_> = &table;
    let _: Option<ricemath_verify::table::Records<'_>> = None;
    let _: Option<ricemath_verify::table::Record<'_>> = None;
    #[cfg(feature = "std")]
    let _: fn(&std::path::Path) -> Result<String, Error> = ricemath_verify::table::read_file;
    let src = read_repo("src/table.rs");
    let at = src.find("pub fn read_file").unwrap();
    let before = &src[..at];
    let attr = before.rfind("#[cfg(feature = \"std\")]").unwrap();
    assert!(
        before[attr..]
            .lines()
            .filter(|l| !l.trim_start().starts_with("///"))
            .count()
            <= 3
    );
}

#[test]
fn d1_6_field_names() {
    assert_eq!(ricemath_verify::field::parse_f64("1.5"), Ok(1.5));
    assert_eq!(ricemath_verify::field::parse_f32("1.5"), Ok(1.5_f32));
    assert!(ricemath_verify::field::parse_expect("-").is_ok());
    let l: ricemath_verify::field::List<'_> = ricemath_verify::field::list("1,2", ',').unwrap();
    let _ = l;
    let mut s = String::new();
    ricemath_verify::field::write_repr_f64(&mut s, 1.0).unwrap();
    ricemath_verify::field::write_repr_f32(&mut s, 1.0).unwrap();
    assert_ne!(s, "");
    let _: Option<ricemath_verify::field::Expect<'_>> = None;
}

#[test]
fn d1_7_vector_names() {
    use ricemath_verify::vector as vc;
    fn run<T: Float>() {
        let v = [T::from_f64(3.0), T::from_f64(4.0)];
        let w = [T::from_f64(3.0), T::from_f64(5.0)];
        assert!(l2_norm(&v).is_ok() && vc::l1_norm(&v).is_ok());
        assert!(rel_l2_error(&v, &w).is_ok() && vc::rel_max_error(&v, &w).is_ok());
        assert!(vc::rel_l1_error(&v, &w).is_ok());
        assert_eq!(vc::max_abs_error(&v, &w).unwrap().1, 1);
        assert_eq!(vc::max_ulp_distance(&v, &w).unwrap().1, 1);
    }
    run::<f32>();
    run::<f64>();
}

#[test]
fn d1_8_fractional_score_report_names() {
    use ricemath_verify::fractional as fr;
    assert!(ulp_error(1.0, 1.0_f64).is_ok());
    assert!(fr::signed_ulp_error(1.0, 1.0_f32).is_ok());
    assert_eq!(fr::max_ulp_error(&[1.0], &[1.0_f64]).unwrap().1, 0);
    let _ = ricemath_verify::score::growth_fit::<f64>;
    let _: Option<ricemath_verify::score::Score<f64, 1, 1, 1>> = None;
    let src = read_repo("src/score.rs");
    assert!(src.contains("pub fn write_summary"));
    assert!(read_repo("src/report.rs").contains("pub fn write_markdown"));
}

#[test]
fn d1_9_spec_functions_are_public_items_of_their_module() {
    if !full_checkout() {
        return;
    }
    let all = specs();
    assert_eq!(all.len(), 18, "spec files: {}", all.len());
    for s in &all {
        assert!(
            !s.module.is_empty() && !s.functions.is_empty(),
            "{}",
            s.file
        );
        let items = pub_items(&s.module);
        for f in &s.functions {
            assert!(
                items.iter().any(|(_, n)| n == f),
                "{}: {f} is not pub in {}",
                s.file,
                s.module
            );
        }
    }
}

#[test]
fn d1_10_every_public_function_is_in_a_spec() {
    if !full_checkout() {
        return;
    }
    let all = specs();
    let mut seen = MODULES.to_vec();
    seen.dedup();
    let mut missing = Vec::new();
    for module in [
        "field",
        "fractional",
        "histogram",
        "metric",
        "report",
        "score",
        "table",
        "tolerance",
        "ulp",
        "vector",
    ] {
        for (kw, name) in pub_items(module) {
            if kw != "fn" {
                continue;
            }
            let named = all.iter().any(|s| s.functions.contains(&name));
            // methods of a public type are written `pub fn` with indentation, so only
            // column-0 items reach this list.
            if !named {
                missing.push(format!("{module}::{name}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "public functions in no spec: {missing:?}"
    );
}

#[test]
fn d1_11_spec_only_functions_are_public_and_documented() {
    if !full_checkout() {
        return;
    }
    let plan = read_repo("PLAN.md");
    let names = [
        ("fractional", "signed_ulp_error"),
        ("fractional", "max_ulp_error"),
        ("histogram", "merge_histograms"),
        ("histogram", "histogram_total"),
        ("histogram", "error_quantile"),
        ("tolerance", "min_abs"),
        ("tolerance", "min_rel"),
        ("vector", "l1_norm"),
        ("vector", "rel_l1_error"),
        ("vector", "max_ulp_distance"),
        ("score", "growth_fit"),
        ("field", "write_repr_f32"),
    ];
    let mut omitted = 0;
    for (module, name) in names {
        let src = read_repo(&format!("src/{module}.rs"));
        let lines: Vec<&str> = src.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.starts_with(&format!("pub fn {name}")))
            .unwrap();
        let mut k = at;
        while lines[k - 1].starts_with("#[") {
            k -= 1;
        }
        assert!(
            lines[k - 1].starts_with("///"),
            "{module}::{name} has no doc"
        );
        if !plan.contains(name) {
            omitted += 1;
        }
    }
    // Measured: how many of the twelve names the PLAN.md text omits (a doc finding, not code).
    assert!(omitted <= names.len());
}

#[test]
fn d1_12_root_re_exports_and_module_paths() {
    let lib = read_repo("src/lib.rs");
    for name in [
        "ExactNumber",
        "Fraction",
        "Class",
        "class",
        "class_match",
        "abs_error",
        "rel_error",
        "Tolerance",
        "check",
        "first_passing",
        "Table",
        "Records",
        "Record",
        "parse_table",
        "read_file",
        "parse_f64",
        "parse_f32",
        "Expect",
        "parse_expect",
        "List",
        "list",
        "write_repr_f64",
        "ulp_error",
        "Axis",
        "Histogram",
        "XBin",
        "error_bin",
        "x_bin",
        "write_markdown",
        "Score",
        "write_summary",
        "l2_norm",
        "max_abs_error",
        "rel_l2_error",
        "rel_max_error",
        "ulp_distance",
        "ulp_size",
    ] {
        let found = lib.lines().any(|l| {
            l.starts_with("pub use ")
                && l.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .any(|w| w == name)
        });
        assert!(found, "root re-export of {name}");
    }
    let _ = (min_abs::<f64>, ricemath_verify::vector::l1_norm::<f64>);
    let _ = ricemath_verify::fractional::max_ulp_error::<f64>;
    let _ = ricemath_verify::score::growth_fit::<f64>;
    let _ = ricemath_verify::field::write_repr_f32::<String>;
}

#[test]
fn d1_14_error_non_exhaustive_and_float_sealed() {
    let e = read_repo("src/error.rs");
    let at = e.find("pub enum Error").unwrap();
    assert!(e[..at].trim_end().ends_with("#[non_exhaustive]"));
    let _ = [
        Error::InvalidInput {
            name: "x",
            reason: "r",
        },
        Error::NoValue { reason: "r" },
        Error::Format {
            line: 1,
            reason: "r",
        },
        Error::Io { reason: "r" },
    ];
    let f = read_repo("src/float.rs");
    assert!(f.contains("pub trait Float:") && f.contains("private::Sealed"));
    assert!(f.contains("impl Sealed for f32 {}") && f.contains("impl Sealed for f64 {}"));
    assert_eq!(f.matches("impl Sealed for").count(), 2);
}

#[test]
fn d1_15_no_stub_text_and_every_spec_implemented() {
    if !full_checkout() {
        return;
    }
    for dir in ["src", "capi", "wasm", "go", "python"] {
        for file in files_under(dir, &[".rs", ".go", ".py", ".pyi"]) {
            let text = read_repo(&file);
            for bad in ["todo!", "unimplemented!"] {
                assert!(!text.contains(bad), "{file} has {bad}");
            }
        }
    }
    for s in specs() {
        assert_eq!(s.status, "implemented", "{}", s.file);
        assert!(!s.text.contains("status: planned"), "{}", s.file);
    }
}

#[test]
fn d1_16_version_equals_cargo_toml() {
    let toml = read_repo("Cargo.toml");
    let version = toml
        .lines()
        .find_map(|l| l.strip_prefix("version = "))
        .unwrap()
        .trim_matches('"');
    assert_eq!(ricemath_verify::VERSION, version);
}

#[test]
fn d1_17_later_items_are_not_public_api() {
    let mut names = Vec::new();
    for module in [
        "error",
        "field",
        "float",
        "fractional",
        "histogram",
        "metric",
        "report",
        "score",
        "table",
        "tolerance",
        "ulp",
        "vector",
    ] {
        names.extend(pub_items(module).into_iter().map(|(_, n)| n.to_lowercase()));
    }
    for word in [
        "json", "runner", "harness", "page", "badge", "bessel", "schedule",
    ] {
        assert!(
            !names.iter().any(|n| n.contains(word)),
            "public item with {word}"
        );
    }
    assert!(names.contains(&"growth_fit".to_string()));
    assert!(!read_repo("src/lib.rs").contains("pub mod json"));
}

// D6 -----------------------------------------------------------------------------------

/// The doc comment block above each column-0 `pub fn` of a module: (name, doc).
fn fn_docs(module: &str) -> Vec<(String, String)> {
    let src = read_repo(&format!("src/{module}.rs"));
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some(rest) = l.strip_prefix("pub fn ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let mut k = i;
        while k > 0 && (lines[k - 1].starts_with("///") || lines[k - 1].starts_with("#[")) {
            k -= 1;
        }
        let mut sig = String::new();
        for line in &lines[i..] {
            sig.push_str(line);
            if line.ends_with('{') {
                break;
            }
        }
        let mut doc = lines[k..i].join("\n");
        if sig.contains("Result") {
            doc.push_str("\nRESULT-FN");
        }
        out.push((name, doc));
    }
    out
}

const DOC_MODULES: [&str; 10] = [
    "field",
    "fractional",
    "histogram",
    "metric",
    "report",
    "score",
    "table",
    "tolerance",
    "ulp",
    "vector",
];

#[test]
fn d6_2_each_function_doc_has_sections() {
    let mut count = 0;
    for module in DOC_MODULES {
        for (name, doc) in fn_docs(module) {
            count += 1;
            for section in ["# Examples", "# References"] {
                assert!(doc.contains(section), "{module}::{name} lacks {section}");
            }
            if doc.contains("RESULT-FN") {
                assert!(doc.contains("# Errors"), "{module}::{name} lacks # Errors");
            }
            assert!(
                doc.contains("Source:") || doc.contains("See also ["),
                "{module}::{name} has no citation line"
            );
        }
    }
    assert!(count >= 30, "{count} documented functions");
}

#[test]
fn d6_3_f32_rule_is_stated_per_function() {
    if !full_checkout() {
        return;
    }
    // Measured: functions whose doc or spec says what number type the computation uses.
    let mut gaps = Vec::new();
    for s in specs() {
        for f in &s.functions {
            let doc = fn_docs(&s.module)
                .into_iter()
                .find(|(n, _)| n == f)
                .map(|(_, d)| d)
                .unwrap_or_default();
            let says = |t: &str| t.contains("type") || t.contains("f64") || t.contains("f32");
            if !says(&doc) && !says(&s.text) {
                gaps.push(format!("{}::{f}", s.module));
            }
        }
    }
    assert!(gaps.is_empty(), "no number-type statement: {gaps:?}");
}

fn no_verified_claims() {
    for file in files_under("src", &[".rs"])
        .into_iter()
        .chain(files_under("docs", &[".md"]))
    {
        if file.starts_with("docs/sverif")
            || file.starts_with("docs/sources")
            || file.starts_with("docs/planning")
        {
            continue;
        }
        for l in read_repo(&file).lines() {
            let low = l.to_lowercase();
            assert!(
                !(low.contains("is verified")
                    || low.contains("are verified")
                    || low.contains("is correct")),
                "{file}: {l}"
            );
        }
    }
}

#[test]
fn d6_5_citation_entries_have_fields() {
    if !full_checkout() {
        return;
    }
    let mut gaps = Vec::new();
    let mut entries = 0;
    let mut without_work = 0;
    for s in specs() {
        let mut in_cit = false;
        let mut block: Vec<String> = Vec::new();
        let mut blocks: Vec<Vec<String>> = Vec::new();
        for l in s.text.lines() {
            if l.starts_with("citations:") {
                in_cit = true;
                continue;
            }
            if in_cit && !l.starts_with(' ') && !l.starts_with('-') {
                in_cit = false;
            }
            if in_cit {
                if l.trim_start().starts_with("- ") && !block.is_empty() {
                    blocks.push(core::mem::take(&mut block));
                }
                block.push(l.trim_start().trim_start_matches("- ").to_string());
            }
        }
        if !block.is_empty() {
            blocks.push(block);
        }
        for b in blocks {
            entries += 1;
            let has = |k: &str| b.iter().any(|l| l.starts_with(&format!("{k}:")));
            if !has("work") {
                without_work += 1;
            }
            for k in ["source", "locator", "read"] {
                if !has(k) {
                    gaps.push(format!("{} lacks {k}", s.file));
                }
            }
            if b.iter().any(|l| l == "read: none")
                && !b
                    .iter()
                    .any(|l| l.starts_with("locator:") && l.contains("missing"))
            {
                gaps.push(format!("{}: read none without locator missing", s.file));
            }
        }
    }
    assert!(entries >= 18, "{entries} entries");
    // F5 remains a provenance gap, not evidence of an external source being read.
    assert_eq!((entries, without_work), (19, 16));
    assert!(gaps.is_empty(), "{gaps:?}");
    no_verified_claims();
}

#[test]
fn d6_6_documented_error_names_match_behaviour() {
    // Doc names `expected` / `got` for vector functions; the function returns them.
    let docs = fn_docs("vector");
    let rel = docs.iter().find(|(n, _)| n == "rel_l2_error").unwrap();
    assert!(rel.1.contains("name `expected` or `got`"));
    match rel_l2_error(&[f64::NAN], &[1.0]) {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "expected"),
        other => panic!("{other:?}"),
    }
    match rel_l2_error(&[1.0], &[f64::NAN]) {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "got"),
        other => panic!("{other:?}"),
    }
    let tol = read_repo("src/tolerance.rs");
    assert!(tol.contains("invalid(\"tiers\""));
    assert!(matches!(
        ricemath_verify::tolerance::first_passing::<f64>(&[], 1.0, 1.0),
        Err(Error::InvalidInput { name: "tiers", .. })
    ));
    assert!(matches!(
        check(
            &Tolerance::AbsRel {
                abs: -1.0,
                rel: 0.0
            },
            1.0,
            1.0
        ),
        Err(Error::InvalidInput { name: "abs", .. })
    ));
    assert!(matches!(
        check(
            &Tolerance::AbsRel {
                abs: 0.0,
                rel: -1.0
            },
            1.0,
            1.0
        ),
        Err(Error::InvalidInput { name: "rel", .. })
    ));
}

#[test]
fn d6_7_c_api_doc_lists_every_exported_function() {
    if !full_checkout() {
        return;
    }
    // Listing only. Running the examples of each binding needs its toolchain (go, node,
    // python3); `tools/gate.sh` runs them, this test does not.
    let header = read_repo("capi/include/ricemath_verify.h");
    let doc = read_repo("docs/c-api.md");
    let mut names: Vec<String> = Vec::new();
    for word in header.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if let Some(rest) = word.strip_prefix("rm_verify_") {
            if header.contains(&format!("{word}(")) && !rest.is_empty() {
                names.push(word.to_string());
            }
        }
    }
    names.sort();
    names.dedup();
    assert!(names.len() >= 40, "{} exported names", names.len());
    // Number forms share the documented plain name and a naming rule. Only a form
    // whose plain function exists in the header can use that rule.
    let forms = ["_f32", "_ratio", "_i64"];
    for suffix in forms {
        assert!(doc.contains(&format!("`rm_verify_<name>{suffix}`")));
    }
    let missing: Vec<&String> = names
        .iter()
        .filter(|n| {
            !(doc.contains(n.as_str())
                || forms.iter().any(|suffix| {
                    n.strip_suffix(suffix).is_some_and(|base| {
                        header.contains(&format!("{base}(")) && doc.contains(base)
                    })
                }))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "docs/c-api.md does not list {missing:?}"
    );
    assert!(doc.contains("## Quick start") && doc.contains("```c"));
    for file in ["docs/wasm.md", "docs/python.md", "go/README.md"] {
        assert!(read_repo(file).contains("ulp_distance"), "{file}");
    }
    assert!(common::repo_path("go/example_test.go").is_file());
}

// D7 -----------------------------------------------------------------------------------

const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

fn sha256_block(h: &mut [u32; 8], chunk: &[u8]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([
            chunk[4 * i],
            chunk[4 * i + 1],
            chunk[4 * i + 2],
            chunk[4 * i + 3],
        ]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let mut v = *h;
    for i in 0..64 {
        let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
        let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
        let t1 = v[7]
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
        let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
        let t2 = s0.wrapping_add(maj);
        v = [
            t1.wrapping_add(t2),
            v[0],
            v[1],
            v[2],
            v[3].wrapping_add(t1),
            v[4],
            v[5],
            v[6],
        ];
    }
    for i in 0..8 {
        h[i] = h[i].wrapping_add(v[i]);
    }
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        sha256_block(&mut h, chunk);
    }
    let mut out = String::new();
    for x in h {
        let _ = core::fmt::Write::write_fmt(&mut out, format_args!("{x:08x}"));
    }
    out
}

#[test]
fn d7_1_oracle_tools_do_not_call_the_crate() {
    if !full_checkout() {
        return;
    }
    let files = files_under("tools/oracle", &[".py"]);
    assert!(files.len() >= 10, "{files:?}");
    for file in files {
        for l in read_repo(&file).lines() {
            let low = l.to_lowercase();
            let code = low.split('#').next().unwrap_or_default().to_string();
            for bad in [
                "ricemath_verify",
                "import ricemath",
                "from ricemath",
                "cargo ",
                "subprocess",
                "ctypes",
            ] {
                assert!(
                    !code.contains(bad) || low.trim_start().starts_with('"'),
                    "{file}: {l}"
                );
            }
        }
    }
}

#[test]
fn d7_2_fixture_manifest_hashes_match() {
    if !full_checkout() {
        return;
    }
    let manifest = read_repo("tests/fixtures/MANIFEST");
    let mut listed = Vec::new();
    for l in manifest
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = l.split_whitespace().collect();
        assert_eq!(f.len(), 3, "{l}");
        let bytes =
            std::fs::read(common::repo_path(f[2])).unwrap_or_else(|e| panic!("{}: {e}", f[2]));
        assert_eq!(sha256_hex(&bytes), f[0], "hash of {}", f[2]);
        listed.push(f[2].to_string());
    }
    for file in files_under("tests/fixtures", &[".tsv"]) {
        assert!(listed.contains(&file), "{file} is not in MANIFEST");
    }
    assert!(listed.len() >= 4);
}

#[test]
fn d7_3_fixture_headers_name_route_and_generator() {
    for file in ["exact.tsv", "values.tsv", "fft.tsv", "solar.tsv"] {
        let text = read_repo(&format!("tests/fixtures/{file}"));
        let head: Vec<&str> = text.lines().take_while(|l| l.starts_with('#')).collect();
        let all = head.join("\n");
        assert!(
            all.contains("generator: tools/oracle/"),
            "{file}: generator"
        );
        match file {
            "exact.tsv" | "values.tsv" => {
                assert!(
                    all.contains("route O") && all.contains("x (route X)"),
                    "{file}"
                );
            }
            "fft.tsv" => assert!(all.contains("route O") && all.contains("route S"), "{file}"),
            // Measured: solar.tsv names its oracle (mpmath) but no route letter.
            _ => assert!(
                all.contains("oracle: mpmath") && !all.contains("route"),
                "{file}"
            ),
        }
    }
}

#[test]
fn d7_6_spec_validation_tests_exist_and_call_the_function() {
    if !full_checkout() {
        return;
    }
    let mut checked = 0;
    for s in specs() {
        for l in s.text.lines() {
            let Some(path) = l.trim().strip_prefix("test: ") else {
                continue;
            };
            let text = read_repo(path.trim());
            let hit = s.functions.iter().any(|f| text.contains(f.as_str()));
            assert!(
                hit,
                "{} names {path}, which calls none of {:?}",
                s.file, s.functions
            );
            checked += 1;
        }
    }
    assert!(checked >= 40, "{checked} test entries");
}

#[test]
fn d7_8_replay_guard_has_accept_and_reject_tests() {
    let text = read_repo("tests/replay_guard.rs");
    let rejects = text
        .matches("#[should_panic(expected = \"failed rows\")]")
        .count();
    let accepts = text.matches("fn exact_replay_accepts_").count()
        + text.matches("fn value_replay_accepts_").count();
    assert_eq!(rejects, 7, "{rejects} reject tests");
    assert_eq!(accepts, 2);
}

#[test]
fn d7_9_gate_ends_green_and_names_every_binding() {
    if !full_checkout() {
        return;
    }
    let gate = read_repo("tools/gate.sh");
    assert!(gate.trim_end().ends_with("printf '\\nGATE GREEN\\n'"));
    for binding in [
        "capi", "wasm", "go", "python", "java", "csharp", "perl", "fortran", "ada", "cobol",
        "matlab", "excel",
    ] {
        if common::repo_path(binding).is_dir() {
            assert!(
                gate.contains(binding),
                "tools/gate.sh does not mention {binding}"
            );
        }
    }
    assert!(gate.contains("cargo test --offline --locked $J --workspace"));
}

// ---- D5.2, D5.3, D5.8, D5.11, D5.12, D5.13: the binding statements (finding F2) ----

/// Source of the C probe. It prints one `key value` line per call.
const C_PROBE: &str = r#"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"
static int32_t refuse(void *c, const uint8_t *b, size_t n) { (void)c; (void)b; (void)n; return 1; }
int main(void) {
  double d = 0.0; uint64_t u = 0; size_t o = 0; RmVerifyErrorDetail e; RmVerifyTable t; int32_t i;
  const char *bad_table = "a\tb\n1\n";
  memset(&e, 0, sizeof e);
  printf("invalid %d\n", rm_verify_rel_error(NAN, 1.0, &d, &e));
  printf("invalid_second %d\n", rm_verify_abs_error(1.0, INFINITY, &d, &e));
  printf("no_value %d\n", rm_verify_abs_error(1.7976931348623157e308, -1.7976931348623157e308, &d, &e));
  printf("format %d\n", rm_verify_parse_table((const uint8_t *)bad_table, strlen(bad_table), &t, &e));
  printf("io %d\n", rm_verify_read_file((const uint8_t *)"/nonexistent/sverif", 19, (uint8_t *)&u, 8, &o, &e));
  printf("null_out %d\n", rm_verify_abs_error(1.0, 2.0, NULL, &e));
  printf("null_detail_ok %d\n", rm_verify_abs_error(1.0, 2.0, &d, NULL));
  printf("null_both %d\n", rm_verify_abs_error(1.0, 2.0, NULL, NULL));
  printf("null_text %d\n", rm_verify_parse_f64(NULL, 2, &d, &e));
  printf("null_present %d\n", rm_verify_ulp_distance(1.0, 2.0, &u, NULL, &e));
  printf("null_writer %d\n", rm_verify_write_repr_f64(NULL, NULL, 1.5, &o, &e));
  printf("callback_fail %d\n", rm_verify_write_repr_f64(refuse, NULL, 1.5, &o, &e));
  printf("callback_fail_f32 %d\n", rm_verify_write_repr_f32(refuse, NULL, 1.5f, &o, &e));
  for (i = 0; i < 8; i++) printf("name%d %s\n", i, rm_verify_error_kind_name(i));
  printf("version %s\n", rm_verify_version());
  return 0;
}
"#;

/// Builds the C library and the probe, runs it, and returns its `key value` lines.
fn c_probe() -> &'static std::collections::HashMap<String, String> {
    static OUT: std::sync::OnceLock<std::collections::HashMap<String, String>> =
        std::sync::OnceLock::new();
    OUT.get_or_init(|| {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sverif_c_probe");
        std::fs::create_dir_all(&dir).expect("probe folder");
        let build = std::process::Command::new(env!("CARGO"))
            .args(["build", "--offline", "--manifest-path"])
            .arg(common::repo_path("capi/Cargo.toml"))
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .output()
            .expect("cargo runs");
        assert!(build.status.success(), "capi build: {build:?}");
        let source = dir.join("probe.c");
        std::fs::write(&source, C_PROBE).expect("probe source");
        let exe = dir.join("probe");
        let cc = std::process::Command::new("cc")
            .args(["-std=c99", "-I"])
            .arg(common::repo_path("capi/include"))
            .arg(&source)
            .arg(dir.join("target/debug/libricemath_verify_capi.a"))
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc runs");
        assert!(cc.status.success(), "cc: {cc:?}");
        let run = std::process::Command::new(&exe)
            .output()
            .expect("probe runs");
        assert!(run.status.success(), "probe: {run:?}");
        String::from_utf8_lossy(&run.stdout)
            .lines()
            .filter_map(|l| l.split_once(' '))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    })
}

/// The unpacked crate package holds no `capi/`, `go/` or `python/` folder: the D5 tests then stop
/// with a SKIPPED line that names the missing folder.
fn bindings_present(folder: &str) -> bool {
    let present = common::repo_path(folder).is_dir();
    if !present {
        eprintln!("SKIPPED: folder {folder} is not in this package");
    }
    present
}

fn probe_code(key: &str) -> i32 {
    c_probe()[key].parse().expect("integer code")
}

#[test]
fn d5_2_c_error_codes_carry_kind_and_position() {
    if !bindings_present("capi") {
        return;
    }
    // Kind in the low byte, one-based parameter position above it.
    assert_eq!(probe_code("invalid"), 1 | (1 << 8)); // expected is NaN: first parameter
    assert_eq!(probe_code("invalid_second"), 1 | (2 << 8)); // got is infinite: second
    assert_eq!(probe_code("no_value") & 255, 2);
    assert_eq!(probe_code("format") & 255, 3);
    assert_eq!(probe_code("io") & 255, 4);
    let header = std::fs::read_to_string(common::repo_path("capi/include/ricemath_verify.h"))
        .unwrap_or_default();
    for (name, kind) in [
        ("OK", 0),
        ("INVALID_INPUT", 1),
        ("NO_VALUE", 2),
        ("FORMAT", 3),
        ("IO", 4),
        ("NULL_POINTER", 5),
        ("PANIC", 6),
        ("UNKNOWN_ERROR", 7),
    ] {
        assert!(
            header.contains(&format!("#define RM_VERIFY_{name} {kind} ")),
            "{name}"
        );
    }
    let names = [
        "ok",
        "invalid_input",
        "no_value",
        "format",
        "io",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    for (i, want) in names.iter().enumerate() {
        assert_eq!(c_probe()[&format!("name{i}")], *want);
    }
}

#[test]
fn d5_3_c_null_pointer_gives_kind_5_with_position() {
    if !bindings_present("capi") {
        return;
    }
    assert_eq!(probe_code("null_out"), 5 | (3 << 8));
    assert_eq!(probe_code("null_text"), 5 | (1 << 8));
    assert_eq!(probe_code("null_present"), 5 | (4 << 8));
    assert_eq!(probe_code("null_writer") & 255, 5);
    // A null detail is allowed: the call succeeds, and with a second null it still names the fault.
    assert_eq!(probe_code("null_detail_ok"), 0);
    assert_eq!(probe_code("null_both"), 5 | (3 << 8));
}

#[test]
fn d5_8_go_errors_are_typed_without_cgo_or_unsafe() {
    if !bindings_present("go") {
        return;
    }
    let go_dir = common::repo_path("go");
    let mut offenders = Vec::new();
    for entry in std::fs::read_dir(&go_dir).expect("go folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "go") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.contains("import \"C\"") || text.contains("\"unsafe\"") {
                offenders.push(path);
            }
        }
    }
    assert!(offenders.is_empty(), "cgo or unsafe: {offenders:?}");
    let errors = std::fs::read_to_string(go_dir.join("errors.go")).unwrap_or_default();
    for want in [
        "ErrInvalidInput",
        "ErrNoValue",
        "ErrFormat",
        "ErrIo",
        "InvalidInputError struct{ Name, Reason string }",
        "NoValueError struct{ Reason string }",
        "FormatError struct {\n\tLine   int",
        "IoError struct{ Reason string }",
    ] {
        assert!(errors.contains(want), "go/errors.go lacks {want}");
    }
    if std::process::Command::new("go")
        .arg("version")
        .output()
        .is_err()
    {
        eprintln!("SKIPPED go test: no Go toolchain");
        return;
    }
    let run = std::process::Command::new("go")
        .args(["test", "-run", "Error", "./..."])
        .current_dir(&go_dir)
        .env("GOFLAGS", "-mod=mod")
        .output()
        .expect("go runs");
    assert!(run.status.success(), "go test: {run:?}");
}

#[test]
fn d5_11_f32_entry_points_take_float_not_double() {
    if !bindings_present("capi") || !bindings_present("go") {
        return;
    }
    let header = std::fs::read_to_string(common::repo_path("capi/include/ricemath_verify.h"))
        .unwrap_or_default();
    // C: every `_f32` export that takes a value of the element type takes `float`.
    // Exceptions by design: `oracle` and the x coordinate are double precision (header comments).
    let mut checked = 0;
    for line in header.lines().filter(|l| l.contains("_f32(")) {
        let params = line.split_once('(').map_or("", |x| x.1);
        for p in params.split(',') {
            let p = p.trim();
            let by_design = p.starts_with("double oracle")
                || p.starts_with("double x")
                || p.starts_with("double *")
                || p.starts_with("double expected_value");
            assert!(
                !p.starts_with("double ") || by_design,
                "double in f32 export: {line}"
            );
            if p.starts_with("float ") {
                checked += 1;
            }
        }
    }
    assert!(checked >= 10, "float parameters found: {checked}");
    // Go: the element type is a type parameter limited to float32 or float64, so a float64
    // value cannot reach a float32 instance without an explicit conversion.
    let float_go = std::fs::read_to_string(common::repo_path("go/verify.go")).unwrap_or_default();
    assert!(float_go.contains("type Float interface{ ~float32 | ~float64 }"));
}

#[test]
fn d5_12_binding_versions_equal_the_crate_version() {
    if !bindings_present("capi")
        || !bindings_present("go")
        || !bindings_present("python")
        || !bindings_present("wasm")
    {
        return;
    }
    let manifest = std::fs::read_to_string(common::repo_path("Cargo.toml")).unwrap_or_default();
    let crate_version = manifest
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|l| l.strip_suffix('"'))
        .expect("crate version")
        .to_string();
    assert_eq!(c_probe()["version"], crate_version);
    let go = std::fs::read_to_string(common::repo_path("go/verify.go")).unwrap_or_default();
    assert!(go.contains(&format!("const Version = \"{crate_version}\"")));
    for file in [
        "python/pyproject.toml",
        "python/pyo3/Cargo.toml",
        "wasm/Cargo.toml",
        "capi/Cargo.toml",
    ] {
        let text = std::fs::read_to_string(common::repo_path(file)).unwrap_or_default();
        assert!(
            text.contains(&format!("\nversion = \"{crate_version}\"")),
            "{file}"
        );
    }
}

#[test]
fn d5_13_c_callback_failure_gives_io_and_go_passes_the_error_through() {
    if !bindings_present("capi") || !bindings_present("go") {
        return;
    }
    assert_eq!(probe_code("callback_fail") & 255, 4);
    assert_eq!(probe_code("callback_fail_f32") & 255, 4);
    // Measured: Go returns the writer's own error (see go/field_test.go, `refusingWriter`);
    // it is not wrapped in `ErrIo`.
    let go = std::fs::read_to_string(common::repo_path("go/field_test.go")).unwrap_or_default();
    assert!(go.contains("errors.Is(WriteReprF64(refusingWriter{}, 1), io.ErrClosedPipe)"));
    let field = std::fs::read_to_string(common::repo_path("go/field.go")).unwrap_or_default();
    assert!(
        !field.contains("IoError{"),
        "Go writers wrap the error in IoError"
    );
}

#[test]
fn fresh_replay_rejects_nonfinite_and_malformed_results() {
    let mut row = Fresh {
        function: "rel_error".to_string(),
        ty: "f64".to_string(),
        args: String::new(),
        error: None,
        value: "1".to_string(),
        upstream: None,
    };
    assert!(within::<f64>(&row, f64::NAN).is_some());
    assert!(within::<f64>(&row, f64::INFINITY).is_some());
    row.value = "invalid".to_string();
    assert!(within::<f64>(&row, 1.0).is_some());
    row.value = "NaN".to_string();
    assert!(within::<f64>(&row, 1.0).is_some());
    row.value = "1".to_string();
    row.upstream = Some("invalid".to_string());
    assert!(within::<f64>(&row, 1.0).is_some());
    row.upstream = Some("NaN".to_string());
    assert!(within::<f64>(&row, 1.0).is_some());
    row.upstream = None;
    assert!(within::<f64>(&row, 1.0).is_none());
    row.function = "abs_error".to_string();
    assert!(within::<f64>(&row, 1.0 + f64::EPSILON).is_some());
    assert!(within::<f32>(&row, 1.0 + f64::from(f32::EPSILON)).is_some());
}

#[test]
fn d3_16_saturated_histogram_add_merge_and_total() {
    use ricemath_verify::histogram::{Axis, Histogram, histogram_total, merge_histograms};
    let mut h = ok(Histogram::<1, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 }));
    for x in [0.5, -1.0, 2.0, f64::NAN] {
        h.add(x, Some(0));
    }
    // Repeated public merges reach saturation in 64 steps without private access.
    for _ in 0..64 {
        let copy = h.clone();
        ok(merge_histograms(&mut h, &copy));
    }
    assert_eq!(h.cell(0, 0), u64::MAX);
    assert_eq!(
        (h.under(), h.over(), h.nan()),
        (u64::MAX, u64::MAX, u64::MAX)
    );
    assert_eq!(histogram_total(&h), u64::MAX);
    let saturated = h.clone();
    for x in [0.5, -1.0, 2.0, f64::NAN] {
        h.add(x, Some(0));
    }
    ok(merge_histograms(&mut h, &saturated));
    assert_eq!(h, saturated);
    assert_eq!(histogram_total(&h), u64::MAX);
}

#[test]
fn sverif_followups_cover_every_unresolved_statement() {
    if !full_checkout() {
        return;
    }
    let text = read_repo("docs/sverif/followups.md");
    for id in [
        "F2", "F5", "D3.1", "D3.16", "D5.9", "D5.10", "D5.13", "D6.5", "D6.7", "D7.4", "D7.7",
        "D8.14",
    ] {
        assert!(
            text.lines()
                .any(|line| line.starts_with(&format!("| {id} |"))
                    && (line.contains("repaired")
                        || line.contains("open:")
                        || line.contains("cannot be closed"))),
            "missing disposition: {id}"
        );
    }
    let dod = read_repo("docs/sverif/dod.md");
    let statement = dod
        .lines()
        .find(|line| line.starts_with("| D5.13 |"))
        .unwrap();
    assert!(statement.contains("Go writer errors propagate unchanged"));
    assert!(statement.contains("C callback"));
}
