//! Minimum passing bounds: exact generated O/X routes and minimality properties.
mod common;
use ricemath_verify::tolerance::{Tolerance, check, min_abs, min_rel};
use ricemath_verify::{Error, Float};

fn passing_minimum<T: Float>(e: T, g: T, bound: T, relative: bool) {
    let tier = |v| {
        let (abs, rel) = if relative { (T::ZERO, v) } else { (v, T::ZERO) };
        Tolerance::AbsRel { abs, rel }
    };
    assert_eq!(check(&tier(bound), e, g), Ok(true));
    if bound > T::ZERO {
        let previous = T::from_bits_u64(bound.to_bits_u64() - 1);
        assert_eq!(check(&tier(previous), e, g), Ok(false));
    } else {
        assert_eq!(bound.to_bits_u64(), 0);
    }
}
fn properties<T: Float>() {
    // Given finite pairs, when measured, then minima pass and satisfy both symmetries.
    let tiny = T::from_bits_u64(1);
    for e in [T::ONE, -T::ONE, T::MAX, tiny, tiny * T::TWO] {
        for g in [e, T::ZERO, e / T::TWO, tiny, -tiny] {
            if let Ok(a) = min_abs(e, g) {
                assert_eq!(min_abs(g, e), Ok(a));
                passing_minimum(e, g, a, false);
            }
            if let Ok(r) = min_rel(e, g) {
                assert_eq!(min_rel(-e, -g), Ok(r));
                passing_minimum(e, g, r, true);
            }
        }
    }
}
#[test]
fn route_p_both_types() {
    properties::<f32>();
    properties::<f64>();
}
#[test]
fn validation_order_and_zero_rule() {
    // Given invalid inputs, when measured, then signature order precedes the zero rule.
    for f in [min_abs::<f64>, min_rel::<f64>] {
        assert!(matches!(
            f(f64::NAN, f64::INFINITY),
            Err(Error::InvalidInput {
                name: "expected",
                ..
            })
        ));
        assert!(matches!(
            f(0.0, f64::INFINITY),
            Err(Error::InvalidInput { name: "got", .. })
        ));
        assert!(matches!(f(f64::MAX, -f64::MAX), Err(Error::NoValue { .. })));
    }
    for e in [0.0_f64, -0.0] {
        assert_eq!(min_abs(e, -e).unwrap().to_bits(), 0);
        assert!(matches!(
            min_rel(e, e),
            Err(Error::InvalidInput {
                name: "expected",
                reason: "is 0 and the tolerance is relative only"
            })
        ));
    }
}

fn replay<T: Float>() {
    // Given generated O/X rows, when replayed, then bits and typed errors agree exactly.
    let report = common::replay_exact("abs_error", common::type_name::<T>(), |s| {
        let a = common::floats::<T>(s);
        min_abs(a[0], a[1]).map(common::hex)
    });
    assert_eq!(report.rows, 173);
    let mut counts = [(0, 0, 0); 2];
    let mut lines = include_str!("data/tolerance_min.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'));
    assert_eq!(lines.next(), Some("function\ttype\targs\terror\tvalue\tx"));
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 6);
        if f[1] != common::type_name::<T>() {
            continue;
        }
        let n = match f[0] {
            "min_abs" => 0,
            "min_rel" => 1,
            other => panic!("unknown {other}"),
        };
        counts[n].0 += 1;
        let a = common::floats::<T>(f[2]);
        let result = if n == 0 {
            min_abs(a[0], a[1])
        } else {
            min_rel(a[0], a[1])
        };
        if f[3] == "-" {
            let result = result.unwrap();
            for oracle in [f[4], f[5]] {
                assert_eq!(
                    result.to_bits_u64(),
                    common::floats::<T>(oracle)[0].to_bits_u64(),
                    "{line}"
                );
            }
            passing_minimum(a[0], a[1], result, n == 1);
            counts[n].2 += 1;
        } else {
            assert_eq!(common::token(&result.unwrap_err()), f[3], "{line}");
            counts[n].1 += 1;
        }
    }
    assert_eq!(counts, [(40, 6, 34), (40, 10, 30)]);
}
#[test]
fn generated_rows_routes_o_and_x() {
    replay::<f32>();
    replay::<f64>();
}
