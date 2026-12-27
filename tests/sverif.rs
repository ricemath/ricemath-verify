//! SVERIF-2 checks: the replay of the fresh oracle points of
//! `tests/sverif/generated/fresh_points.tsv` and the tests of the statements of
//! `docs/sverif/dod.md` that had no test before, including the ctypes function
//! inventory and field bindings noted in `docs/sverif/report.md`.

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

/// Checks `y` against the oracle `o` with the bound `4 (eps |o| + tiny)` of the route
/// tolerances (and route X with `bound + |x - o|`); returns a failure text.
fn within<T: Float>(row: &Fresh, y: f64) -> Option<String> {
    let o: f64 = row.value.parse().unwrap_or(f64::NAN);
    let bound = 4.0 * (T::EPSILON.to_f64() * o.abs() + T::MIN_POSITIVE.to_f64());
    if (y - o).abs() > bound {
        return Some(format!(
            "{} {} {}: want {o:e}, got {y:e}",
            row.function, row.ty, row.args
        ));
    }
    let x = row.upstream.as_ref()?.parse::<f64>().ok()?;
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
                if text.as_deref().ok() != Some(row.value.as_str()) {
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
                let o: f64 = row.value.parse().unwrap_or(f64::NAN);
                if (y - o).abs() > 4.0 * (f64::EPSILON * o.abs() + f64::MIN_POSITIVE) {
                    failed.push(format!("ulp_error {}: want {o:e}, got {y:e}", row.args));
                }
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
    .filter(|f| {
        let declared = stub.contains(&format!("def {f}("));
        // The builtin-named list export uses an explicit typed re-export.
        let reexported = *f == "list"
            && stub.lines().any(|line| line == "from ._list import list_fields as list")
            && std::fs::read_to_string(common::repo_path("python/pyrmathverify/_list.pyi"))
                .is_ok_and(|source| {
                    source.contains("def list_fields(text: str, separator: str) -> tuple[str, ...]:")
                });
        !declared && !reexported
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

#[test]
fn python_ctypes_matches_rust_bins_and_propagates_writer_failure() {
    use core::fmt::Write as _;
    use ricemath_verify::histogram::{Axis, XBin, error_bin, x_bin};
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    let script = common::repo_path("python/tests/test_missing_functions.py");
    let library = common::repo_path("target/release/libricemath_verify_capi.so");
    if !script.is_file() || !library.is_file() {
        println!("SKIP: Python source and built C shared library are needed");
        return;
    }
    let mut input = String::new();
    for row in common::exact_rows()
        .into_iter()
        .filter(|row| matches!(row.function.as_str(), "x_bin" | "error_bin"))
    {
        let parts: Vec<&str> = row.args.split(',').collect();
        let result = if row.function == "x_bin" {
            let lo = common::float::<f64>(parts[1]);
            let hi = common::float::<f64>(parts[2]);
            let axis = if parts[0] == "linear" {
                Axis::Linear { lo, hi }
            } else {
                Axis::Log10 { lo, hi }
            };
            x_bin(&axis, parts[3].parse().unwrap(), common::float(parts[4])).map(|bin| match bin {
                XBin::Bin(index) => format!("bin:{index}"),
                XBin::Under => "under".into(),
                XBin::Over => "over".into(),
                XBin::Nan => "nan".into(),
            })
        } else {
            let ulps = (parts[1] != "none").then(|| parts[1].parse().unwrap());
            error_bin(parts[0].parse().unwrap(), ulps).map(|bin| bin.to_string())
        };
        let (error, value) = match result {
            Ok(value) => ("-".to_string(), value),
            Err(Error::InvalidInput { name, .. }) => (format!("InvalidInput:{name}"), "-".into()),
            Err(error) => panic!("unexpected bin error: {error:?}"),
        };
        writeln!(input, "{}\t{}\t{error}\t{value}", row.function, row.args).unwrap();
    }
    let start = std::time::Instant::now();
    let mut child = Command::new("python3")
        .arg(script)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONPATH", common::repo_path("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_VERIFY_LIB", library)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start Python ctypes regression");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(start.elapsed() < core::time::Duration::from_secs(60));
}
