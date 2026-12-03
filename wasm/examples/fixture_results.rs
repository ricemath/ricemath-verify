//! Native fixture transcript for cross-language replay.
use core::fmt::Write as _;
use ricemath_verify_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write as _};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
fn number(s: &str) -> Result<f64> {
    if let Some(h) = s.strip_prefix("0x") {
        let b = u64::from_str_radix(h, 16)?;
        Ok(if h.len() == 8 {
            f64::from(f32::from_bits(u32::try_from(b)?))
        } else {
            f64::from_bits(b)
        })
    } else {
        Ok(s.parse()?)
    }
}
fn list(s: &str) -> Result<Vec<f64>> {
    if s == "-" || s.is_empty() {
        Ok(Vec::new())
    } else {
        s.split([',', ';']).map(number).collect()
    }
}
fn count(n: usize) -> Result<f64> {
    Ok(f64::from(u32::try_from(n)?))
}
fn bits(s: &str) -> Result<f64> {
    Ok(f64::from_bits(s.parse()?))
}
fn text(s: &str) -> Vec<f64> {
    s.bytes().map(f64::from).collect()
}
fn unescape(s: &str) -> Result<String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' {
            match chars.next().ok_or("escape")? {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '\\' => '\\',
                _ => return Err("escape".into()),
            }
        } else {
            c
        });
    }
    Ok(out)
}
fn pair(s: &str) -> Result<Vec<f64>> {
    let (a, b) = s.split_once('|').ok_or("pair")?;
    let a = list(a)?;
    Ok([vec![count(a.len())?], a, list(b)?].concat())
}
fn axis(s: &str) -> Result<Vec<f64>> {
    let (kind, rest) = s.split_once(',').ok_or("axis")?;
    Ok([vec![f64::from(u8::from(kind == "log10"))], list(rest)?].concat())
}
fn tiers(s: &str) -> Result<Vec<f64>> {
    let mut out = Vec::new();
    for t in s.split(',').filter(|s| !s.is_empty() && *s != "-") {
        let (kind, rest) = t.split_once(':').ok_or("tier")?;
        if kind == "ulps" {
            out.extend([1.0, 0.0, 0.0, bits(rest)?]);
        } else {
            let (a, r) = rest.split_once(':').ok_or("absrel")?;
            out.extend([0.0, number(a)?, number(r)?, 0.0]);
        }
    }
    Ok(out)
}
fn score(s: &str) -> Result<Vec<f64>> {
    let mut p = s.split('|');
    let mut out = tiers(p.next().ok_or("tiers")?)?;
    out.extend(axis(p.next().ok_or("axis")?)?);
    for c in p.next().ok_or("cases")?.split(',').filter(|s| *s != "-") {
        out.extend(c.split(':').map(number).collect::<Result<Vec<_>>>()?);
    }
    Ok(out)
}
fn histogram(s: &str, hi: f64) -> Result<Vec<f64>> {
    let samples: Vec<_> = s.split(',').filter(|s| *s != "-").collect();
    let mut out = vec![0.0, 0.0, hi, count(samples.len())?];
    for sample in samples {
        let (x, d) = sample.split_once(':').ok_or("sample")?;
        out.extend([
            number(x)?,
            if d == "none" { 0.0 } else { bits(d)? },
            f64::from(u8::from(d != "none")),
        ]);
    }
    Ok(out)
}
fn args(f: &str, s: &str, error: &str) -> Result<Vec<f64>> {
    match f {
        "parse_f64" | "parse_f32" | "parse_expect" | "parse_table" | "read_file" => Ok(text(s)),
        "list" => {
            let (sep, s) = s.split_once('|').ok_or("separator")?;
            Ok([
                vec![f64::from(u32::from(sep.chars().next().ok_or("separator")?))],
                text(s),
            ]
            .concat())
        }
        "check" | "first_passing" => {
            let (p, g) = s.rsplit_once(',').ok_or("got")?;
            let (t, e) = p.rsplit_once(',').ok_or("expected")?;
            let eg = vec![number(e)?, number(g)?];
            Ok(if f == "check" {
                [tiers(t)?, eg].concat()
            } else {
                [eg, tiers(t)?].concat()
            })
        }
        "x_bin" => axis(s),
        "error_bin" => {
            let (n, d) = s.split_once(',').ok_or("bin")?;
            Ok(vec![
                number(n)?,
                if d == "none" { 0.0 } else { bits(d)? },
                f64::from(u8::from(d != "none")),
            ])
        }
        "write_summary" => score(s),
        "write_markdown" => {
            let (t, s) = s.split_once('|').ok_or("title")?;
            Ok([vec![count(t.len())?], text(t), score(s)?].concat())
        }
        "merge_histograms" | "histogram_total" | "error_quantile" => {
            let (a, b) = s.split_once('|').unwrap_or((s, ""));
            let h = histogram(a, 4.0)?;
            Ok(match f {
                "merge_histograms" => {
                    [h, histogram(b, if error == "-" { 4.0 } else { 8.0 })?].concat()
                }
                "histogram_total" => h,
                _ => {
                    let (n, d) = b.split_once('/').ok_or("quantile")?;
                    [vec![bits(n)?, bits(d)?], h].concat()
                }
            })
        }
        "growth_fit" | "max_ulp_error" | "rel_l2_error" | "rel_max_error" | "max_abs_error"
        | "rel_l1_error" | "max_ulp_distance" => pair(s),
        _ => list(s),
    }
}
fn hex(v: &[f64]) -> Result<String> {
    let mut s = String::new();
    for (i, v) in v.iter().enumerate() {
        if i != 0 {
            s.push(',');
        }
        write!(s, "{:016x}", v.to_bits())?;
    }
    Ok(if s.is_empty() { "-".into() } else { s })
}
fn emit(
    w: &mut impl io::Write,
    ty: &str,
    f: &str,
    id: &str,
    a: &[f64],
    expected: &str,
) -> Result<()> {
    let index = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == f.as_bytes())
        .ok_or("function")?;
    let mut out = Vec::new();
    let function = u32::try_from(index)?;
    let result = if ty == "f32" {
        call::<f32>(function, a, &mut out)
    } else {
        call::<f64>(function, a, &mut out)
    };
    let (status, detail, token) = match result {
        Ok(()) => (0, "-".to_owned(), "-".to_owned()),
        Err(Fault::BadCall(r)) => return Err(format!("{id}: BadCall {f}: {r}").into()),
        Err(fault) => {
            let d = fault.detail();
            let name: String = d
                .field
                .iter()
                .take_while(|&&c| c != 0)
                .map(|c| char::from(c.to_ne_bytes()[0]))
                .collect();
            let token = match d.code & 255 {
                1 => format!("InvalidInput:{name}"),
                2 => "NoValue".into(),
                3 => format!("Format:{}", d.index),
                4 => "Io".into(),
                _ => return Err("status".into()),
            };
            (
                fault.status(),
                if name.is_empty() { "-".into() } else { name },
                token,
            )
        }
    };
    if token != expected && !(token == "-" && expected == "ok") {
        return Err(format!("{id} {f}: expected {expected}, got {token}").into());
    }
    writeln!(
        w,
        "R\t{ty}\t{index}\t{id}\t{}\t{}\t{status}\t{detail}",
        hex(a)?,
        hex(&out)?
    )?;
    Ok(())
}
fn rows(s: &str) -> impl Iterator<Item = (usize, &str)> {
    s.lines().enumerate().filter(|(_, s)| {
        !s.is_empty()
            && !s.starts_with('#')
            && !s.starts_with("function\t")
            && !s.starts_with("transform\t")
    })
}
fn main() -> Result<()> {
    let tables = [
        ("exact", include_str!("../../tests/fixtures/exact.tsv")),
        ("values", include_str!("../../tests/fixtures/values.tsv")),
        (
            "fractional_signed",
            include_str!("../../tests/data/fractional_signed.tsv"),
        ),
        ("growth", include_str!("../../tests/data/growth.tsv")),
        (
            "histogram_merge",
            include_str!("../../tests/data/histogram_merge.tsv"),
        ),
        ("repr_f32", include_str!("../../tests/data/repr_f32.tsv")),
        (
            "tolerance_min",
            include_str!("../../tests/data/tolerance_min.tsv"),
        ),
        ("vector_l1", include_str!("../../tests/data/vector_l1.tsv")),
    ];
    let mut w = io::BufWriter::new(io::stdout().lock());
    let mut total = 0;
    for (file, data) in tables {
        for (i, line) in rows(data) {
            let c: Vec<_> = line.split('\t').collect();
            let [f, ty, s, error, ..] = c.as_slice() else {
                return Err("columns".into());
            };
            let error = if file == "fractional_signed" {
                c.last().ok_or("expect")?
            } else {
                error
            };
            emit(
                &mut w,
                ty,
                f,
                &format!("{file}:{}", i + 1),
                &args(f, &unescape(s)?, error)?,
                error,
            )?;
            total += 1;
        }
    }
    for (i, line) in rows(include_str!("../../tests/fixtures/fft.tsv")) {
        let c: Vec<_> = line.split('\t').collect();
        let [_, _, _, _, input, oracle] = c.as_slice() else {
            return Err("fft columns".into());
        };
        let a = pair(&[*oracle, *input].join("|"))?;
        // Score the reference output against the input; this crate does not run transforms.
        let e = list(oracle)?;
        let g = list(input)?;
        let expected = if e.is_empty() {
            "InvalidInput:expected"
        } else if e.len() != g.len() {
            "InvalidInput:got"
        } else if e.iter().any(|v| !v.is_finite()) {
            "InvalidInput:expected"
        } else if g.iter().any(|v| !v.is_finite()) {
            "InvalidInput:got"
        } else {
            "-"
        };
        emit(
            &mut w,
            "f64",
            "max_abs_error",
            &format!("fft:{}", i + 1),
            &a,
            expected,
        )?;
        total += 1;
    }
    writeln!(w, "END {total}")?;
    w.flush()?;
    Ok(())
}
