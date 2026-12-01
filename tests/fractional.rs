//! Replay (routes O and X) and property (route P) tests of fractional ULP error.
mod common;

use ricemath_verify::fractional::ulp_error;
use ricemath_verify::ulp::ulp_size;
use ricemath_verify::{Error, Float};

fn replay<T: Float>(args: &str) -> Result<f64, Error> {
    let (oracle, got) = args.split_once(',').unwrap_or_default();
    ulp_error(common::float::<f64>(oracle), common::float::<T>(got))
}

#[test]
fn ulp_error_replays_every_row() {
    let r = common::replay_values::<f64, _>("ulp_error", replay::<f64>);
    assert_eq!(r.counts(), (51, 4, 47));
    let r = common::replay_values_in::<f64, _>("ulp_error", "f32", replay::<f32>);
    assert_eq!(r.counts(), (51, 3, 41));
}

fn equal_values<T: Float>() {
    for x in [
        T::ZERO,
        -T::ZERO,
        T::from_bits_u64(1),
        -T::from_bits_u64(1),
        T::MIN_POSITIVE,
        T::from_f64(0.1),
        T::ONE,
        -T::MAX,
        T::MAX,
    ] {
        assert_eq!(ulp_error(x.to_f64(), x), Ok(0.0), "{x:?}");
    }
    assert_eq!(ulp_error(0.0, -T::ZERO), Ok(0.0));
}

#[test]
fn equal_finite_values_have_zero_error() {
    equal_values::<f64>();
    equal_values::<f32>();
}

fn adjacent_values<T: Float>() {
    for start in [
        T::from_bits_u64(2),
        T::from_f64(1.5),
        T::from_f64(7.25),
        T::MAX,
    ] {
        // Walk both signs, including subnormals and the last finite binade.
        for offset in 1..=32 {
            let x = T::from_bits_u64(start.to_bits_u64() - 1 + offset);
            if !x.is_finite() {
                break;
            }
            let up = T::from_bits_u64(x.to_bits_u64() + 1);
            if up.is_finite() {
                assert_eq!(ulp_error(x.to_f64(), up), Ok(1.0), "{x:?}");
            }
            let down = T::from_bits_u64(x.to_bits_u64() - 1);
            assert_eq!(ulp_error(-x.to_f64(), -down), Ok(1.0), "{x:?}");
        }
    }
}

#[test]
fn next_up_of_non_power_of_two_is_one_ulp_away() {
    adjacent_values::<f64>();
    adjacent_values::<f32>();
}

fn sign_symmetry<T: Float>() {
    for oracle in [0.0, -0.0, 1e-40, 0.1, 1.0, 3.25, T::MAX.to_f64()] {
        for got in [T::ZERO, T::from_f64(oracle), -T::MAX, T::MAX] {
            assert_eq!(ulp_error(oracle, got), ulp_error(-oracle, -got));
        }
    }
}

#[test]
fn simultaneous_negation_keeps_the_error() {
    sign_symmetry::<f64>();
    sign_symmetry::<f32>();
}

#[test]
fn f32_error_uses_f64_arithmetic_and_f32_spacing() {
    for x in [
        0.0_f32,
        f32::from_bits(1),
        f32::from_bits(0x007F_FFFF),
        f32::MIN_POSITIVE,
        0.5,
        1.0,
        3.25,
        f32::MAX,
    ] {
        for oracle in [f64::from(x), -f64::from(x)] {
            let u = f64::from(ulp_size(x).unwrap_or_default());
            for got in [0.0_f32, x, -x, 1.5, -f32::MAX, f32::MAX] {
                assert_eq!(
                    ulp_error(oracle, got),
                    Ok((f64::from(got) - oracle).abs() / u)
                );
            }
        }
    }
}

#[test]
fn f32_rounding_is_at_most_half_an_ulp() {
    for exponent in [-125, -60, -1, 0, 30, 126] {
        let x = Float::ldexp(1.5_f32, exponent);
        let u = f64::from(ulp_size(x).unwrap_or_default());
        for fraction in [-0.5, -0.25, 0.0, 0.25, 0.5] {
            let oracle = f64::from(x) + fraction * u;
            let error = ulp_error(oracle, <f32 as Float>::from_f64(oracle));
            assert!(matches!(error, Ok(e) if e <= 0.5));
        }
    }
}

#[test]
fn oracle_binade_is_chosen_before_rounding_to_f32() {
    for exponent in [-100, 0, 100] {
        let edge = Float::ldexp(1.0_f64, exponent);
        let oracle = f64::from_bits(edge.to_bits() - 1);
        let got = <f32 as Float>::from_f64(edge);
        let below = f32::from_bits(got.to_bits() - 1);
        let u = f64::from(ulp_size(below).unwrap_or_default());
        assert_eq!(ulp_error(oracle, got), Ok((edge - oracle) / u));
    }
}

#[test]
fn input_checks_follow_signature_order_and_overflow_is_reported() {
    for oracle in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        assert!(matches!(
            ulp_error(oracle, f32::NAN),
            Err(Error::InvalidInput { name: "oracle", .. })
        ));
    }
    for got in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            ulp_error(1.0, got),
            Err(Error::InvalidInput { name: "got", .. })
        ));
    }
    assert!(matches!(
        ulp_error(f64::MAX, -f64::MAX),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ulp_error(0.0, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}
