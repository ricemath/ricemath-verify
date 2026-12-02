//! Error-growth fits: independent reference rows and algebraic properties.

mod common;

use ricemath_verify::score::growth_fit;
use ricemath_verify::{Error, Float};

fn replay<T: Float>() -> (usize, usize, usize) {
    // Retain the shared decoders' replay/probe reachability for this separate table.
    core::hint::black_box(common::replay_values::<T, fn(&str) -> Result<T, Error>>);
    let mut lines = include_str!("data/growth.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\ttype\targs\terror\to\tk\tx\ti")
    );
    let (mut rows, mut errors, mut cross) = (0, 0, 0);
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 8);
        assert_eq!(fields[0], "growth_fit");
        if fields[1] != common::type_name::<T>() {
            continue;
        }
        rows += 1;
        let (ns, es) = fields[2].split_once('|').unwrap();
        let got = growth_fit(&common::floats::<T>(ns), &common::floats::<T>(es));
        if fields[3] != "-" {
            assert_eq!(common::token(&got.unwrap_err()), fields[3], "{line}");
            errors += 1;
            continue;
        }
        let (p, c) = got.unwrap();
        let y = match fields[7] {
            "0" => p,
            "1" => c,
            _ => panic!("bad coefficient"),
        }
        .to_f64();
        let o: f64 = fields[4].parse().unwrap();
        let k: f64 = fields[5].parse().unwrap();
        let x: f64 = fields[6].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * (o.abs() + 1.0);
        assert!(y.is_finite() && (y - o).abs() <= bound, "O: {line}: {y}");
        let xb = 64.0 * f64::EPSILON * (o.abs() + 1.0);
        assert!((x - o).abs() <= xb, "X oracle: {line}");
        assert!((y - x).abs() <= bound + xb, "X: {line}: {y}");
        cross += 1;
    }
    (rows, errors, cross)
}

#[test]
fn generated_rows_o_x_and_error_names() {
    assert_eq!(replay::<f64>(), (58, 18, 40));
    assert_eq!(replay::<f32>(), (57, 17, 40));
}

fn properties<T: Float>() {
    let sizes = [1.0, 4.0, 16.0, 64.0, 256.0].map(T::from_f64);
    for p in [0.0, 0.5, 1.0, 1.5] {
        for c in [-3.0, 0.0, 2.0] {
            let errors = sizes.map(|n| T::from_f64(2.0_f64.powf(c) * n.to_f64().powf(p)));
            let (a, b) = growth_fit(&sizes, &errors).unwrap();
            let bound = 16.0 * T::EPSILON.to_f64() * (1.0 + p.abs() + c.abs());
            assert!((a.to_f64() - p).abs() <= bound);
            assert!((b.to_f64() - c).abs() <= bound);
            let doubled = errors.map(|e| e * T::TWO);
            let (d, e) = growth_fit(&sizes, &doubled).unwrap();
            assert!((d.to_f64() - a.to_f64()).abs() <= bound);
            assert!((e.to_f64() - b.to_f64() - 1.0).abs() <= bound);
            let mut ns = sizes;
            let mut es = errors;
            for turn in 0..ns.len() {
                ns.rotate_left(1);
                es.rotate_left(1);
                ns.swap(0, turn);
                es.swap(0, turn);
                let (d, e) = growth_fit(&ns, &es).unwrap();
                assert!((d.to_f64() - a.to_f64()).abs() <= bound);
                assert!((e.to_f64() - b.to_f64()).abs() <= bound);
            }
        }
    }
}

#[test]
fn powers_doubling_and_permutations() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn validation_order_and_logarithms_that_round_equal() {
    for (sizes, errors, expected) in [
        (vec![], vec![], "sizes"),
        (vec![1.0], vec![f64::NAN], "sizes"),
        (vec![0.0, 1.0], vec![], "sizes"),
        (vec![1.0, 1.0], vec![f64::NAN, 1.0], "errors"),
        (vec![1.0, 1.0], vec![1.0, 2.0], "sizes"),
    ] {
        assert!(matches!(growth_fit(&sizes, &errors),
            Err(Error::InvalidInput { name, .. }) if name == expected));
    }
    let n = f64::MAX;
    assert!(matches!(
        growth_fit(&[n, f64::from_bits(n.to_bits() - 1)], &[1.0, 2.0]),
        Err(Error::NoValue { .. })
    ));
}
