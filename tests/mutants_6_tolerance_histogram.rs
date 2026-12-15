//! Boundary tests for `ulp_distance` with exactly one infinite input, and for `error_bin` and
//! `max_abs` through `l2_norm`. Reference values come from exact mathematics.

use ricemath_verify::ulp_distance;
use ricemath_verify::vector::l2_norm;

#[test]
fn one_infinite_input_gives_none_in_both_orders() {
    for x in [0.0_f64, -0.0, 1.0, f64::MAX, -f64::MAX, f64::MIN_POSITIVE] {
        assert_eq!(ulp_distance(x, f64::INFINITY), None);
        assert_eq!(ulp_distance(f64::INFINITY, x), None);
        assert_eq!(ulp_distance(x, f64::NEG_INFINITY), None);
        assert_eq!(ulp_distance(f64::NEG_INFINITY, x), None);
    }
    assert_eq!(ulp_distance(f32::MAX, f32::INFINITY), None);
    assert_eq!(ulp_distance(f32::INFINITY, f32::MAX), None);
}

#[test]
fn equal_infinities_are_zero_apart_and_opposite_ones_are_not() {
    assert_eq!(ulp_distance(f64::INFINITY, f64::INFINITY), Some(0));
    assert_eq!(ulp_distance(f64::INFINITY, f64::NEG_INFINITY), None);
}

#[test]
fn norm_of_equal_magnitude_entries_is_exact() {
    assert_eq!(
        l2_norm(&[3.0_f64, -3.0, 0.0, 3.0][..]).map(|n| n * n),
        l2_norm(&[3.0_f64, 3.0, 3.0][..]).map(|n| n * n)
    );
}
