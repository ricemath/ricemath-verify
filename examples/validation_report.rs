//! Writes the validation report (one JSON line for each function and type of the fixture plan) to the path of the first argument.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "the fixture helpers of the tests panic on a bad fixture; tests/common/ is not changed"
)]
mod common;

use common::Report;
type Entry = (&'static str, &'static str, Report);
mod replays {
    use super::{Entry, common};
    use ricemath_verify::{
        Axis, Error, Expect, Float, Histogram, Score, Tolerance, XBin, abs_error, check, class,
        class_match, error_bin, first_passing, l2_norm, list, max_abs_error, parse_expect,
        parse_f32, parse_f64, parse_table, rel_error, rel_l2_error, rel_max_error, ulp_distance,
        ulp_error, ulp_size, write_markdown, write_repr_f64, write_summary, x_bin,
    };
    type Fixed<T> = Score<T, 3, 4, 8>;
    macro_rules! both {
        ($out:expr, $name:literal, $f:ident) => {
            for (ty, r) in [
                ("f64", common::replay_exact($name, "f64", $f::<f64>)),
                ("f32", common::replay_exact($name, "f32", $f::<f32>)),
            ] {
                $out.push(($name, ty, r));
            }
        };
    }
    macro_rules! both_values {
        ($out:expr, $name:literal, $f:ident) => {
            $out.push((
                $name,
                "f64",
                common::replay_values::<f64, _>($name, $f::<f64>),
            ));
            $out.push((
                $name,
                "f32",
                common::replay_values::<f32, _>($name, $f::<f32>),
            ));
        };
    }
    fn bad_args() -> Error {
        Error::InvalidInput {
            name: "args",
            reason: "invalid report replay arguments",
        }
    }
    fn operands<T: Float>(s: &str) -> Result<(T, T), Error> {
        match common::floats::<T>(s).as_slice() {
            [a, b] => Ok((*a, *b)),
            _ => Err(bad_args()),
        }
    }
    fn distance_text<T: Float>(s: &str) -> Result<String, Error> {
        let (a, b) = operands::<T>(s)?;
        Ok(ulp_distance(a, b).map_or_else(|| "none".to_string(), |d| d.to_string()))
    }
    fn size_text<T: Float>(s: &str) -> Result<String, Error> {
        ulp_size(common::float::<T>(s)).map(common::hex)
    }
    fn class_text<T: Float>(s: &str) -> String {
        class(common::float::<T>(s)).name().to_string()
    }
    fn match_text<T: Float>(s: &str) -> Result<String, Error> {
        let (a, b) = operands::<T>(s)?;
        Ok(class_match(a, b).to_string())
    }
    fn abs_text<T: Float>(s: &str) -> Result<String, Error> {
        let (a, b) = operands::<T>(s)?;
        abs_error(a, b).map(common::hex)
    }
    fn rel<T: Float>(s: &str) -> Result<T, Error> {
        let (a, b) = operands::<T>(s)?;
        rel_error(a, b)
    }
    fn decode<T: Float>(text: &str) -> Result<(Vec<Tolerance<T>>, T, T), Error> {
        let (prefix, got) = text.rsplit_once(',').ok_or_else(bad_args)?;
        let (tiers, expected) = prefix.rsplit_once(',').ok_or_else(bad_args)?;
        let tiers = if tiers == "-" || tiers.is_empty() {
            Vec::new()
        } else {
            tiers_of::<T>(tiers)?
        };
        Ok((tiers, common::float::<T>(expected), common::float::<T>(got)))
    }
    fn check_text<T: Float>(text: &str) -> Result<String, Error> {
        let (tiers, expected, got) = decode::<T>(text)?;
        check(tiers.first().ok_or_else(bad_args)?, expected, got).map(|pass| pass.to_string())
    }
    fn first_text<T: Float>(text: &str) -> Result<String, Error> {
        let (tiers, expected, got) = decode::<T>(text)?;
        first_passing(&tiers, expected, got)
            .map(|tier| tier.map_or_else(|| "none".to_string(), |i| i.to_string()))
    }
    fn number(text: &str) -> Result<usize, Error> {
        text.parse().map_err(|_| bad_args())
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
        let [kind, lo, hi, bins, input] = p.as_slice() else {
            return Err(bad_args());
        };
        let axis = axis_of(common::axis(&[*kind, *lo, *hi].join(",")));
        let bin = x_bin(&axis, number(bins)?, common::float::<f64>(input))?;
        Ok(match bin {
            XBin::Bin(i) => format!("bin:{i}"),
            XBin::Under => "under".to_string(),
            XBin::Over => "over".to_string(),
            XBin::Nan => "nan".to_string(),
        })
    }
    fn error_bin_text(args: &str) -> Result<String, Error> {
        let (bins, d) = args.split_once(',').unwrap_or((args, ""));
        let d = (d != "none")
            .then(|| d.parse::<u64>().map_err(|_| bad_args()))
            .transpose()?;
        error_bin(number(bins)?, d).map(|j| j.to_string())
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
    #[cfg(feature = "std")]
    fn file_text(args: &str) -> Result<String, Error> {
        let text = ricemath_verify::read_file(&common::repo_path(args))?;
        Ok(format!(
            "bytes={};lines={}",
            text.len(),
            text.matches('\n').count()
        ))
    }
    fn expect_text(s: &str) -> Result<String, Error> {
        parse_expect(&common::unescape(s)).map(|e| match e {
            Expect::Value => "value".to_string(),
            Expect::NoValue => "NoValue".to_string(),
            Expect::Io => "Io".to_string(),
            Expect::InvalidInput(name) => format!("InvalidInput:{name}"),
            Expect::Format(line) => format!("Format:{line}"),
        })
    }
    fn list_text(s: &str) -> Result<String, Error> {
        let text = common::unescape(s);
        let (separator, text) = text.split_once('|').ok_or_else(bad_args)?;
        let items: Vec<_> = list(text, separator.chars().next().ok_or_else(bad_args)?)?.collect();
        Ok(format!("{}:{}", items.len(), items.join("|")))
    }
    fn repr_text(s: &str) -> Result<String, Error> {
        let mut text = String::new();
        write_repr_f64(&mut text, common::float::<f64>(s)).map_err(|_| bad_args())?;
        Ok(text)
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
    fn pair<T: Float>(s: &str) -> Result<(Vec<T>, Vec<T>), Error> {
        let (e, g) = s.split_once('|').ok_or_else(bad_args)?;
        Ok((common::floats::<T>(e), common::floats::<T>(g)))
    }
    fn norm<T: Float>(s: &str) -> Result<T, Error> {
        l2_norm(&common::floats::<T>(s))
    }
    fn rel_l2<T: Float>(s: &str) -> Result<T, Error> {
        let (e, g) = pair::<T>(s)?;
        rel_l2_error(&e, &g)
    }
    fn rel_max<T: Float>(s: &str) -> Result<T, Error> {
        let (e, g) = pair::<T>(s)?;
        rel_max_error(&e, &g)
    }
    fn max_abs<T: Float>(s: &str) -> Result<String, Error> {
        let (e, g) = pair::<T>(s)?;
        max_abs_error(&e, &g).map(|(m, i)| format!("{}@{i}", common::hex(m)))
    }
    fn ulp_error_of<T: Float>(args: &str) -> Result<f64, Error> {
        let (oracle, got) = args.split_once(',').unwrap_or_default();
        ulp_error(common::float::<f64>(oracle), common::float::<T>(got))
    }
    fn filled<T: Float>(text: &str) -> Result<Fixed<T>, Error> {
        let mut parts = text.split('|');
        let tiers =
            <[Tolerance<T>; 3]>::try_from(tiers_of::<T>(parts.next().ok_or_else(bad_args)?)?)
                .map_err(|_| bad_args())?;
        let axis = axis_of(common::axis(parts.next().ok_or_else(bad_args)?));
        let mut score = Score::new(tiers, Histogram::new(axis)?)?;
        for c in common::cases::<T>(parts.next().ok_or_else(bad_args)?) {
            score.add(c.index, c.input, c.expected, c.got);
        }
        Ok(score)
    }
    fn tiers_of<T: Float>(list: &str) -> Result<Vec<Tolerance<T>>, Error> {
        let tiers = common::tiers::<T>(list).into_iter();
        tiers
            .map(|tier| match tier {
                common::Tier::AbsRel(a, r) => Tolerance::abs_rel(a, r),
                common::Tier::Ulps(n) => Ok(Tolerance::ulps(n)),
            })
            .collect()
    }
    fn summary<T: Float>(text: &str) -> Result<String, Error> {
        let mut line = String::new();
        write_summary(&mut line, &filled::<T>(text)?).map_err(|_| bad_args())?;
        Ok(line)
    }
    fn markdown<T: Float>(text: &str) -> Result<String, Error> {
        let text = common::unescape(text);
        let (title, rest) = text.split_once('|').ok_or_else(bad_args)?;
        let mut out = String::new();
        write_markdown(&mut out, title, &filled::<T>(rest)?).map_err(|_| bad_args())?;
        Ok(out)
    }
    macro_rules! one {
        ($out:expr, $name:literal, $ty:literal, $f:expr) => {
            $out.push(($name, $ty, common::replay_exact($name, $ty, $f)));
        };
    }
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn given_missing_arguments_when_decoded_then_an_error_is_returned() {
            assert!(distance_text::<f64>("-").is_err());
            assert!(decode::<f64>("").is_err());
            assert!(check_text::<f64>("-,0x3ff0000000000000,0x3ff0000000000000").is_err());
            assert!(x_bin_text("").is_err());
            assert!(list_text("").is_err());
            assert!(list_text("|").is_err());
            assert!(pair::<f64>("").is_err());
            assert!(filled::<f64>("ulps:0").is_err());
            assert!(markdown::<f64>("").is_err());
        }

        #[test]
        fn given_invalid_integers_when_decoded_then_an_error_is_returned() {
            assert!(number("invalid").is_err());
            assert!(error_bin_text("invalid,none").is_err());
            assert!(error_bin_text("8,invalid").is_err());
        }
    }
    pub(super) fn all() -> Vec<Entry> {
        let out = &mut Vec::new();
        both!(out, "ulp_distance", distance_text);
        both!(out, "ulp_size", size_text);
        one!(out, "class", "f64", |s| Ok(class_text::<f64>(s)));
        one!(out, "class", "f32", |s| Ok(class_text::<f32>(s)));
        both!(out, "class_match", match_text);
        both!(out, "abs_error", abs_text);
        both_values!(out, "rel_error", rel);
        both!(out, "check", check_text);
        both!(out, "first_passing", first_text);
        one!(out, "x_bin", "-", x_bin_text);
        one!(out, "error_bin", "-", error_bin_text);
        one!(out, "parse_table", "-", table_text);
        #[cfg(feature = "std")]
        one!(out, "read_file", "-", file_text);
        one!(out, "parse_f64", "f64", |s| number_text(parse_f64(
            &common::unescape(s)
        )));
        one!(out, "parse_f32", "f32", |s| number_text(parse_f32(
            &common::unescape(s)
        )));
        one!(out, "parse_expect", "-", expect_text);
        one!(out, "list", "-", list_text);
        one!(out, "write_repr_f64", "-", repr_text);
        both_values!(out, "l2_norm", norm);
        both_values!(out, "rel_l2_error", rel_l2);
        both_values!(out, "rel_max_error", rel_max);
        both!(out, "max_abs_error", max_abs);
        let f64_row = common::replay_values::<f64, _>("ulp_error", ulp_error_of::<f64>);
        out.push(("ulp_error", "f64", f64_row));
        let f32_row = common::replay_values_in::<f64, _>("ulp_error", "f32", ulp_error_of::<f32>);
        out.push(("ulp_error", "f32", f32_row));
        both!(out, "write_summary", summary);
        both!(out, "write_markdown", markdown);
        core::mem::take(out)
    }
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let mut lines = Vec::new();
    for (function, ty, r) in replays::all() {
        let (rows, error_rows, x_rows) = r.counts();
        lines.push(format!(
            "  {{\"function\":\"{function}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e}}}",
            r.worst
        ));
    }
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))?;
    Ok(())
}
