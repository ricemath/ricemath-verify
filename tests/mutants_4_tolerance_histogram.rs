//! Boundary tests at the places of the mutants that `docs/mutants/4-tolerance-histogram.md`
//! lists as equivalent: they fix the behaviour a user can see there (`None` for NaN, the last
//! bins of `error_bin`, the smallest passing bound of `min_rel`, equal entries in a norm).
//! Reference values come from exact mathematics.

use ricemath_verify::tolerance::min_rel;
use ricemath_verify::vector::l2_norm;
use ricemath_verify::{error_bin, ulp_distance};

#[test]
fn ulp_distance_with_a_nan_is_none_for_every_other_input() {
    let nan = f64::NAN;
    let other_nan = f64::from_bits(f64::NAN.to_bits() | 1);
    for x in [
        0.0,
        -0.0,
        1.0,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        nan,
        other_nan,
    ] {
        assert_eq!(ulp_distance(nan, x), None);
        assert_eq!(ulp_distance(x, nan), None);
    }
    assert_eq!(ulp_distance(f32::NAN, f32::INFINITY), None);
    assert_eq!(ulp_distance(f32::NAN, f32::NAN), None);
}

#[test]
fn error_bin_at_the_ends_of_the_bins_range() {
    // Bit length of u64::MAX is 64; with 3 bins the last finite bin is 1.
    assert_eq!(error_bin(3, Some(u64::MAX)), Ok(1));
    assert_eq!(error_bin(3, Some(1)), Ok(1));
    assert_eq!(error_bin(3, Some(0)), Ok(0));
    assert_eq!(error_bin(3, None), Ok(2));
    assert_eq!(error_bin(66, Some(1 << 63)), Ok(64));
    assert_eq!(error_bin(66, Some((1 << 63) - 1)), Ok(63));
    assert_eq!(error_bin(66, None), Ok(65));
}

/// `r` passes (`r * scale >= d`) and the value just below `r` fails.
fn assert_smallest_passing_f64(expected: f64, got: f64) {
    let r = min_rel(expected, got).expect("finite bound");
    let d = (got - expected).abs();
    let scale = expected.abs();
    assert!(r > 0.0, "{expected} {got}");
    assert!(r * scale >= d, "{expected} {got}");
    let below = f64::from_bits(r.to_bits() - 1);
    assert!(below * scale < d, "{expected} {got}");
}

fn assert_smallest_passing_f32(expected: f32, got: f32) {
    let r = min_rel(expected, got).expect("finite bound");
    let d = (got - expected).abs();
    let scale = expected.abs();
    assert!(r > 0.0, "{expected} {got}");
    assert!(r * scale >= d, "{expected} {got}");
    let below = f32::from_bits(r.to_bits() - 1);
    assert!(below * scale < d, "{expected} {got}");
}

#[test]
fn min_rel_gives_the_smallest_passing_bound() {
    let tiny = f64::from_bits(1);
    let cases = [
        (2.0, 3.0),
        (3.0, 2.0),
        (-3.0, 7.0),
        (1.0, 1.0 + f64::EPSILON),
        (f64::MAX, f64::MAX / 2.0),
        (tiny, 3.0 * tiny),
        (1.0e300, 3.0e-300),
        (3.0e-300, 1.0e7),
        (f64::MIN_POSITIVE, 0.0),
    ];
    for (e, g) in cases {
        assert_smallest_passing_f64(e, g);
    }
    let tiny32 = f32::from_bits(1);
    for (e, g) in [
        (2.0_f32, 3.0),
        (tiny32, 5.0 * tiny32),
        (1.0e30, 1.0e-30),
        (1.0e-30, 7.0),
    ] {
        assert_smallest_passing_f32(e, g);
    }
    // Exact: |3 - 2| / 2 = 0.5, and |1 - 1| gives 0.
    assert_eq!(
        min_rel(2.0_f64, 3.0).map(f64::to_bits),
        Ok(0.5_f64.to_bits())
    );
    assert_eq!(min_rel(5.0_f64, 5.0).map(f64::to_bits), Ok(0));
}

#[test]
fn l2_norm_of_equal_magnitudes_is_exact() {
    // sqrt(4 * 2^2) = 4 exactly; sqrt(2 * 0) = +0.
    assert_eq!(
        l2_norm(&[-2.0_f64, 2.0, -2.0, 2.0]).map(f64::to_bits),
        Ok(4.0_f64.to_bits())
    );
    assert_eq!(l2_norm(&[-0.0_f64, 0.0]).map(f64::to_bits), Ok(0));
    assert_eq!(
        l2_norm(&[3.0_f32, -3.0, 3.0, -3.0]).map(f32::to_bits),
        Ok(6.0_f32.to_bits())
    );
}
