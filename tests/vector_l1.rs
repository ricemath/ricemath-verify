//! Vector L1 and ULP scores: generated routes O/X and algebraic route P.
mod common;
use ricemath_verify::Float;
use ricemath_verify::vector::{
    l1_norm as norm, l2_norm, max_ulp_distance as max, rel_l1_error as rel,
};

fn replay<T: Float>() {
    let mut counts = [(0, 0, 0); 3];
    let mut lines = include_str!("data/vector_l1.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'));
    assert_eq!(lines.next(), Some("function\ttype\targs\terror\to\tk\tx"));
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        if f[1] != common::type_name::<T>() {
            continue;
        }
        let n = match f[0] {
            "l1_norm" => 0,
            "rel_l1_error" => 1,
            "max_ulp_distance" => 2,
            other => panic!("unknown function {other}"),
        };
        counts[n].0 += 1;
        let (a, b) = f[2].split_once('|').unwrap_or((f[2], "-"));
        let (e, g) = (common::floats::<T>(a), common::floats::<T>(b));
        let result = match n {
            0 => norm(&e).map(|v| v.to_f64().to_string()),
            1 => rel(&e, &g).map(|v| v.to_f64().to_string()),
            _ => max(&e, &g).map(|(d, i)| format!("{d}@{i}")),
        };
        if f[3] != "-" {
            assert_eq!(common::token(&result.unwrap_err()), f[3], "{line}");
            counts[n].1 += 1;
            continue;
        }
        let y = result.unwrap();
        if n == 2 {
            assert_eq!(y, f[4], "{line}");
            assert_eq!(f[5], "0");
            assert_eq!(y, f[6], "route X: {line}");
        } else {
            let y: f64 = y.parse().unwrap();
            let o: f64 = f[4].parse().unwrap();
            let k: f64 = f[5].parse().unwrap();
            let bound = k * (T::EPSILON.to_f64() * o.abs() + T::MIN_POSITIVE.to_f64());
            assert!((y - o).abs() <= bound, "route O: {line}, got {y}");
            if f[6] != "-" {
                let x: f64 = f[6].parse().unwrap();
                assert!((y - x).abs() <= bound + (x - o).abs(), "route X: {line}");
            }
        }
        counts[n].2 += usize::from(f[6] != "-");
    }
    assert_eq!(counts, [(15, 5, 10), (15, 10, 5), (15, 4, 11)]);
}

#[test]
fn generated_rows_routes_o_and_x() {
    replay::<f64>();
    replay::<f32>();
}

fn properties<T: Float>() {
    // Exercise the shared replay/decoder checks as well as the L2 comparator.
    assert_eq!(
        common::replay_values::<T, _>("l2_norm", |s| l2_norm(&common::floats::<T>(s))).rows,
        26
    );
    for n in [1, 2, 3, 7, 64] {
        let mut x: Vec<_> = (0..n)
            .map(|i| T::from_f64(f64::from(i % 7) - 2.5))
            .collect();
        let norm = norm(&x).unwrap();
        assert!(
            l2_norm(&x).unwrap().to_f64()
                <= norm.to_f64() * (1.0 + 4.0 * f64::from(n) * T::EPSILON.to_f64())
        );
        let mut y: Vec<_> = x.iter().map(|&v| v * T::TWO).collect();
        assert_eq!(
            norm(&y).unwrap().to_bits_u64(),
            (T::TWO * norm).to_bits_u64()
        );
        assert_eq!(max(&x, &x), Ok((0, 0)));
        let best = max(&x, &y).unwrap().0;
        x.reverse();
        y.reverse();
        assert_eq!(max(&x, &y).unwrap().0, best);
    }
    assert_eq!(rel(&[T::TWO], &[T::ONE]), Ok(T::ONE / T::TWO));
    let e = [T::ONE; 3];
    assert_eq!(
        max(&e, &[T::ONE, T::TWO, T::TWO]),
        Ok((1 << (T::MANTISSA_DIGITS - 1), 1))
    );
    assert_eq!(
        norm(&[T::ONE, T::EPSILON / T::TWO, T::EPSILON / T::TWO]),
        Ok(T::ONE)
    );
}

#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}
