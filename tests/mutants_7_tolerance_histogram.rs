//! Boundary tests at the places of the 7 uncaught mutants; they pass with the real code.
//! Each mutant is listed as equivalent in `docs/mutants/7-tolerance-histogram.md`.

use ricemath_verify::tolerance::min_rel;
use ricemath_verify::vector::l2_norm;
use ricemath_verify::{error_bin, ulp_distance};

#[test]
fn error_bin_end_bins() {
    assert_eq!(error_bin(3, None), Ok(2));
    assert_eq!(error_bin(66, None), Ok(65));
    assert_eq!(error_bin(66, Some(u64::MAX)), Ok(64));
    assert_eq!(error_bin(3, Some(u64::MAX)), Ok(1));
}

#[test]
fn ulp_distance_with_one_nan_is_none() {
    assert_eq!(ulp_distance(f64::NAN, 1.0), None);
    assert_eq!(ulp_distance(1.0_f32, f32::NAN), None);
    assert_eq!(ulp_distance(f64::NAN, f64::NAN), None);
    assert_eq!(ulp_distance(f64::MAX, f64::INFINITY), None);
}

#[test]
fn given_finite_inputs_when_min_rel_is_found_then_only_the_bound_passes() {
    let tiny = f64::from_bits(1);
    for (expected, got) in [
        (2.0_f64, 3.0),
        (tiny, 3.0 * tiny),
        (f64::MAX, f64::MAX / 2.0),
    ] {
        let bound = min_rel(expected, got).expect("finite relative bound");
        let difference = (got - expected).abs();
        assert!(bound > 0.0);
        assert!(bound * expected.abs() >= difference);
        let below = f64::from_bits(bound.to_bits() - 1);
        assert!(below * expected.abs() < difference);
    }
    let tiny = f32::from_bits(1);
    for (expected, got) in [
        (2.0_f32, 3.0),
        (tiny, 3.0 * tiny),
        (f32::MAX, f32::MAX / 2.0),
    ] {
        let bound = min_rel(expected, got).expect("finite relative bound");
        let difference = (got - expected).abs();
        assert!(bound > 0.0);
        assert!(bound * expected.abs() >= difference);
        let below = f32::from_bits(bound.to_bits() - 1);
        assert!(below * expected.abs() < difference);
    }
}

#[test]
fn given_equal_magnitudes_when_norm_is_computed_then_signs_do_not_change_it() {
    assert_eq!(
        l2_norm(&[-2.0_f64, 2.0, -2.0, 2.0]).map(f64::to_bits),
        Ok(4.0_f64.to_bits())
    );
    assert_eq!(l2_norm(&[-0.0_f64, 0.0]).map(f64::to_bits), Ok(0));
    assert_eq!(
        l2_norm(&[-2.0_f32, 2.0, -2.0, 2.0]).map(f32::to_bits),
        Ok(4.0_f32.to_bits())
    );
    assert_eq!(l2_norm(&[-0.0_f32, 0.0]).map(f32::to_bits), Ok(0));
}
