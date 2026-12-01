//! Score fixture replays (route O) and route P properties.
mod common;

use ricemath_verify::Float;
use ricemath_verify::histogram::{Axis, Histogram};
use ricemath_verify::score::{Score, write_summary};
use ricemath_verify::tolerance::{Tolerance, first_passing};
use ricemath_verify::ulp::ulp_distance;

type Fixed<T> = Score<T, 3, 4, 8>;

/// The empty score and the cases of one argument text.
fn decode<T: Float>(text: &str) -> (Fixed<T>, Vec<common::Case<T>>) {
    let mut parts = text.split('|');
    let tiers: Vec<Tolerance<T>> = common::tiers::<T>(parts.next().unwrap())
        .into_iter()
        .map(|tier| match tier {
            common::Tier::AbsRel(a, r) => Tolerance::abs_rel(a, r).unwrap(),
            common::Tier::Ulps(n) => Tolerance::ulps(n),
        })
        .collect();
    let (log, lo, hi) = common::axis(parts.next().unwrap());
    let axis = if log {
        Axis::Log10 { lo, hi }
    } else {
        Axis::Linear { lo, hi }
    };
    let cases = common::cases::<T>(parts.next().unwrap());
    let tiers = <[Tolerance<T>; 3]>::try_from(tiers).unwrap();
    let score = Score::new(tiers, Histogram::new(axis).unwrap()).unwrap();
    (score, cases)
}

fn filled<T: Float>(text: &str) -> (Fixed<T>, Vec<common::Case<T>>) {
    let (mut score, cases) = decode::<T>(text);
    for c in &cases {
        score.add(c.index, c.input, c.expected, c.got);
    }
    (score, cases)
}

fn summary<T: Float>(score: &Fixed<T>) -> String {
    let mut line = String::new();
    write_summary(&mut line, score).unwrap();
    line
}

fn replay<T: Float>() {
    let r = common::replay_exact("write_summary", common::type_name::<T>(), |text| {
        Ok(summary(&filled::<T>(text).0))
    });
    assert_eq!(r.counts(), (8, 0, 0));
}

#[test]
fn replays_every_row() {
    replay::<f64>();
    replay::<f32>();
}

fn histogram_total<T: Float>(score: &Fixed<T>) -> u64 {
    let h = score.histogram();
    let cells: u64 = (0..4).flat_map(|i| (0..8).map(move |j| h.cell(i, j))).sum();
    cells + h.under() + h.over() + h.nan()
}

fn counts<T: Float>(score: &Fixed<T>) -> [u64; 7] {
    [
        score.cases(),
        score.passed(0),
        score.passed(1),
        score.passed(2),
        score.failed(),
        score.class_mismatches(),
        score.unscored(),
    ]
}

fn properties<T: Float>() {
    let ty = common::type_name::<T>();
    let mut seen = 0;
    for row in common::exact_rows() {
        if row.function != "write_summary" || row.ty != ty {
            continue;
        }
        seen += 1;
        let (score, cases) = filled::<T>(&row.args);
        assert_eq!(score.cases(), u64::try_from(cases.len()).unwrap());
        let passed: u64 = (0..3).map(|t| score.passed(t)).sum();
        assert_eq!(passed + score.failed() + score.unscored(), score.cases());
        assert_eq!(score.passed(3), 0);
        let mut expected = [0_u64; 3];
        let (mut failed, mut unscored, mut mismatches) = (0, 0, 0);
        let mut largest: Option<(u64, usize)> = None;
        for c in &cases {
            match first_passing(score.tiers(), c.expected, c.got) {
                Ok(Some(t)) => expected[t] += 1,
                Ok(None) => failed += 1,
                Err(_) => unscored += 1,
            }
            mismatches += u64::from(!ricemath_verify::class_match(c.expected, c.got));
            let d = ulp_distance(c.expected, c.got);
            if let Some(d) = d.filter(|&d| largest.is_none_or(|(m, _)| d > m)) {
                largest = Some((d, c.index));
            }
        }
        assert_eq!([0, 1, 2].map(|t| score.passed(t)), expected);
        assert_eq!(
            (score.failed(), score.unscored(), score.class_mismatches()),
            (failed, unscored, mismatches)
        );
        assert_eq!(score.max_ulps(), largest);
        assert_eq!(histogram_total(&score), score.cases());

        let (mut reversed, _) = decode::<T>(&row.args);
        for c in cases.iter().rev() {
            reversed.add(c.index, c.input, c.expected, c.got);
        }
        assert_eq!(counts(&reversed), counts(&score));
        assert_eq!(reversed.histogram(), score.histogram());
    }
    assert_eq!(seen, 8);
}

#[test]
fn counts_are_consistent_and_order_free() {
    properties::<f64>();
    properties::<f32>();
}

fn empty<T: Float>(tiers: [Tolerance<T>; 3]) -> Fixed<T> {
    let axis = Axis::Linear { lo: 0.0, hi: 1.0 };
    Score::new(tiers, Histogram::new(axis).unwrap()).unwrap()
}

#[test]
fn ties_keep_the_first_index() {
    let mut score = empty([Tolerance::<f64>::ulps(0); 3]);
    let next = |x: f64| f64::from_bits(x.to_bits() + 1);
    score.add(7, 0.5, 1.0, next(1.0));
    score.add(3, 0.5, 1.0, next(1.0));
    assert_eq!(score.max_ulps(), Some((1, 7)));
    assert_eq!(score.max_abs(), Some((f64::EPSILON, 7)));
    score.add(9, 0.5, 1.0, next(next(1.0)));
    assert_eq!(score.max_ulps(), Some((2, 9)));
    assert_eq!(score.max_abs(), Some((2.0 * f64::EPSILON, 9)));
}

#[test]
fn empty_score_writes_dashes() {
    let score = empty([Tolerance::<f32>::ulps(0); 3]);
    assert_eq!((score.max_ulps(), score.max_abs()), (None, None));
    assert_eq!(
        summary(&score),
        "cases=0;passed=0,0,0;failed=0;class=0;unscored=0;max_ulps=-;max_abs=-;cells=-;\
         under=0;over=0;nan=0"
    );
}

#[test]
fn new_rejects_empty_and_invalid_tiers() {
    let axis = Axis::Linear { lo: 0.0, hi: 1.0 };
    let histogram = Histogram::<4, 8>::new(axis).unwrap();
    let invalid = |r| {
        matches!(
            r,
            Err(ricemath_verify::Error::InvalidInput { name: "tiers", .. })
        )
    };
    assert!(invalid(
        Score::<f64, 0, 4, 8>::new([], histogram.clone()).map(drop)
    ));
    for (abs, rel) in [(-1.0, 0.0), (0.0, f64::NAN), (f64::INFINITY, 0.0)] {
        let tiers = [Tolerance::ulps(0), Tolerance::AbsRel { abs, rel }];
        assert!(invalid(Score::new(tiers, histogram.clone()).map(drop)));
    }
}
