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
                assert_eq!(check(&Tolerance::AbsRel { abs: a, rel: T::ZERO }, e, g), Ok(true));
                if a > T::ZERO {
                    let p = T::from_bits_u64(a.to_bits_u64() - 1);
                    assert_eq!(check(&Tolerance::AbsRel { abs: p, rel: T::ZERO }, e, g), Ok(false));
                }
            }
            if let Ok(r) = min_rel(e, g) {
                assert_eq!(min_rel(-e, -g), Ok(r));
                assert_eq!(check(&Tolerance::AbsRel { abs: T::ZERO, rel: r }, e, g), Ok(true));
                if r > T::ZERO {
                    let p = T::from_bits_u64(r.to_bits_u64() - 1);
                    assert_eq!(check(&Tolerance::AbsRel { abs: T::ZERO, rel: p }, e, g), Ok(false));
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
        assert!(matches!(f(f64::NAN, f64::INFINITY), Err(Error::InvalidInput { name: "expected", .. })));
        assert!(matches!(f(0.0, f64::INFINITY), Err(Error::InvalidInput { name: "got", .. })));
        assert!(matches!(f(f64::MAX, -f64::MAX), Err(Error::NoValue { .. })));
    }
    for e in [0.0_f64, -0.0] {
        assert_eq!(min_abs(e, -e).unwrap().to_bits(), 0);
        assert!(matches!(min_rel(e, e), Err(Error::InvalidInput { name: "expected", reason: "is 0 and the tolerance is relative only" })));
    }
}
