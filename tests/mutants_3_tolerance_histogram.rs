//! Tests for mutants that the other test files did not catch: `growth_fit` with a constant
//! error, where exact mathematics gives the slope 0 and the intercept `log2(error)`.

use ricemath_verify::score::growth_fit;

/// Pairs of sizes whose base-2 logarithms are not integers, so the centred values carry
/// rounding and their sum is not always exactly 0.
const SIZES: [[f64; 2]; 8] = [
    [3.0, 5.0],
    [3.0, 7.0],
    [5.0, 11.0],
    [6.0, 10.0],
    [7.0, 13.0],
    [10.0, 1000.0],
    [3.0, 1_000_000.0],
    [17.0, 99.0],
];

/// Errors whose base-2 logarithms are far from 0, so a shift of every centred error by a
/// constant is large.
const ERRORS: [f64; 3] = [3.0, 1.0e-12, 1.0e12];

#[test]
fn growth_fit_of_a_constant_error_has_slope_zero_f64() {
    for sizes in SIZES {
        for e in ERRORS {
            let (p, c) = growth_fit(&sizes, &[e, e]).unwrap();
            // With two equal errors the mean of log2(e) is exact, so every centred error is 0.
            assert_eq!(p.to_bits(), 0.0_f64.to_bits(), "slope for {sizes:?}, {e}");
            assert_eq!(
                c.to_bits(),
                libm::log2(e).to_bits(),
                "intercept for {sizes:?}, {e}"
            );
        }
    }
}

#[test]
fn growth_fit_of_a_constant_error_has_slope_zero_f32() {
    let pairs: [[f32; 2]; 6] = [
        [3.0, 5.0],
        [3.0, 7.0],
        [5.0, 11.0],
        [6.0, 10.0],
        [7.0, 13.0],
        [17.0, 99.0],
    ];
    for sizes in pairs {
        for e in [3.0_f32, 1.0e-12, 1.0e12] {
            let (p, _) = growth_fit(&sizes, &[e, e]).unwrap();
            assert_eq!(p.to_bits(), 0.0_f32.to_bits(), "slope for {sizes:?}, {e}");
        }
    }
}
