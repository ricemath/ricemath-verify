//! Tolerance fixture replays (routes O and X) and route P properties.
mod common;

use ricemath_verify::tolerance::{Tolerance, check, first_passing};
use ricemath_verify::ulp::ulp_distance;
use ricemath_verify::{Error, Float};

fn decode<T: Float>(text: &str) -> Result<(Vec<Tolerance<T>>, T, T), Error> {
    let (prefix, got) = text.rsplit_once(',').unwrap();
    let (tiers, expected) = prefix.rsplit_once(',').unwrap();
    let tiers = if tiers == "-" || tiers.is_empty() {
        Vec::new()
    } else {
        common::tiers::<T>(tiers)
            .into_iter()
            .map(|tier| match tier {
                common::Tier::AbsRel(a, r) => Tolerance::abs_rel(a, r),
                common::Tier::Ulps(n) => Ok(Tolerance::ulps(n)),
            })
            .collect::<Result<_, _>>()?
    };
    Ok((tiers, common::float::<T>(expected), common::float::<T>(got)))
}

fn replay<T: Float>() {
    let r = common::replay_exact("check", common::type_name::<T>(), |text| {
        let (tiers, expected, got) = decode::<T>(text)?;
        check(tiers.first().unwrap(), expected, got).map(|pass| pass.to_string())
    });
    assert_eq!(r.counts(), (653, 9, 331));
    let r = common::replay_exact("first_passing", common::type_name::<T>(), |text| {
        let (tiers, expected, got) = decode::<T>(text)?;
        first_passing(&tiers, expected, got)
            .map(|tier| tier.map_or_else(|| "none".to_string(), |i| i.to_string()))
    });
    assert_eq!(r.counts(), (120, 26, 0));
}

#[test]
fn replays_every_row() {
    replay::<f64>();
    replay::<f32>();
}

fn grid<T: Float>() -> [T; 11] {
    [
        -T::MAX,
        -T::TWO,
        -T::ONE,
        -T::MIN_POSITIVE,
        -T::ZERO,
        T::ZERO,
        T::from_bits_u64(1),
        T::MIN_POSITIVE,
        T::ONE,
        T::TWO,
        T::MAX,
    ]
}

fn properties<T: Float>() {
    let zero = Tolerance::ulps(0);
    let bounds = [T::ZERO, T::EPSILON, T::ONE, T::MAX];
    for expected in grid::<T>() {
        for got in grid::<T>() {
            assert_eq!(
                check(&zero, expected, got),
                Ok(ulp_distance(expected, got) == Some(0))
            );
            for abs in bounds {
                for rel in bounds {
                    let tight = Tolerance::abs_rel(abs, rel).unwrap();
                    let verdict = check(&tight, expected, got);
                    assert_eq!(
                        first_passing(&[tight], expected, got),
                        verdict.map(|pass| pass.then_some(0))
                    );
                    assert_eq!(verdict, check(&tight, -expected, -got));
                    if verdict == Ok(true) {
                        for larger in bounds.into_iter().filter(|&b| b >= abs) {
                            let loose = Tolerance::abs_rel(larger, rel).unwrap();
                            assert_eq!(check(&loose, expected, got), Ok(true));
                            assert_eq!(first_passing(&[tight, loose], expected, got), Ok(Some(0)));
                        }
                        // A relative-only bound at expected zero is outside the valid domain.
                        for larger in bounds.into_iter().filter(|&b| {
                            b >= rel && !(expected == T::ZERO && abs == T::ZERO && b > T::ZERO)
                        }) {
                            let loose = Tolerance::abs_rel(abs, larger).unwrap();
                            assert_eq!(check(&loose, expected, got), Ok(true));
                        }
                    }
                }
            }
            assert_eq!(
                first_passing(&[zero], expected, got),
                check(&zero, expected, got).map(|pass| pass.then_some(0))
            );
        }
    }
}

#[test]
fn finite_grid_properties() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn relative_only_zero_needs_an_absolute_scale() {
    let relative = Tolerance::abs_rel(0.0_f64, 1e-6).unwrap();
    let mixed = Tolerance::abs_rel(1e-300_f64, 1e-6).unwrap();
    for expected in [0.0, -0.0] {
        assert!(matches!(
            check(&relative, expected, 1e-301),
            Err(Error::InvalidInput {
                name: "expected",
                ..
            })
        ));
        assert_eq!(check(&mixed, expected, 1e-301), Ok(true));
    }
}

#[test]
fn validation_and_tier_order() {
    let bad_abs = Tolerance::AbsRel {
        abs: -1.0_f64,
        rel: f64::NAN,
    };
    let bad_rel = Tolerance::AbsRel {
        abs: 0.0_f64,
        rel: f64::INFINITY,
    };
    assert!(matches!(
        Tolerance::abs_rel(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "abs", .. })
    ));
    assert!(matches!(
        check(&bad_abs, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "abs", .. })
    ));
    assert!(matches!(
        check(&bad_rel, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "rel", .. })
    ));
    assert!(matches!(
        first_passing::<f64>(&[], 1.0, 1.0),
        Err(Error::InvalidInput { name: "tiers", .. })
    ));
    let exact = Tolerance::ulps(0);
    assert_eq!(first_passing(&[exact, bad_abs], 1.0, 1.0), Ok(Some(0)));
    assert!(matches!(
        first_passing(&[exact, bad_abs, Tolerance::ulps(u64::MAX)], 1.0, 2.0),
        Err(Error::InvalidInput { name: "abs", .. })
    ));
    assert_eq!(
        first_passing(&[exact, Tolerance::ulps(u64::MAX)], 1.0, 2.0),
        Ok(Some(1))
    );
    assert_eq!(first_passing(&[exact], 1.0, 2.0), Ok(None));
    assert!(Tolerance::abs_rel(-0.0_f32, -0.0).is_ok());
}

#[test]
fn special_values_use_class_match_before_numeric_rules() {
    let zero = Tolerance::ulps(0);
    assert_eq!(check(&zero, f64::NAN, -f64::NAN), Ok(true));
    for expected in [f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(check(&zero, expected, expected), Ok(true));
        assert_eq!(ulp_distance(expected, expected), Some(0));
        assert_eq!(check(&zero, expected, -expected), Ok(false));
        assert_eq!(check(&zero, expected, f64::MAX), Ok(false));
    }
    let relative = Tolerance::abs_rel(0.0_f64, 1.0).unwrap();
    assert_eq!(check(&relative, 0.0, f64::INFINITY), Ok(false));
    let huge = Tolerance::abs_rel(f64::MAX, 2.0).unwrap();
    assert_eq!(check(&huge, f64::MAX, -f64::MAX), Ok(true));
    let finite = Tolerance::abs_rel(f64::MAX, 0.0).unwrap();
    assert_eq!(check(&finite, f64::MAX, -f64::MAX), Ok(false));
}
