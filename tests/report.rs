//! Markdown fixture replays (route O) and report properties (route P).
mod common;

use ricemath_verify::Float;
use ricemath_verify::field::parse_f64;
use ricemath_verify::histogram::{Axis, Histogram};
use ricemath_verify::report::write_markdown;
use ricemath_verify::score::Score;
use ricemath_verify::tolerance::Tolerance;

type Fixed<T> = Score<T, 3, 4, 8>;

fn decode<T: Float>(text: &str) -> (String, Fixed<T>) {
    let text = common::unescape(text);
    let mut parts = text.split('|');
    let title = parts.next().unwrap().to_string();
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
    let mut score = Score::new(
        <[Tolerance<T>; 3]>::try_from(tiers).unwrap(),
        Histogram::new(axis).unwrap(),
    )
    .unwrap();
    for c in common::cases::<T>(parts.next().unwrap()) {
        score.add(c.index, c.input, c.expected, c.got);
    }
    (title, score)
}

fn markdown<T: Float, const N: usize, const X: usize, const Y: usize>(
    title: &str,
    score: &Score<T, N, X, Y>,
) -> String {
    let mut text = String::new();
    write_markdown(&mut text, title, score).unwrap();
    text
}

fn replay<T: Float>() {
    let r = common::replay_exact("write_markdown", common::type_name::<T>(), |text| {
        let (title, score) = decode::<T>(text);
        Ok(markdown(&title, &score))
    });
    assert_eq!(r.counts(), (8, 0, 0));
}

#[test]
fn replays_every_row() {
    replay::<f64>();
    replay::<f32>();
}

fn check_heatmap<T: Float>(lines: &[&str], score: &Fixed<T>) {
    let heat = lines
        .iter()
        .position(|l| l.starts_with("| input bin |"))
        .unwrap();
    assert_eq!(lines[heat].split('|').count(), 11);
    assert_eq!(lines[heat + 1].matches("---").count(), 9);
    for i in 0..4 {
        let cells: Vec<_> = lines[heat + 2 + i].split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 11);
        assert_eq!(cells[1], i.to_string());
        for j in 0..8 {
            assert_eq!(
                cells[j + 2].parse::<u64>().unwrap(),
                score.histogram().cell(i, j)
            );
        }
    }
}

fn properties<T: Float>() {
    for row in common::exact_rows()
        .into_iter()
        .filter(|r| r.function == "write_markdown" && r.ty == common::type_name::<T>())
    {
        let (title, score) = decode::<T>(&row.args);
        let text = markdown(&title, &score);
        assert_eq!(text, markdown(&title, &score));
        assert!(text.ends_with('\n'));
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 15 + 3 + 4);
        assert_eq!(lines[0], format!("## {title}"));
        for line in lines.iter().filter(|line| line.starts_with('|')) {
            assert!(line.ends_with('|'));
        }
        for tier in 0..3 {
            let line = lines[5 + tier];
            assert!(line.starts_with(&format!("| tier {}: ", tier + 1)));
            assert!(line.ends_with(&format!("| {} |", score.passed(tier))));
        }
        check_heatmap(&lines, &score);
        if let Some((value, index)) = score.max_abs() {
            let line = lines
                .iter()
                .find(|l| l.starts_with("| largest absolute error |"))
                .unwrap();
            let value_text = line.strip_prefix("| largest absolute error | ").unwrap();
            let (number, suffix) = value_text.split_once(" (case ").unwrap();
            assert_eq!(
                parse_f64(number).unwrap().to_bits(),
                value.to_f64().to_bits()
            );
            assert_eq!(suffix, format!("{index}) |"));
        }
    }
}

#[test]
fn layout_float_roundtrip_and_repeatability() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn empty_score_has_zero_counts_and_no_maxima() {
    let histogram = Histogram::<1, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 }).unwrap();
    let score = Score::new([Tolerance::<f32>::ulps(0)], histogram).unwrap();
    let text = markdown("empty", &score);
    assert_eq!(text.lines().count(), 17);
    for measure in [
        "cases",
        "tier 1: 0 ULP",
        "failed",
        "class mismatch",
        "no verdict",
    ] {
        assert!(text.contains(&format!("| {measure} | 0 |\n")));
    }
    assert!(text.contains("| largest ULP distance | - |\n"));
    assert!(text.contains("| largest absolute error | - |\n"));
    assert!(text.contains("| 0 | 0 | 0 | 0 |\n"));
    assert!(text.ends_with("outside the input range: under 0, over 0, NaN 0\n"));
}

struct Limited {
    remaining: usize,
    refused: bool,
}

impl core::fmt::Write for Limited {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        assert!(!self.refused, "writer called after its first error");
        if text.len() > self.remaining {
            self.refused = true;
            return Err(core::fmt::Error);
        }
        self.remaining -= text.len();
        Ok(())
    }
}

#[test]
fn writer_errors_stop_at_every_output_boundary() {
    let histogram = Histogram::<2, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 }).unwrap();
    let mut score = Score::new(
        [
            Tolerance::AbsRel {
                abs: 0.25,
                rel: 0.5,
            },
            Tolerance::ulps(2),
        ],
        histogram,
    )
    .unwrap();
    score.add(7, 0.5, 1.0_f64, 1.5);
    let len = markdown("limits", &score).len();
    for remaining in 0..=len {
        let mut writer = Limited {
            remaining,
            refused: false,
        };
        assert_eq!(
            write_markdown(&mut writer, "limits", &score).is_ok(),
            remaining == len
        );
    }
}

#[test]
fn title_is_written_verbatim() {
    let histogram = Histogram::<1, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 }).unwrap();
    let score = Score::new([Tolerance::<f64>::ulps(0)], histogram).unwrap();
    for title in ["", "a|b", "μ\nsecond line", " tabs\tand spaces "] {
        assert!(markdown(title, &score).starts_with(&format!("## {title}\n\n")));
    }
}
