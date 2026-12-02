//! Minimum passing bounds: exact generated O/X routes and minimality properties.
mod common;
use ricemath_verify::tolerance::{Tolerance, check, min_abs, min_rel};
use ricemath_verify::{Error, Float};

fn properties<T: Float>() {
    // Given finite pairs, when a minimum is found, then it passes and its predecessor fails.
    let tiny = T::from_bits_u64(1);
    for e in [T::ONE, -T::ONE, T::MAX, tiny, tiny * T::TWO] {
        for g in [e, T::ZERO, e / T::TWO, tiny, -tiny] {
            if let Ok(a) = min_abs(e, g) {
                assert_eq!(min_abs(g, e), Ok(a));
                assert_eq!(
                    check(
                        &Tolerance::AbsRel {
                            abs: a,
                            rel: T::ZERO
                        },
                        e,
                        g
                    ),
                    Ok(true)
                );
                if a > T::ZERO {
                    let p = T::from_bits_u64(a.to_bits_u64() - 1);
                    assert_eq!(
                        check(
                            &Tolerance::AbsRel {
                                abs: p,
                                rel: T::ZERO
                            },
                            e,
                            g
                        ),
                        Ok(false)
                    );
                }
            }
            if let Ok(r) = min_rel(e, g) {
                assert_eq!(min_rel(-e, -g), Ok(r));
                assert_eq!(
                    check(
                        &Tolerance::AbsRel {
                            abs: T::ZERO,
                            rel: r
                        },
                        e,
                        g
                    ),
                    Ok(true)
                );
                if r > T::ZERO {
                    let p = T::from_bits_u64(r.to_bits_u64() - 1);
                    assert_eq!(
                        check(
                            &Tolerance::AbsRel {
                                abs: T::ZERO,
                                rel: p
                            },
                            e,
                            g
                        ),
                        Ok(false)
                    );
                } else {
                    assert_eq!(r.to_bits_u64(), 0);
                }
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
        if f[3] != "-" {
            assert_eq!(common::token(&result.unwrap_err()), f[3], "{line}");
            counts[n].1 += 1;
        } else {
            let result = result.unwrap();
            for oracle in [f[4], f[5]] {
                assert_eq!(
                    result.to_bits_u64(),
                    common::floats::<T>(oracle)[0].to_bits_u64(),
                    "{line}"
                );
            }
            let e = a[0];
            let g = a[1];
            let tier = |v| {
                if n == 0 {
                    Tolerance::AbsRel {
                        abs: v,
                        rel: T::ZERO,
                    }
                } else {
                    Tolerance::AbsRel {
                        abs: T::ZERO,
                        rel: v,
                    }
                }
            };
            assert_eq!(check(&tier(result), e, g), Ok(true), "{line}");
            if result > T::ZERO {
                assert_eq!(
                    check(&tier(T::from_bits_u64(result.to_bits_u64() - 1)), e, g),
                    Ok(false),
                    "{line}"
                );
            }
            counts[n].2 += 1;
        }
    }
    assert_eq!(counts, [(40, 6, 34), (40, 10, 30)]);
}
#[test]
fn generated_rows_routes_o_and_x() {
    replay::<f32>();
    replay::<f64>();
}
