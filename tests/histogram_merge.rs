//! Generated integer/numpy routes and algebraic histogram properties.
mod common;
use ricemath_verify::histogram::{
    Axis, Histogram, error_quantile, histogram_total, merge_histograms,
};
fn histogram(cases: &str, hi: f64) -> Histogram<4, 8> {
    let mut h = Histogram::new(Axis::Linear { lo: 0.0, hi }).unwrap();
    for case in cases.split(',').filter(|s| *s != "-") {
        let (x, d) = case.split_once(':').unwrap();
        h.add(
            x.parse().unwrap(),
            if d == "none" {
                None
            } else {
                Some(d.parse().unwrap())
            },
        );
    }
    h
}
fn counts(h: &Histogram<4, 8>) -> String {
    (0..4)
        .flat_map(|i| (0..8).map(move |j| h.cell(i, j)))
        .chain([h.under(), h.over(), h.nan()])
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",")
}
#[test]
fn generated_rows_routes_o_and_x() {
    let replay = common::replay_exact("error_bin", "-", |s| {
        let (bins, d) = s.split_once(',').unwrap();
        ricemath_verify::histogram::error_bin(
            bins.parse().unwrap(),
            (d != "none").then(|| d.parse().unwrap()),
        )
        .map(|j| j.to_string())
    });
    assert_eq!(replay.counts(), (98, 28, 55));
    let mut rows = [0; 3];
    let mut errors = [0; 3];
    let mut lines = include_str!("data/histogram_merge.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'));
    assert_eq!(lines.next(), Some("function\ttype\targs\terror\tvalue\tx"));
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 6);
        let (a, b) = f[2].split_once('|').unwrap_or((f[2], ""));
        let mut h = histogram(a, 4.0);
        let (i, result) = match f[0] {
            "merge_histograms" => (
                0,
                merge_histograms(&mut h, &histogram(b, if f[3] == "-" { 4.0 } else { 8.0 }))
                    .map(|()| counts(&h)),
            ),
            "histogram_total" => (1, Ok(histogram_total(&h).to_string())),
            "error_quantile" => {
                let (num, den) = b.split_once('/').unwrap();
                (
                    2,
                    error_quantile(&h, num.parse().unwrap(), den.parse().unwrap())
                        .map(|v| v.map_or_else(|| "none".into(), |j| j.to_string())),
                )
            }
            other => panic!("unknown function {other}"),
        };
        rows[i] += 1;
        if f[3] == "-" {
            let value = result.unwrap();
            assert_eq!(value, f[4], "route O: {line}");
            assert_eq!(value, f[5], "route X: {line}");
        } else {
            assert_eq!(common::token(&result.unwrap_err()), f[3], "{line}");
            assert_eq!(h, histogram(a, 4.0));
            errors[i] += 1;
        }
    }
    assert_eq!(rows, [10, 8, 20]);
    assert_eq!(errors, [1, 0, 3]);
}
#[test]
fn route_p_merge_and_quantiles() {
    let a = histogram("0.5:0,1.5:2,-1:none,5:0,NaN:none", 4.0);
    let b = histogram("3.5:32,2.5:none,0.5:1", 4.0);
    let (mut ab, mut ba) = (a.clone(), b.clone());
    merge_histograms(&mut ab, &b).unwrap();
    merge_histograms(&mut ba, &a).unwrap();
    assert_eq!(ab, ba);
    assert_eq!(
        histogram_total(&ab),
        histogram_total(&a) + histogram_total(&b)
    );
    let quantiles: Vec<_> = (0..=100)
        .map(|num| error_quantile(&ab, num, 100).unwrap().unwrap())
        .collect();
    assert!(quantiles.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(error_quantile(&ab, 0, 1), Ok(Some(0)));
    assert_eq!(error_quantile(&ab, 1, 2), Ok(Some(2)));
    assert_eq!(error_quantile(&ab, 1, 1), Ok(Some(7)));
    let mut huge = histogram("0.5:1,3.5:32,-1:0,5:0,NaN:0", 4.0);
    for _ in 0..65 {
        let copy = huge.clone();
        merge_histograms(&mut huge, &copy).unwrap();
    }
    assert_eq!(huge.cell(0, 1), u64::MAX);
    assert_eq!(
        (huge.under(), huge.over(), huge.nan()),
        (u64::MAX, u64::MAX, u64::MAX)
    );
    assert_eq!(histogram_total(&huge), u64::MAX);
    assert_eq!(error_quantile(&huge, 1, 2), Ok(Some(1)));
    assert_eq!(error_quantile(&huge, u64::MAX - 1, u64::MAX), Ok(Some(6)));
}
