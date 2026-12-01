//! Writes the validation report (one JSON line for each function and type of the fixture plan) to the path of the first argument.
//!
//! Every row of `tests/fixtures/` is replayed with the closures of the test files in `tests/`;
//! the replay helper panics on a failed row, so a written report means that every row passed.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "the fixture helpers of the tests panic on a bad fixture; tests/common/ is not changed"
)]
mod common;

use core::fmt::Write as _;

use common::Report;

/// One entry of the report: function, type, counts.
type Entry = (&'static str, &'static str, Report);

/// The closures of the test files, in the order of the table `PLAN` of `tests/fixtures.rs`.
#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "these closures are the ones of the test files, which may unwrap, index and panic"
)]
mod replays {
    use super::{Entry, common};
    use common::Report;
    use ricemath_verify::field::{
        Expect, list, parse_expect, parse_f32, parse_f64, write_repr_f64,
    };
    use ricemath_verify::fractional::ulp_error;
    use ricemath_verify::histogram::{Axis, Histogram, XBin, error_bin, x_bin};
    use ricemath_verify::metric::{abs_error, class, class_match, rel_error};
    use ricemath_verify::report::write_markdown;
    use ricemath_verify::score::{Score, write_summary};
    use ricemath_verify::table::parse_table;
    use ricemath_verify::tolerance::{Tolerance, check, first_passing};
    use ricemath_verify::ulp::{ulp_distance, ulp_size};
    use ricemath_verify::vector::{l2_norm, max_abs_error, rel_l2_error, rel_max_error};
    use ricemath_verify::{Error, Float};

    type Fixed<T> = Score<T, 3, 4, 8>;

    fn distance_text<T: Float>(s: &str) -> String {
        let a = common::floats::<T>(s);
        ulp_distance(a[0], a[1]).map_or_else(|| "none".to_string(), |d| d.to_string())
    }

    fn size_text<T: Float>(s: &str) -> Result<String, Error> {
        ulp_size(common::float::<T>(s)).map(common::hex)
    }

    pub(super) fn ulp(out: &mut Vec<Entry>) {
        let r = common::replay_exact("ulp_distance", "f64", |s| Ok(distance_text::<f64>(s)));
        out.push(("ulp_distance", "f64", r));
        let r = common::replay_exact("ulp_distance", "f32", |s| Ok(distance_text::<f32>(s)));
        out.push(("ulp_distance", "f32", r));
        let r = common::replay_exact("ulp_size", "f64", size_text::<f64>);
        out.push(("ulp_size", "f64", r));
        let r = common::replay_exact("ulp_size", "f32", size_text::<f32>);
        out.push(("ulp_size", "f32", r));
    }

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

    pub(super) fn metric(out: &mut Vec<Entry>) {
        let r = common::replay_exact("class", "f64", |s| Ok(class_text::<f64>(s)));
        out.push(("class", "f64", r));
        let r = common::replay_exact("class", "f32", |s| Ok(class_text::<f32>(s)));
        out.push(("class", "f32", r));
        let r = common::replay_exact("class_match", "f64", |s| Ok(match_text::<f64>(s)));
        out.push(("class_match", "f64", r));
        let r = common::replay_exact("class_match", "f32", |s| Ok(match_text::<f32>(s)));
        out.push(("class_match", "f32", r));
        let r = common::replay_exact("abs_error", "f64", abs_text::<f64>);
        out.push(("abs_error", "f64", r));
        let r = common::replay_exact("abs_error", "f32", abs_text::<f32>);
        out.push(("abs_error", "f32", r));
        let r = common::replay_values::<f64, _>("rel_error", rel::<f64>);
        out.push(("rel_error", "f64", r));
        let r = common::replay_values::<f32, _>("rel_error", rel::<f32>);
        out.push(("rel_error", "f32", r));
    }

    type Decoded<T> = (Vec<Tolerance<T>>, T, T);

    fn decode<T: Float>(text: &str) -> Result<Decoded<T>, Error> {
        let (prefix, got) = text.rsplit_once(',').unwrap();
        let (tiers, expected) = prefix.rsplit_once(',').unwrap();
        let tiers = if tiers == "-" || tiers.is_empty() {
            Vec::new()
        } else {
            common::tiers::<T>(tiers)
                .into_iter()
                .map(|tier| match tier {
                    common::Tier::AbsRel(a, r) => Tolerance::abs_rel(a, r),
                    common::Tier::Ulps(n) => Ok(Tolerance::ulps(n)),
                })
                .collect::<Result<_, _>>()?
        };
        Ok((tiers, common::float::<T>(expected), common::float::<T>(got)))
    }

    fn tolerance_pair<T: Float>(ty: &'static str) -> [Report; 2] {
        let c = common::replay_exact("check", ty, |text| {
            let (tiers, expected, got) = decode::<T>(text)?;
            check(tiers.first().unwrap(), expected, got).map(|pass| pass.to_string())
        });
        let f = common::replay_exact("first_passing", ty, |text| {
            let (tiers, expected, got) = decode::<T>(text)?;
            first_passing(&tiers, expected, got)
                .map(|tier| tier.map_or_else(|| "none".to_string(), |i| i.to_string()))
        });
        [c, f]
    }

    pub(super) fn tolerance(out: &mut Vec<Entry>) {
        let [c64, f64_] = tolerance_pair::<f64>("f64");
        let [c32, f32_] = tolerance_pair::<f32>("f32");
        out.push(("check", "f64", c64));
        out.push(("check", "f32", c32));
        out.push(("first_passing", "f64", f64_));
        out.push(("first_passing", "f32", f32_));
    }

    fn number(text: &str) -> usize {
        text.parse().unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    fn axis_of((log, lo, hi): (bool, f64, f64)) -> Axis {
        if log {
            Axis::Log10 { lo, hi }
        } else {
            Axis::Linear { lo, hi }
        }
    }

    fn x_bin_text(args: &str) -> Result<String, Error> {
        let p: Vec<&str> = args.split(',').collect();
        assert_eq!(p.len(), 5, "bad args {args:?}");
        let axis = axis_of(common::axis(&p[..3].join(",")));
        let bin = x_bin(&axis, number(p[3]), common::float::<f64>(p[4]))?;
        Ok(match bin {
            XBin::Bin(i) => format!("bin:{i}"),
            XBin::Under => "under".to_string(),
            XBin::Over => "over".to_string(),
            XBin::Nan => "nan".to_string(),
        })
    }

    fn error_bin_text(args: &str) -> Result<String, Error> {
        let (bins, d) = args.split_once(',').unwrap_or((args, ""));
        let d = (d != "none").then(|| d.parse::<u64>().unwrap_or_else(|e| panic!("{args}: {e}")));
        error_bin(number(bins), d).map(|j| j.to_string())
    }

    pub(super) fn histogram(out: &mut Vec<Entry>) {
        let r = common::replay_exact("x_bin", "-", x_bin_text);
        out.push(("x_bin", "-", r));
        let r = common::replay_exact("error_bin", "-", error_bin_text);
        out.push(("error_bin", "-", r));
    }

    fn table_text(args: &str) -> Result<String, Error> {
        let text = common::unescape(args);
        let table = parse_table(&text)?;
        let mut records = table.records();
        let (lines, first) = records.next().map_or_else(
            || ("-".to_string(), "-".to_string()),
            |first| {
                let last = records.last().unwrap_or(first);
                let fields: Vec<_> = (0..table.column_count())
                    .filter_map(|i| first.field(i))
                    .collect();
                (
                    format!("{},{}", first.line(), last.line()),
                    fields.join("|"),
                )
            },
        );
        Ok(format!(
            "columns={};header={};records={};lines={lines};first={first}",
            table.column_count(),
            table.header_lines(),
            table.record_count()
        ))
    }

    pub(super) fn table(out: &mut Vec<Entry>) {
        let r = common::replay_exact("parse_table", "-", table_text);
        out.push(("parse_table", "-", r));
        #[cfg(feature = "std")]
        {
            let r = common::replay_exact("read_file", "-", |args| {
                let text = ricemath_verify::table::read_file(&common::repo_path(args))?;
                Ok(format!(
                    "bytes={};lines={}",
                    text.len(),
                    text.matches('\n').count()
                ))
            });
            out.push(("read_file", "-", r));
        }
    }

    fn number_text<T: Float>(parsed: Result<T, Error>) -> Result<String, Error> {
        parsed.map(|x| {
            if x.is_nan() {
                "nan".to_string()
            } else {
                common::hex(x)
            }
        })
    }

    pub(super) fn field(out: &mut Vec<Entry>) {
        let r = common::replay_exact("parse_f64", "f64", |s| {
            number_text(parse_f64(&common::unescape(s)))
        });
        out.push(("parse_f64", "f64", r));
        let r = common::replay_exact("parse_f32", "f32", |s| {
            number_text(parse_f32(&common::unescape(s)))
        });
        out.push(("parse_f32", "f32", r));
        let r = common::replay_exact("parse_expect", "-", |s| {
            parse_expect(&common::unescape(s)).map(|e| match e {
                Expect::Value => "value".to_string(),
                Expect::NoValue => "NoValue".to_string(),
                Expect::Io => "Io".to_string(),
                Expect::InvalidInput(name) => format!("InvalidInput:{name}"),
                Expect::Format(line) => format!("Format:{line}"),
            })
        });
        out.push(("parse_expect", "-", r));
        let r = common::replay_exact("list", "-", |s| {
            let text = common::unescape(s);
            let (separator, text) = text.split_once('|').unwrap();
            let items: Vec<_> = list(text, separator.chars().next().unwrap())?.collect();
            Ok(format!("{}:{}", items.len(), items.join("|")))
        });
        out.push(("list", "-", r));
        let r = common::replay_exact("write_repr_f64", "-", |s| {
            let mut text = String::new();
            write_repr_f64(&mut text, common::float::<f64>(s)).unwrap();
            Ok(text)
        });
        out.push(("write_repr_f64", "-", r));
    }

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

    pub(super) fn vector(out: &mut Vec<Entry>) {
        let r = common::replay_values::<f64, _>("l2_norm", norm::<f64>);
        out.push(("l2_norm", "f64", r));
        let r = common::replay_values::<f32, _>("l2_norm", norm::<f32>);
        out.push(("l2_norm", "f32", r));
        let r = common::replay_values::<f64, _>("rel_l2_error", rel_l2::<f64>);
        out.push(("rel_l2_error", "f64", r));
        let r = common::replay_values::<f32, _>("rel_l2_error", rel_l2::<f32>);
        out.push(("rel_l2_error", "f32", r));
        let r = common::replay_values::<f64, _>("rel_max_error", rel_max::<f64>);
        out.push(("rel_max_error", "f64", r));
        let r = common::replay_values::<f32, _>("rel_max_error", rel_max::<f32>);
        out.push(("rel_max_error", "f32", r));
        let r = common::replay_exact("max_abs_error", "f64", max_abs::<f64>);
        out.push(("max_abs_error", "f64", r));
        let r = common::replay_exact("max_abs_error", "f32", max_abs::<f32>);
        out.push(("max_abs_error", "f32", r));
    }

    fn ulp_error_of<T: Float>(args: &str) -> Result<f64, Error> {
        let (oracle, got) = args.split_once(',').unwrap_or_default();
        ulp_error(common::float::<f64>(oracle), common::float::<T>(got))
    }

    pub(super) fn fractional(out: &mut Vec<Entry>) {
        let r = common::replay_values::<f64, _>("ulp_error", ulp_error_of::<f64>);
        out.push(("ulp_error", "f64", r));
        let r = common::replay_values_in::<f64, _>("ulp_error", "f32", ulp_error_of::<f32>);
        out.push(("ulp_error", "f32", r));
    }

    /// The empty score and the filled score of one argument text.
    fn filled<T: Float>(text: &str) -> Fixed<T> {
        let mut parts = text.split('|');
        let tiers = tolerances::<T>(parts.next().unwrap());
        let axis = axis_of(common::axis(parts.next().unwrap()));
        let mut score = Score::new(tiers, Histogram::new(axis).unwrap()).unwrap();
        for c in common::cases::<T>(parts.next().unwrap()) {
            score.add(c.index, c.input, c.expected, c.got);
        }
        score
    }

    fn tolerances<T: Float>(list: &str) -> [Tolerance<T>; 3] {
        let tiers: Vec<Tolerance<T>> = common::tiers::<T>(list)
            .into_iter()
            .map(|tier| match tier {
                common::Tier::AbsRel(a, r) => Tolerance::abs_rel(a, r).unwrap(),
                common::Tier::Ulps(n) => Tolerance::ulps(n),
            })
            .collect();
        <[Tolerance<T>; 3]>::try_from(tiers).unwrap()
    }

    fn summary<T: Float>(text: &str) -> String {
        let mut line = String::new();
        write_summary(&mut line, &filled::<T>(text)).unwrap();
        line
    }

    fn markdown<T: Float>(text: &str) -> String {
        let text = common::unescape(text);
        let (title, rest) = text.split_once('|').unwrap();
        let mut out = String::new();
        write_markdown(&mut out, title, &filled::<T>(rest)).unwrap();
        out
    }

    pub(super) fn score(out: &mut Vec<Entry>) {
        let r = common::replay_exact("write_summary", "f64", |t| Ok(summary::<f64>(t)));
        out.push(("write_summary", "f64", r));
        let r = common::replay_exact("write_summary", "f32", |t| Ok(summary::<f32>(t)));
        out.push(("write_summary", "f32", r));
        let r = common::replay_exact("write_markdown", "f64", |t| Ok(markdown::<f64>(t)));
        out.push(("write_markdown", "f64", r));
        let r = common::replay_exact("write_markdown", "f32", |t| Ok(markdown::<f32>(t)));
        out.push(("write_markdown", "f32", r));
    }
}

/// Adds the line of one `(function, type)` pair.
fn line(out: &mut String, (function, ty, r): &Entry) -> core::fmt::Result {
    let (rows, error_rows, x_rows) = r.counts();
    writeln!(
        out,
        "  {{\"function\":\"{function}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e}}},",
        r.worst
    )
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let mut entries = Vec::new();
    replays::ulp(&mut entries);
    replays::metric(&mut entries);
    replays::tolerance(&mut entries);
    replays::histogram(&mut entries);
    replays::table(&mut entries);
    replays::field(&mut entries);
    replays::vector(&mut entries);
    replays::fractional(&mut entries);
    replays::score(&mut entries);
    let mut body = String::new();
    for entry in &entries {
        line(&mut body, entry)?;
    }
    // The last entry has no comma.
    let body = body.trim_end().trim_end_matches(',');
    std::fs::write(path, format!("[\n{body}\n]\n"))?;
    Ok(())
}
