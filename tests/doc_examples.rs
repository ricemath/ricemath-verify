//! Runnable guide examples and checks that guide blocks stay in sync with these tests.

#[test]
fn absolute_and_relative_error_of_a_computed_value_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{abs_error, rel_error};

    let expected = 4.0_f64; // metres
    let got = 5.0_f64; // metres
    let absolute = abs_error(expected, got)?;
    let relative = rel_error(expected, got)?;
    println!("absolute={absolute} m; relative={relative}");
    assert_eq!((absolute, relative), (1.0, 0.25));
    assert!(rel_error(0.0_f32, 1.0).is_err());
    assert!(abs_error(f32::MAX, -f32::MAX).is_err());
    Ok(())
}

#[test]
fn ulp_distance_of_two_floats_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{class_match, ulp_distance, ulp_size};

    let expected = 0.1_f64; // dimensionless
    let got = f64::from_bits(expected.to_bits() + 2);
    let distance = ulp_distance(expected, got);
    let spacing = ulp_size(expected)?;
    println!("distance={distance:?} ULP steps; spacing={spacing}");
    assert_eq!(distance, Some(2));
    assert_eq!(ulp_distance(0.0_f32, -0.0), Some(0));
    assert!(!class_match(0.0_f32, -0.0));
    assert_eq!(ulp_distance(f64::MAX, f64::INFINITY), None);
    Ok(())
}

#[test]
fn check_result_against_tolerance_tiers_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{Tolerance, check, first_passing};

    let expected = 1.0_f64; // dimensionless
    let got = f64::from_bits(expected.to_bits() + 2);
    let tiers = [Tolerance::ulps(0), Tolerance::ulps(2)];
    let tier = first_passing(&tiers, expected, got)?;
    let bound = Tolerance::abs_rel(0.25_f64, 0.0)?;
    let passes = check(&bound, 1.0, 1.25)?;
    println!("first tier={tier:?}; absolute bound passes={passes}");
    assert_eq!(tier, Some(1));
    assert!(passes);
    let relative_only = Tolerance::abs_rel(0.0_f32, f32::EPSILON)?;
    assert!(check(&relative_only, 0.0, 0.0).is_err());
    Ok(())
}

#[test]
fn norm_errors_of_vectors_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{l2_norm, max_abs_error, rel_l2_error, rel_max_error};

    let expected = [3.0_f64, -4.0]; // metres per component
    let got = [3.0_f64, -3.0]; // metres per component
    let norm = l2_norm(&expected)?;
    let relative_l2 = rel_l2_error(&expected, &got)?;
    let relative_max = rel_max_error(&expected, &got)?;
    let largest = max_abs_error(&expected, &got)?;
    println!(
        "norm={norm} m; relative L2={relative_l2}; relative max={relative_max}; largest={largest:?} (m, index)"
    );
    assert_eq!(
        (norm, relative_l2, relative_max, largest),
        (5.0, 0.2, 0.25, (1.0, 1))
    );
    assert!(rel_l2_error(&[0.0_f32], &[1.0]).is_err());
    assert!(l2_norm(&[f32::MAX, f32::MAX]).is_err());
    Ok(())
}

#[test]
fn error_in_ulps_of_an_oracle_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::ulp_error;

    let oracle = 1.0 + f64::from(f32::EPSILON) / 4.0; // dimensionless, f64
    let got = 1.0_f32; // dimensionless, computed in f32
    let error = ulp_error(oracle, got)?;
    println!("error={error} f32 ULP");
    assert_eq!(error, 0.25);
    assert_eq!(ulp_error(0.0, -0.0_f32), Ok(0.0));
    assert!(ulp_error(f64::MAX, 1.0_f32).is_err());
    Ok(())
}

#[test]
fn guide_pages_have_sections_and_tested_rust_blocks() {
    // Given the first five README tasks, when read, then each guide has a tested block.
    let pages = [
        include_str!("../docs/guide/absolute-and-relative-error-of-a-computed-value.md"),
        include_str!("../docs/guide/ulp-distance-of-two-floats.md"),
        include_str!("../docs/guide/check-result-against-tolerance-tiers.md"),
        include_str!("../docs/guide/norm-errors-of-vectors.md"),
        include_str!("../docs/guide/error-in-ulps-of-an-oracle.md"),
    ];
    let normalize = |s: &str| s.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let tests = normalize(include_str!("doc_examples.rs"));
    for page in pages {
        assert!(page.lines().count() <= 70);
        for section in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "missing {section}");
        }
        let mut blocks = 0;
        for rest in page.split("```rust\n").skip(1) {
            let (block, _) = rest.split_once("```").unwrap_or_default();
            assert!(!block.is_empty());
            assert!(
                tests.contains(&normalize(block)),
                "guide block differs from test"
            );
            blocks += 1;
        }
        assert_eq!(blocks, 1);
    }
}
