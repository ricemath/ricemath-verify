//! Tests of `ulp_distance` and `ulp_size`: the replay of every fixture row (routes O and X)
//! and the route P properties of `spec/ulp.yaml`.

mod common;

use ricemath_verify::Float;
use ricemath_verify::ulp::{ulp_distance, ulp_size};

fn distance_text<T: Float>(s: &str) -> String {
    let a = common::floats::<T>(s);
    ulp_distance(a[0], a[1]).map_or_else(|| "none".to_string(), |d| d.to_string())
}

fn size_text<T: Float>(s: &str) -> Result<String, ricemath_verify::Error> {
    ulp_size(common::float::<T>(s)).map(common::hex)
}

#[test]
fn ulp_distance_replays_every_row() {
    let r = common::replay_exact("ulp_distance", "f64", |s| Ok(distance_text::<f64>(s)));
    assert_eq!(r.counts(), (864, 0, 108));
    let r = common::replay_exact("ulp_distance", "f32", |s| Ok(distance_text::<f32>(s)));
    assert_eq!(r.counts(), (864, 0, 121));
}

#[test]
fn ulp_size_replays_every_row() {
    let r = common::replay_exact("ulp_size", "f64", size_text::<f64>);
    assert_eq!(r.counts(), (68, 8, 60));
    let r = common::replay_exact("ulp_size", "f32", size_text::<f32>);
    assert_eq!(r.counts(), (68, 8, 58));
}

/// The next value up on the ordered line, from the bit pattern (-0 goes to the smallest
/// positive subnormal value, as +0 does).
fn next_up<T: Float>(x: T) -> T {
    let bits = x.to_bits_u64();
    let sign = 1_u64 << (T::BITS - 1);
    if bits == sign || bits == 0 {
        T::from_bits_u64(1)
    } else if bits & sign != 0 {
        T::from_bits_u64(bits - 1)
    } else {
        T::from_bits_u64(bits + 1)
    }
}

fn walk<T: Float>(start: T, steps: u64) {
    let mut x = start;
    for k in 1..=steps {
        x = next_up(x);
        assert_eq!(ulp_distance(start, x), Some(k), "{start:?} -> {x:?}");
        assert_eq!(ulp_distance(x, start), Some(k));
    }
}

#[test]
fn distance_grows_by_one_along_next_up() {
    // Across the zeros, the subnormal-normal edge, a binade edge and the top of the range.
    walk(-<f64 as Float>::from_bits_u64(3), 6);
    walk(<f32 as Float>::from_bits_u64(0x007F_FFFE), 4);
    walk(1.0_f64 - 2.0 * f64::EPSILON, 4);
    walk(<f32 as Float>::from_bits_u64(0x7F7F_FFFD), 2);
    walk(-f64::MAX, 3);
}

#[test]
fn distance_is_symmetric_and_zero_only_for_one_point() {
    for row in common::exact_rows()
        .iter()
        .filter(|r| r.function == "ulp_distance" && r.ty == "f64")
    {
        let a = common::floats::<f64>(&row.args);
        let d = ulp_distance(a[0], a[1]);
        assert_eq!(d, ulp_distance(a[1], a[0]), "{}", row.args);
        if d == Some(0) {
            let same = a[0].to_bits() == a[1].to_bits();
            let zeros = a[0].abs().to_bits() == 0 && a[1].abs().to_bits() == 0;
            assert!(same || zeros, "{}", row.args);
        }
    }
    assert_eq!(ulp_distance(0.0_f64, -0.0), Some(0));
    assert_eq!(ulp_distance(f32::NAN, f32::NAN), None);
}

#[test]
fn size_is_the_step_to_the_next_value() {
    for x in [1.0_f64, 3.0, 1e-310, f64::MIN_POSITIVE, 1e300, -7.5] {
        let up = next_up(x.abs());
        assert_eq!(ulp_size(x), Ok(up - x.abs()), "{x:e}");
    }
    assert_eq!(ulp_size(-0.0_f32), Ok(f32::from_bits(1)));
}
