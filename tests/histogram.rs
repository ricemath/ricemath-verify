//! Tests of `x_bin`, `error_bin` and `Histogram`: the replay of every fixture row (routes O
//! and X) and the route P properties of `spec/histogram.yaml`.

mod common;

use ricemath_verify::Error;
use ricemath_verify::histogram::{Axis, Histogram, XBin, error_bin, x_bin};

fn number(text: &str) -> usize {
    text.parse().unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn x_bin_text(args: &str) -> Result<String, Error> {
    let p: Vec<&str> = args.split(',').collect();
    assert_eq!(p.len(), 5, "bad args {args:?}");
    let (log, lo, hi) = common::axis(&p[..3].join(","));
    let axis = if log {
        Axis::Log10 { lo, hi }
    } else {
        Axis::Linear { lo, hi }
    };
    let bin = x_bin(&axis, number(p[3]), common::float::<f64>(p[4]))?;
    Ok(match bin {
        XBin::Bin(i) => format!("bin:{i}"),
        XBin::Under => "under".to_string(),
        XBin::Over => "over".to_string(),
        XBin::Nan => "nan".to_string(),
    })
}

fn error_bin_text(args: &str) -> Result<String, Error> {
    let (bins, d) = args
        .split_once(',')
        .unwrap_or_else(|| panic!("bad args {args:?}"));
    let d = (d != "none").then(|| d.parse::<u64>().unwrap_or_else(|e| panic!("{d}: {e}")));
    error_bin(number(bins), d).map(|j| j.to_string())
}

#[test]
fn x_bin_replays_every_row() {
    let r = common::replay_exact("x_bin", "-", x_bin_text);
    assert_eq!(r.counts(), (848, 9, 424));
}

#[test]
fn error_bin_replays_every_row() {
    let r = common::replay_exact("error_bin", "-", error_bin_text);
    assert_eq!(r.counts(), (98, 28, 55));
}

/// Test axes as `(axis, lo, hi)`, both kinds, with narrow and wide ranges.
fn axes() -> Vec<(Axis, f64, f64)> {
    let linear = [
        (0.0, 1.0),
        (-3.5, 7.25),
        (-1e300, 1e300),
        (1.0, 1.0 + f64::EPSILON),
    ];
    let log = [
        (1e-3, 1e3),
        (5e-324, 1e308),
        (2.0, 3.0),
        // The two logarithms of these ends are the same number.
        (1e300, f64::from_bits(1e300_f64.to_bits() + 1)),
    ];
    linear
        .into_iter()
        .map(|(lo, hi)| (Axis::Linear { lo, hi }, lo, hi))
        .chain(
            log.into_iter()
                .map(|(lo, hi)| (Axis::Log10 { lo, hi }, lo, hi)),
        )
        .collect()
}

#[test]
fn linear_bin_never_goes_down_when_x_grows() {
    for (axis, lo, hi) in axes() {
        if !matches!(axis, Axis::Linear { .. }) {
            continue;
        }
        // Rounding can put the points of the walk out of order, so sort them.
        let mut walk: Vec<f64> = (0..=1000_u32)
            .map(|k| f64::from(k) / 1000.0)
            .map(|s| (lo * (1.0 - s) + hi * s).clamp(lo, hi))
            .collect();
        walk.sort_by(f64::total_cmp);
        let mut last = 0;
        for x in walk {
            let Ok(XBin::Bin(i)) = x_bin(&axis, 10, x) else {
                panic!("no bin: {axis:?} {x:e}");
            };
            assert!(i >= last && i < 10, "{axis:?} {x:e}: {i} after {last}");
            last = i;
        }
        assert_eq!(last, 9, "{axis:?}");
    }
}

#[test]
fn ends_of_the_axis_give_the_first_and_last_bin() {
    for (axis, lo, hi) in axes() {
        for bins in [1, 4, 10, 65536] {
            assert_eq!(x_bin(&axis, bins, lo), Ok(XBin::Bin(0)), "{axis:?}");
            assert_eq!(x_bin(&axis, bins, hi), Ok(XBin::Bin(bins - 1)), "{axis:?}");
        }
    }
}

#[test]
fn every_distance_has_one_error_bin_that_never_goes_down() {
    for bins in [3, 8, 66] {
        let mut last = 0;
        let edges = (0..64).flat_map(|e| {
            let p = 1_u64 << e;
            [p - 1, p, p + 1]
        });
        let mut distances: Vec<u64> = edges.chain([u64::MAX]).collect();
        distances.sort_unstable();
        for d in distances {
            let j = error_bin(bins, Some(d)).unwrap();
            assert!(j >= last && j <= bins - 2, "{bins} {d}: {j} after {last}");
            last = j;
        }
        assert_eq!(error_bin(bins, None), Ok(bins - 1));
    }
}

#[test]
fn histogram_counts_sum_to_the_number_of_adds() {
    let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 1.0 }).unwrap();
    assert_eq!(h.axis(), Axis::Linear { lo: 0.0, hi: 1.0 });
    let inputs = [0.0, 0.3, 0.6, 1.0, -1.0, 2.0, f64::NAN, f64::INFINITY];
    let distances = [Some(0), Some(1), Some(5), Some(u64::MAX), None];
    let mut n = 0;
    for x in inputs {
        for d in distances {
            h.add(x, d);
            n += 1;
        }
    }
    let cells: u64 = (0..4)
        .flat_map(|i| (0..8).map(move |j| (i, j)))
        .map(|(i, j)| h.cell(i, j))
        .sum();
    assert_eq!(cells + h.under() + h.over() + h.nan(), n);
    assert_eq!((h.under(), h.over(), h.nan()), (5, 10, 5));
    assert_eq!((h.cell(0, 0), h.cell(3, 6), h.cell(3, 7)), (1, 1, 1));
    assert_eq!(
        (h.cell(4, 0), h.cell(0, 8), h.cell(usize::MAX, 0)),
        (0, 0, 0)
    );
}

/// The argument name of an invalid input.
fn invalid_name<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("not an invalid input: {other:?}"),
    }
}

#[test]
fn new_checks_the_axis_then_the_sizes() {
    let good = Axis::Linear { lo: 0.0, hi: 1.0 };
    let bad = Axis::Log10 { lo: 0.0, hi: 1.0 };
    assert_eq!(invalid_name(Histogram::<0, 2>::new(bad)), "lo");
    assert_eq!(invalid_name(Histogram::<0, 8>::new(good)), "bins");
    assert_eq!(invalid_name(Histogram::<1, 2>::new(good)), "bins");
    assert_eq!(invalid_name(Histogram::<1, 67>::new(good)), "bins");
    assert!(Histogram::<1, 3>::new(good).is_ok());
    assert!(Histogram::<1, 66>::new(good).is_ok());
}
