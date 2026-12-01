//! Each Rust block of the pages written by the documentation rows, as one test.

/// README.md, "Compute the ULP distance and relative error of a result".
#[test]
fn readme_compute_ulp_distance_and_relative_error() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{rel_error, ulp_distance};

    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + 2);
    assert_eq!(ulp_distance(expected, got), Some(2));
    assert!(rel_error(expected, got)? < 4.0 * f64::EPSILON);
    Ok(())
}

/// README.md, "Errors and input rules".
#[test]
fn readme_errors_and_input_rules() {
    use ricemath_verify::{Error, rel_error};

    let result = rel_error(0.0_f64, 1.0);
    assert!(matches!(result, Err(Error::InvalidInput { .. })));
}
