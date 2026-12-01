//! Tests of `l2_norm`, `rel_l2_error`, `rel_max_error` and `max_abs_error`: the replay of every
//! fixture row (routes O and X) and the route P properties of `spec/vector.yaml` and
//! `spec/vector_max.yaml`.

mod common;

use ricemath_verify::metric::abs_error;
use ricemath_verify::vector::{l2_norm, max_abs_error, rel_l2_error, rel_max_error};
use ricemath_verify::{Error, Float};

/// The two vectors of the argument text `<expected list>|<got list>`.
fn pair<T: Float>(s: &str) -> (Vec<T>, Vec<T>) {
    let (e, g) = s
        .split_once('|')
        .unwrap_or_else(|| panic!("bad pair {s:?}"));
    (common::floats::<T>(e), common::floats::<T>(g))
}

fn norm<T: Float>(s: &str) -> Result<T, Error> {
    l2_norm(&common::floats::<T>(s))
}

fn rel_l2<T: Float>(s: &str) -> Result<T, Error> {
    let (e, g) = pair::<T>(s);
    rel_l2_error(&e, &g)
}

fn rel_max<T: Float>(s: &str) -> Result<T, Error> {
    let (e, g) = pair::<T>(s);
    rel_max_error(&e, &g)
}

fn max_abs<T: Float>(s: &str) -> Result<String, Error> {
    let (e, g) = pair::<T>(s);
    max_abs_error(&e, &g).map(|(m, i)| format!("{}@{i}", common::hex(m)))
}

#[test]
fn l2_norm_replays_every_row() {
    let r = common::replay_values::<f64, _>("l2_norm", norm::<f64>);
    assert_eq!(r.counts(), (26, 3, 17));
    let r = common::replay_values::<f32, _>("l2_norm", norm::<f32>);
    assert_eq!(r.counts(), (26, 3, 23));
}

#[test]
fn rel_l2_error_replays_every_row() {
    let r = common::replay_values::<f64, _>("rel_l2_error", rel_l2::<f64>);
    assert_eq!(r.counts(), (47, 6, 11));
    let r = common::replay_values::<f32, _>("rel_l2_error", rel_l2::<f32>);
    assert_eq!(r.counts(), (47, 6, 41));
}

#[test]
fn rel_max_error_replays_every_row() {
    let r = common::replay_values::<f64, _>("rel_max_error", rel_max::<f64>);
    assert_eq!(r.counts(), (47, 6, 41));
    let r = common::replay_values::<f32, _>("rel_max_error", rel_max::<f32>);
    assert_eq!(r.counts(), (47, 6, 41));
}

#[test]
fn max_abs_error_replays_every_row() {
    let r = common::replay_exact("max_abs_error", common::type_name::<f64>(), max_abs::<f64>);
    assert_eq!(r.counts(), (47, 4, 0));
    let r = common::replay_exact("max_abs_error", common::type_name::<f32>(), max_abs::<f32>);
    assert_eq!(r.counts(), (47, 4, 0));
}

fn order_does_not_matter<T: Float>() {
    let values = [0.1, -7.5, 3.25, 1e-3, 42.0, -0.7, 0.0].map(T::from_f64);
    let base = l2_norm(&values).unwrap().to_f64();
    let bound = 2.0 * T::EPSILON.to_f64() * base;
    let mut v = values;
    for turn in 0..v.len() {
        v.rotate_left(1);
        v.swap(0, turn);
        let n = l2_norm(&v).unwrap().to_f64();
        assert!((n - base).abs() <= bound, "{v:?}: {n} {base}");
    }
    v.reverse();
    let n = l2_norm(&v).unwrap().to_f64();
    assert!((n - base).abs() <= bound, "{v:?}: {n} {base}");
}

#[test]
fn l2_norm_does_not_change_under_a_permutation() {
    order_does_not_matter::<f64>();
    order_does_not_matter::<f32>();
}

fn scales_exactly<T: Float>() {
    let values = [0.3, -1.7, 5.0, 0.0, 1e-2].map(T::from_f64);
    let base = l2_norm(&values).unwrap();
    for p in [-60, -7, 1, 13, 80] {
        let s = T::ONE.ldexp(p);
        let n = l2_norm(&values.map(|v| v * s)).unwrap();
        assert_eq!(n.to_bits_u64(), (base * s).to_bits_u64(), "2^{p}");
    }
}

#[test]
fn l2_norm_scales_exactly_with_a_power_of_two() {
    scales_exactly::<f64>();
    scales_exactly::<f32>();
}

#[test]
fn relative_errors_of_equal_vectors_are_zero() {
    for x in [[1.0_f64, -2.5, 0.0], [1e300, 1e300, -1e300], [5e-324; 3]] {
        assert_eq!(rel_l2_error(&x, &x), Ok(0.0), "{x:?}");
        assert_eq!(rel_max_error(&x, &x), Ok(0.0), "{x:?}");
    }
    let x = [0.1_f32, -3.0e30, 7.0e-40];
    assert_eq!(rel_l2_error(&x, &x), Ok(0.0));
    assert_eq!(rel_max_error(&x, &x), Ok(0.0));
}

#[test]
fn rel_max_error_is_at_most_rel_l2_error_times_sqrt_n() {
    let e = [1.0_f64, -2.0, 3.0, 0.5];
    let g = [1.1_f64, -2.0, 2.7, 0.5];
    let max = rel_max_error(&e, &g).unwrap();
    let l2 = rel_l2_error(&e, &g).unwrap();
    assert!(max <= l2 * 2.0 * (1.0 + 4.0 * f64::EPSILON), "{max} {l2}");
}

#[test]
fn max_abs_error_gives_the_first_index_of_a_tie() {
    let e = [1.0_f64, 2.0, 3.0, 4.0];
    let g = [1.5_f64, 4.0, 1.0, 4.5];
    assert_eq!(max_abs_error(&e, &g), Ok((2.0, 1)));
    assert_eq!(max_abs_error(&e, &e), Ok((0.0, 0)));
    let (m, i) = max_abs_error(&[0.0_f32, 0.0], &[-0.0, -0.0]).unwrap();
    assert_eq!((m.to_bits(), i), (0, 0));
}

#[test]
fn max_abs_error_is_the_largest_abs_error() {
    let e = [0.1_f32, -5.0, 2.0e20, 0.0, 7.0];
    let g = [0.3_f32, -4.0, 2.1e20, -1.0, 7.0];
    let mut best = (0.0_f32, 0);
    for (i, (&a, &b)) in e.iter().zip(&g).enumerate() {
        let d = abs_error(a, b).unwrap();
        if d > best.0 {
            best = (d, i);
        }
    }
    assert_eq!(max_abs_error(&e, &g), Ok(best));
}

fn name_of<R: core::fmt::Debug>(r: Result<R, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("not an input error: {other:?}"),
    }
}

#[test]
fn input_rules_are_checked_in_order() {
    let none: [f64; 0] = [];
    assert_eq!(name_of(l2_norm(&none)), "x");
    assert_eq!(name_of(l2_norm(&[1.0, f64::NAN])), "x");
    assert_eq!(name_of(max_abs_error(&none, &none)), "expected");
    assert_eq!(name_of(rel_l2_error(&[f64::NAN], &none)), "expected");
    assert_eq!(name_of(rel_max_error(&[0.0], &[1.0, 2.0])), "got");
    assert_eq!(name_of(max_abs_error(&[1.0], &[f64::INFINITY])), "got");
    assert_eq!(name_of(rel_l2_error(&[0.0, -0.0], &[1.0, 2.0])), "expected");
    assert_eq!(name_of(rel_max_error(&[0.0], &[0.0])), "expected");
}
