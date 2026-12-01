//! Tests of `class`, `class_match`, `abs_error` and `rel_error`: the replay of every fixture
//! row (routes O and X) and the route P properties of `spec/metric.yaml`.

mod common;

use ricemath_verify::metric::{abs_error, class, class_match, rel_error};
use ricemath_verify::{Error, Float};

fn class_text<T: Float>(s: &str) -> String {
    class(common::float::<T>(s)).name().to_string()
}

fn match_text<T: Float>(s: &str) -> String {
    let a = common::floats::<T>(s);
    class_match(a[0], a[1]).to_string()
}

fn abs_text<T: Float>(s: &str) -> Result<String, Error> {
    let a = common::floats::<T>(s);
    abs_error(a[0], a[1]).map(common::hex)
}

fn rel<T: Float>(s: &str) -> Result<T, Error> {
    let a = common::floats::<T>(s);
    rel_error(a[0], a[1])
}

#[test]
fn class_replays_every_row() {
    let r = common::replay_exact("class", "f64", |s| Ok(class_text::<f64>(s)));
    assert_eq!(r.counts(), (68, 0, 68));
    let r = common::replay_exact("class", "f32", |s| Ok(class_text::<f32>(s)));
    assert_eq!(r.counts(), (68, 0, 68));
}

#[test]
fn class_match_replays_every_row() {
    let r = common::replay_exact("class_match", "f64", |s| Ok(match_text::<f64>(s)));
    assert_eq!(r.counts(), (794, 0, 794));
    let r = common::replay_exact("class_match", "f32", |s| Ok(match_text::<f32>(s)));
    assert_eq!(r.counts(), (794, 0, 794));
}

#[test]
fn abs_error_replays_every_row() {
    let r = common::replay_exact("abs_error", "f64", abs_text::<f64>);
    assert_eq!(r.counts(), (173, 71, 102));
    let r = common::replay_exact("abs_error", "f32", abs_text::<f32>);
    assert_eq!(r.counts(), (173, 71, 102));
}

#[test]
fn rel_error_replays_every_row() {
    let r = common::replay_values::<f64, _>("rel_error", rel::<f64>);
    assert_eq!(r.counts(), (133, 45, 86));
    assert!(r.worst <= 2.0, "worst {}", r.worst);
    let r = common::replay_values::<f32, _>("rel_error", rel::<f32>);
    assert_eq!(r.counts(), (133, 45, 88));
    assert!(r.worst <= 2.0, "worst {}", r.worst);
}

#[test]
fn abs_error_is_symmetric_and_zero_for_equal_values() {
    for (e, g) in [
        (1.0_f64, 3.5),
        (-1e300, 1e300),
        (5e-324, -5e-324),
        (0.1, 0.1),
    ] {
        assert_eq!(abs_error(e, g), abs_error(g, e));
    }
    assert_eq!(abs_error(0.1_f32, 0.1), Ok(0.0));
    assert_eq!(abs_error(0.0_f64, -0.0).map(f64::to_bits), Ok(0));
}

#[test]
fn rel_error_does_not_change_under_a_power_of_two_scale() {
    for (e, g) in [(3.0_f64, 3.3), (-7.25, 1.0), (1e-3, 1.1e-3)] {
        let base = rel_error(e, g);
        for p in [-40, -3, 5, 60] {
            let s = Float::ldexp(1.0_f64, p);
            assert_eq!(rel_error(e * s, g * s), base, "{e} {g} {p}");
        }
    }
}

#[test]
fn class_match_rules() {
    let values = [
        0.0_f64,
        -0.0,
        5e-324,
        1.0,
        -2.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for &e in &values {
        // Every value matches itself, also a NaN (the payload is not compared).
        assert!(class_match(e, e), "{e:?}");
        for &g in &values {
            let special = e.is_nan() || e.is_infinite() || e.abs().to_bits() == 0;
            if !special && g.is_finite() {
                assert!(class_match(e, g), "{e:?} {g:?}");
            }
        }
    }
    assert_eq!(class(f32::from_bits(0xFFC0_0001)).name(), "nan");
}
