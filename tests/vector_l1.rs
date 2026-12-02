//! Vector L1 and ULP scores: generated routes O/X and algebraic route P.
mod common;
use ricemath_verify::vector::{l1_norm, l2_norm, max_ulp_distance, rel_l1_error};
use ricemath_verify::{Error, Float};

#[test]
fn sequential_sum_and_first_maximum() {
    assert_eq!(l1_norm(&[1.0_f64, -2.0, 3.0]), Ok(6.0));
    assert_eq!(rel_l1_error(&[1.0_f32, -1.0], &[1.5, -1.5]), Ok(0.5));
    assert_eq!(max_ulp_distance(&[1.0_f64; 3], &[1.0, 2.0, 2.0]), Ok((1 << 52, 1)));
}
