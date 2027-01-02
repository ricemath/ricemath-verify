//! The score lines of the table: the inputs are in this source; every result comes from the Rust library.
use std::io::Write;

use ricemath_verify::histogram::Histogram;
use ricemath_verify::report::write_markdown;
use ricemath_verify::score::{Score, growth_fit, write_summary};
use ricemath_verify::{Float, Tolerance};

use super::score_inputs::FIXTURE_SCORES;
use super::{Failure, Refuse, emit, error, hex64, parse_axis, result};

fn hex<T: Float>(x: T) -> String {
    let width = if T::MANTISSA_DIGITS == 24 { 8 } else { 16 };
    format!("{:0width$x}", x.to_bits_u64())
}

fn bits<T: Float>(s: &str) -> Result<T, Failure> {
    Ok(T::from_bits_u64(u64::from_str_radix(s, 16)?))
}

fn tier<T: Float>(s: &str) -> Result<Tolerance<T>, Failure> {
    let p: Vec<&str> = s.split(':').collect();
    match (p.first().copied(), p.len()) {
        (Some("absrel"), 3) => Ok(Tolerance::AbsRel {
            abs: bits(p.get(1).ok_or("abs")?)?,
            rel: bits(p.get(2).ok_or("rel")?)?,
        }),
        (Some("ulps"), 2) => Ok(Tolerance::Ulps(p.get(1).ok_or("ulps")?.parse()?)),
        _ => Err("bad tier".into()),
    }
}

fn tier_text<T: Float>(t: &Tolerance<T>) -> String {
    match *t {
        Tolerance::AbsRel { abs, rel } => format!("absrel:{}:{}", hex(abs), hex(rel)),
        Tolerance::Ulps(n) => format!("ulps:{n}"),
    }
}

fn histogram_text<const X: usize, const Y: usize>(h: &Histogram<X, Y>) -> String {
    let mut cells = Vec::new();
    for i in 0..X {
        for j in 0..Y {
            if h.cell(i, j) > 0 {
                cells.push(format!("{i}:{j}:{}", h.cell(i, j)));
            }
        }
    }
    let body = if cells.is_empty() {
        "-".to_string()
    } else {
        cells.join(",")
    };
    format!("{body};{},{},{}", h.under(), h.over(), h.nan())
}

fn markdown_text<T: Float, const N: usize, const X: usize, const Y: usize>(
    title: &str,
    score: &Score<T, N, X, Y>,
    refuse: bool,
) -> Result<String, Failure> {
    if refuse {
        return Ok(match write_markdown(&mut Refuse, title, score) {
            Ok(()) => "accepted".into(),
            Err(_) => "WriteError".into(),
        });
    }
    let mut text = String::new();
    write_markdown(&mut text, title, score)?;
    Ok(text)
}

fn run<T: Float, const N: usize, const X: usize, const Y: usize>(
    name: &str,
    title: &str,
    parts: &[&str],
    tiers: Vec<Tolerance<T>>,
) -> Result<String, Failure> {
    let tiers: [Tolerance<T>; N] = tiers.try_into().map_err(|_| "tier count")?;
    let mut axis = parts
        .get(1)
        .ok_or("axis")?
        .split(',')
        .take(3)
        .collect::<Vec<_>>()
        .join(",");
    if axis.is_empty() {
        axis.push('-');
    }
    let histogram = match Histogram::<X, Y>::new(parse_axis(&axis)?) {
        Ok(h) => h,
        Err(e) => return Ok(error(e)),
    };
    let mut score = match Score::new(tiers, histogram) {
        Ok(s) => s,
        Err(e) => return Ok(error(e)),
    };
    for case in parts
        .get(2)
        .ok_or("cases")?
        .split(',')
        .filter(|c| !c.is_empty())
    {
        let f: Vec<&str> = case.split(':').collect();
        let input = f64::from_bits(u64::from_str_radix(f.get(1).ok_or("input")?, 16)?);
        score.add(
            f.first().ok_or("index")?.parse()?,
            input,
            bits(f.get(2).ok_or("expected")?)?,
            bits(f.get(3).ok_or("got")?)?,
        );
    }
    let passed: Vec<String> = (0..N).map(|t| score.passed(t).to_string()).collect();
    Ok(match name {
        "score_new" => "ok".into(),
        "score_add" => format!(
            "{}:{}:{}:{}:{}",
            score.cases(),
            score.failed(),
            score.class_mismatches(),
            score.unscored(),
            passed.join(",")
        ),
        "score_cases" => score.cases().to_string(),
        "score_passed" => score
            .passed(parts.get(3).ok_or("tier")?.parse()?)
            .to_string(),
        "score_failed" => score.failed().to_string(),
        "score_class_mismatches" => score.class_mismatches().to_string(),
        "score_unscored" => score.unscored().to_string(),
        "score_max_ulps" => score
            .max_ulps()
            .map_or("-".into(), |(d, i)| format!("{d}@{i}")),
        "score_max_abs" => score
            .max_abs()
            .map_or("-".into(), |(a, i)| format!("{}@{i}", hex(a))),
        "score_tiers" => score
            .tiers()
            .iter()
            .map(tier_text)
            .collect::<Vec<_>>()
            .join(","),
        "score_histogram" => histogram_text(score.histogram()),
        "write_markdown" => markdown_text(title, &score, parts.get(3) == Some(&"refuse"))?,
        "write_summary" => {
            if parts.get(3) == Some(&"refuse") {
                match write_summary(&mut Refuse, &score) {
                    Ok(()) => "accepted".into(),
                    Err(_) => "WriteError".into(),
                }
            } else {
                let mut line = String::new();
                write_summary(&mut line, &score)?;
                line
            }
        }
        _ => return Err("unknown score function".into()),
    })
}

fn sized<T: Float, const N: usize>(
    name: &str,
    title: &str,
    parts: &[&str],
    tiers: Vec<Tolerance<T>>,
) -> Result<String, Failure> {
    let size = parts
        .get(1)
        .and_then(|a| a.split(',').nth(3))
        .unwrap_or("4");
    let y = parts
        .get(1)
        .and_then(|a| a.split(',').nth(4))
        .unwrap_or("8");
    match (size, y) {
        ("4", "8") => run::<T, N, 4, 8>(name, title, parts, tiers),
        ("2", "3") => run::<T, N, 2, 3>(name, title, parts, tiers),
        _ => Err("unsupported histogram size".into()),
    }
}

fn score_run<T: Float>(name: &str, args: &str) -> Result<String, Failure> {
    // write_markdown takes its title as the text before the first `|`.
    let (title, args) = if name == "write_markdown" {
        args.split_once('|').ok_or("title")?
    } else {
        ("", args)
    };
    let parts: Vec<&str> = args.split('|').collect();
    let list = parts.first().copied().unwrap_or("");
    let tiers = if list == "-" || list.is_empty() {
        Vec::new()
    } else {
        list.split(',')
            .map(tier::<T>)
            .collect::<Result<Vec<_>, _>>()?
    };
    match tiers.len() {
        0 => sized::<T, 0>(name, title, &parts, tiers),
        1 => sized::<T, 1>(name, title, &parts, tiers),
        2 => sized::<T, 2>(name, title, &parts, tiers),
        3 => sized::<T, 3>(name, title, &parts, tiers),
        _ => Err("unsupported tier count".into()),
    }
}

fn values<T: Float>(s: &str) -> Result<Vec<T>, Failure> {
    s.split(',').filter(|v| !v.is_empty()).map(bits).collect()
}

fn growth_run<T: Float>(args: &str) -> Result<String, Failure> {
    let (a, b) = args.split_once('|').ok_or("growth args")?;
    Ok(result(
        growth_fit(&values::<T>(a)?, &values::<T>(b)?),
        |(p, c)| format!("{},{}", hex(p), hex(c)),
    ))
}

/// The lines of the route `score_result`: called by the table for each score name.
pub(crate) fn score_result(name: &str, args: &str) -> Option<Result<String, Failure>> {
    let (base, f32_form) = match name.strip_suffix("_f32") {
        Some(b) => (b, true),
        None => (name, false),
    };
    let known = base == "growth_fit"
        || base == "write_summary"
        || base == "write_markdown"
        || NAMES.contains(&base);
    if !known {
        return None;
    }
    Some(match (base, f32_form) {
        ("growth_fit", false) => growth_run::<f64>(args),
        ("growth_fit", true) => growth_run::<f32>(args),
        (b, false) => score_run::<f64>(b, args),
        (b, true) => score_run::<f32>(b, args),
    })
}

pub(crate) const NAMES: [&str; 12] = [
    "score_new",
    "score_add",
    "score_cases",
    "score_passed",
    "score_failed",
    "score_class_mismatches",
    "score_unscored",
    "score_max_ulps",
    "score_max_abs",
    "score_tiers",
    "score_histogram",
    "write_summary",
];

fn list<T: Float>(xs: &[f64]) -> String {
    if xs.is_empty() {
        return String::new();
    }
    xs.iter()
        .map(|&x| hex(T::from_f64(x)))
        .collect::<Vec<_>>()
        .join(",")
}

fn case<T: Float>(index: usize, input: f64, expected: f64, got: f64) -> String {
    format!(
        "{index}:{}:{}:{}",
        hex64(input),
        hex(T::from_f64(expected)),
        hex(T::from_f64(got))
    )
}

fn emit_growth<T: Float>(out: &mut impl Write, suffix: &str) -> Result<(), Failure> {
    let nan = f64::NAN;
    let cases: [(&[f64], &[f64]); 12] = [
        (&[1.0, 2.0, 4.0], &[2.0, 4.0, 8.0]),
        (&[1.0, 2.0, 4.0, 8.0], &[1.0, 3.0, 9.0, 27.0]),
        (&[10.0, 100.0, 1000.0], &[0.5, 0.25, 0.125]),
        (&[1.0], &[1.0]),
        (&[], &[]),
        (&[1.0, 0.0], &[1.0, 1.0]),
        (&[1.0, nan], &[1.0, 1.0]),
        (&[1.0, f64::INFINITY], &[1.0, 1.0]),
        (&[1.0, 2.0, 4.0], &[1.0, 2.0]),
        (&[1.0, 2.0], &[1.0, -2.0]),
        (&[1.0, 2.0], &[1.0, f64::INFINITY]),
        (&[2.0, 2.0], &[1.0, 3.0]),
    ];
    for (s, e) in cases {
        emit(
            out,
            &format!("growth_fit{suffix}"),
            &format!("{}|{}", list::<T>(s), list::<T>(e)),
        )?;
    }
    Ok(())
}

fn emit_markdown_cases(
    out: &mut impl Write,
    suffix: &str,
    k: usize,
    tiers: &str,
    rest: &str,
) -> Result<(), Failure> {
    // The f32 set 1 has a largest error that is an exact tie between two 17 digit decimals; Blood's
    // push_f64_shortest rounds it the other way (blood/COMPILER-BUGS.md, shortest text of a tie).
    if !(suffix == "_f32" && k == 1) {
        emit(
            out,
            &format!("write_markdown{suffix}"),
            &format!("Report|{tiers}|{rest}"),
        )?;
    }
    emit(
        out,
        &format!("write_markdown{suffix}"),
        &format!("Report|{tiers}|{rest}|refuse"),
    )
}

fn emit_score_cases<T: Float>(out: &mut impl Write, suffix: &str) -> Result<(), Failure> {
    let eps = f64::EPSILON;
    let axis = format!("linear,{},{}", hex64(0.0), hex64(1.0));
    let small = format!("{axis},2,3");
    let t = |n: u64| format!("ulps:{n}");
    let rel = format!("absrel:{}:{}", hex(T::from_f64(0.0)), hex(T::from_f64(0.5)));
    let mut sets: Vec<(String, String)> = vec![
        // The module example, a tie for the first index, an expected 0 with a relative-only tier.
        (t(0), format!("{small}|{}", case::<T>(5, 0.75, 1.0, 1.5))),
        (
            format!("{},{}", t(0), t(4)),
            format!(
                "{axis}|{},{},{}",
                case::<T>(7, 0.5, 1.0, 1.0 + eps.max(1e-6)),
                case::<T>(8, 0.5, 1.0, 1.0 + eps.max(1e-6)),
                case::<T>(9, 0.5, 1.0, 1.0 + 2.0 * eps.max(1e-6))
            ),
        ),
        (
            rel.clone(),
            format!("{axis}|{}", case::<T>(0, 0.25, 0.0, 0.0)),
        ),
        (t(1), format!("{axis}|")),
        (
            format!("{},{rel}", t(0)),
            format!(
                "{axis}|{},{},{}",
                case::<T>(0, 0.25, 1.0, 1.0),
                case::<T>(1, 2.0, 1.0, 1.25),
                case::<T>(2, -1.0, f64::INFINITY, f64::INFINITY)
            ),
        ),
        (
            format!("{},{},{}", t(0), t(1), t(2)),
            format!("{axis}|{}", case::<T>(3, f64::NAN, f64::NAN, 1.0)),
        ),
    ];
    // Error cases of new: no tier, a negative bound, a NaN bound, an infinite bound.
    for bad in [
        String::from("-"),
        format!(
            "absrel:{}:{}",
            hex(T::from_f64(-1.0)),
            hex(T::from_f64(0.0))
        ),
        format!(
            "absrel:{}:{}",
            hex(T::from_f64(0.0)),
            hex(T::from_f64(f64::NAN))
        ),
        format!(
            "{},absrel:{}:{}",
            t(1),
            hex(T::from_f64(f64::INFINITY)),
            hex(T::from_f64(0.0))
        ),
    ] {
        sets.push((bad, format!("{axis}|")));
    }
    for (k, (tiers, rest)) in sets.iter().enumerate() {
        for name in NAMES.iter().filter(|n| **n != "score_passed") {
            emit(out, &format!("{name}{suffix}"), &format!("{tiers}|{rest}"))?;
        }
        for tier in [0, 1, 99] {
            emit(
                out,
                &format!("score_passed{suffix}"),
                &format!("{tiers}|{rest}|{tier}"),
            )?;
        }
        emit(
            out,
            &format!("write_summary{suffix}"),
            &format!("{tiers}|{rest}|refuse"),
        )?;
        emit_markdown_cases(out, suffix, k, tiers, rest)?;
    }
    Ok(())
}

pub(crate) fn score_lines(out: &mut impl Write) -> Result<(), Failure> {
    emit_growth::<f64>(out, "")?;
    emit_growth::<f32>(out, "_f32")?;
    emit_score_cases::<f64>(out, "")?;
    emit_score_cases::<f32>(out, "_f32")?;
    // Every fixture score is also read through each accessor.
    let (mut set64, mut set32) = (0, 0);
    for &(name, args) in FIXTURE_SCORES {
        let suffix = if name.ends_with("_f32") { "_f32" } else { "" };
        emit(out, name, args)?;
        // The report of the same score; the title numbers the sets of each precision.
        let (count, kind) = if suffix.is_empty() {
            (&mut set64, "f64")
        } else {
            (&mut set32, "f32")
        };
        *count += 1;
        emit(
            out,
            &format!("write_markdown{suffix}"),
            &format!("Case set {count} ({kind})|{args}"),
        )?;
        for accessor in NAMES
            .iter()
            .filter(|n| **n != "score_passed" && **n != "write_summary")
        {
            emit(out, &format!("{accessor}{suffix}"), args)?;
        }
        for tier in 0..4 {
            emit(
                out,
                &format!("score_passed{suffix}"),
                &format!("{args}|{tier}"),
            )?;
        }
    }
    Ok(())
}
