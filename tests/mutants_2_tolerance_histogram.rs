//! Tests for mutants that the other test files did not catch: boundaries of `error_bin`,
//! `ulp_distance` with one non-finite input, and the reasons of `read_file`.

#[cfg(feature = "std")]
use ricemath_verify::table::read_file;
use ricemath_verify::{Error, error_bin, ulp_distance};

#[test]
fn error_bin_uses_the_bit_length_of_the_distance() {
    assert_eq!(error_bin(10, Some(0)), Ok(0));
    assert_eq!(error_bin(10, Some(1)), Ok(1));
    assert_eq!(error_bin(10, Some(2)), Ok(2));
    assert_eq!(error_bin(10, Some(3)), Ok(2));
    assert_eq!(error_bin(10, Some(5)), Ok(3));
    assert_eq!(error_bin(10, Some(255)), Ok(8));
    // The bit length 9 is clamped to the last distance bin.
    assert_eq!(error_bin(10, Some(256)), Ok(8));
    assert_eq!(error_bin(10, Some(u64::MAX)), Ok(8));
    assert_eq!(error_bin(10, None), Ok(9));
    assert_eq!(error_bin(66, Some(u64::MAX)), Ok(64));
}

#[test]
fn ulp_distance_of_one_non_finite_input_is_none() {
    assert_eq!(ulp_distance(1.0_f64, f64::INFINITY), None);
    assert_eq!(ulp_distance(f64::INFINITY, 1.0_f64), None);
    assert_eq!(ulp_distance(f64::NEG_INFINITY, f64::MAX), None);
    assert_eq!(ulp_distance(f64::MAX, f64::NEG_INFINITY), None);
    assert_eq!(ulp_distance(f64::INFINITY, f64::INFINITY), Some(0));
    assert_eq!(ulp_distance(f64::INFINITY, f64::NEG_INFINITY), None);
    assert_eq!(ulp_distance(1.0_f32, f32::INFINITY), None);
}

#[test]
fn ulp_distance_with_one_nan_is_none() {
    assert_eq!(ulp_distance(f64::NAN, 1.0_f64), None);
    assert_eq!(ulp_distance(1.0_f64, f64::NAN), None);
    assert_eq!(ulp_distance(f64::NAN, f64::NAN), None);
    assert_eq!(ulp_distance(f64::NAN, f64::INFINITY), None);
    assert_eq!(ulp_distance(f32::NAN, 0.0_f32), None);
}

#[test]
#[cfg(feature = "std")]
fn read_file_names_the_reason_of_the_failure() {
    let dir = std::env::temp_dir().join("ricemath_mutants_2_read_file");
    std::fs::create_dir_all(&dir).expect("temp folder");
    let bad = dir.join("not_utf8.tsv");
    std::fs::write(&bad, [0xff_u8, 0xfe, 0x00]).expect("write bytes");
    assert_eq!(
        read_file(&bad),
        Err(Error::Io {
            reason: "the file is not UTF-8"
        })
    );
    let good = dir.join("utf8.tsv");
    std::fs::write(&good, "a\tb\n").expect("write text");
    assert_eq!(read_file(&good).as_deref(), Ok("a\tb\n"));
    assert_eq!(
        read_file(&dir.join("missing.tsv")),
        Err(Error::Io {
            reason: "the file could not be read"
        })
    );
}
