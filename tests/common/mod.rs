//! The fixture reader, the decoders and the replay helpers, shared by every test file
//! (`mod common;`).
//!
//! [`replay_exact`] runs one function over its rows of `tests/fixtures/exact.tsv` (the result
//! is a text, compared exactly); [`replay_values`] runs one float function over its rows of
//! `tests/fixtures/values.tsv` (the result is a float, compared with the bound of the row).
//! The rules of the routes O and X are in the header of each fixture file. Each helper
//! collects every failed check and panics at the end with the text `failed rows` and the
//! list. `tests/replay_guard.rs` proves that the helpers reject wrong results.
//!
//! A function under test is given as a closure of the argument text of the row (`args`); the
//! decoders below read it in the layout of `PLAN.md`, section "Fixture layout". Examples:
//! `|s| { let a = common::floats::<f64>(s); Ok(ulp_distance(a[0], a[1]).map_or("none".into(), |d| d.to_string())) }`,
//! `|s| { let a = common::floats::<f32>(s); rel_error(a[0], a[1]) }`.
//!
//! Every item here is reachable from the replay helpers (they check the decoders on a fixed
//! probe first), so a test file that calls one of them uses them all (no dead code in any
//! test crate).

use core::fmt::{Debug, Write as _};
use std::fs;
use std::path::PathBuf;

use ricemath_verify::{Error, Float};

/// One data row of `exact.tsv`.
#[derive(Clone, Debug)]
pub(crate) struct ExactRow {
    /// The function name.
    pub(crate) function: String,
    /// `f64`, `f32` or `-`.
    pub(crate) ty: String,
    /// The argument text.
    pub(crate) args: String,
    /// `None`, or the expected error token.
    pub(crate) error: Option<String>,
    /// The expected value text (escaped texts are unescaped).
    pub(crate) value: String,
    /// Route X: the value of an independent package, where the row has one.
    pub(crate) x: Option<String>,
}

/// One data row of `values.tsv`.
#[derive(Clone, Debug)]
pub(crate) struct ValueRow {
    /// The function name.
    pub(crate) function: String,
    /// `f64` or `f32`.
    pub(crate) ty: String,
    /// The argument text.
    pub(crate) args: String,
    /// `None`, or the expected error token.
    pub(crate) error: Option<String>,
    /// Route O: the exact result rounded to `f64`.
    pub(crate) o: f64,
    /// The tolerance factor of the bound.
    pub(crate) k: f64,
    /// Route X, where the row has one.
    pub(crate) x: Option<f64>,
}

/// The counts of one replay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function and type.
    pub(crate) rows: usize,
    /// The rows that expect an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest route O error of a value row, in units of `eps * |o| + tiny` (0 for exact
    /// rows).
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// The path of a file of the repository (for `read_file` rows: the args are such paths).
pub(crate) fn repo_path(relative: &str) -> PathBuf {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.extend(relative.split('/'));
    p
}

/// Fails a fixture check before extracting its value. The default is unreachable after
/// a failed assertion, and keeps extraction free of a second panic path.
fn required<T: Default, E: Debug>(result: Result<T, E>, context: &str) -> T {
    assert!(result.is_ok(), "{context}: {:?}", result.as_ref().err());
    result.unwrap_or_default()
}

fn read(name: &str) -> String {
    let path = repo_path(&format!("tests/fixtures/{name}"));
    required(fs::read_to_string(&path), &path.display().to_string())
}

fn opt(field: &str) -> Option<String> {
    (field != "-").then(|| field.to_string())
}

fn num(field: &str) -> f64 {
    required(field.parse(), &format!("bad number {field:?}"))
}

/// Undoes the escapes of a fixture text: `\\`, `\t`, `\n`, `\r`.
pub(crate) fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let escape = chars.next();
            assert!(
                matches!(escape, Some('t' | 'n' | 'r' | '\\')),
                "bad escape {escape:?} in {s:?}"
            );
            match escape {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                _ => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Reads every data row of `exact.tsv` (the `#` lines are the header).
pub(crate) fn exact_rows() -> Vec<ExactRow> {
    let text = read("exact.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\ttype\targs\terror\tvalue\tx"),
        "exact.tsv: column line"
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [function, ty, args, error, value, x]: [&str; 6] =
                required(f.try_into(), &format!("exact.tsv: bad row {l:?}"));
            ExactRow {
                function: function.to_string(),
                ty: ty.to_string(),
                args: args.to_string(),
                error: opt(error),
                value: unescape(value),
                x: opt(x),
            }
        })
        .collect()
}

/// Reads every data row of `values.tsv`.
pub(crate) fn value_rows() -> Vec<ValueRow> {
    let text = read("values.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\ttype\targs\terror\to\tk\tx"),
        "values.tsv: column line"
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [function, ty, args, error, o, k, x]: [&str; 7] =
                required(f.try_into(), &format!("values.tsv: bad row {l:?}"));
            let value = error == "-";
            ValueRow {
                function: function.to_string(),
                ty: ty.to_string(),
                args: args.to_string(),
                error: opt(error),
                o: if value { num(o) } else { f64::NAN },
                k: if value { num(k) } else { f64::NAN },
                x: opt(x).map(|x| num(&x)),
            }
        })
        .collect()
}

/// The type name of the fixture rows of `T`: `f64` or `f32`.
pub(crate) fn type_name<T: Float>() -> &'static str {
    if T::BITS == 64 {
        "f64"
    } else {
        "f32"
    }
}

/// The fixture token of an error: `NoValue`, `InvalidInput:<name>`, `Format:<line>` or `Io`.
pub(crate) fn token(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        Error::Format { line, .. } => format!("Format:{line}"),
        Error::Io { .. } => "Io".to_string(),
        other => format!("{other:?}"),
    }
}

/// The value of a bit pattern token `0x...` of the type `T`.
pub(crate) fn float<T: Float>(token: &str) -> T {
    let hex = required(token.strip_prefix("0x").ok_or(token), "bad bits");
    assert_eq!(
        hex.len() * 4,
        T::BITS as usize,
        "bits {token:?} of {}",
        type_name::<T>()
    );
    T::from_bits_u64(required(u64::from_str_radix(hex, 16), token))
}

/// The values of a `,` list of bit patterns (`-`: the empty list).
pub(crate) fn floats<T: Float>(list: &str) -> Vec<T> {
    if list == "-" {
        return Vec::new();
    }
    list.split(',').map(float::<T>).collect()
}

/// The fixture text of a value: `0x` and 16 (f64) or 8 (f32) hex digits of its bit pattern.
pub(crate) fn hex<T: Float>(x: T) -> String {
    let mut s = String::from("0x");
    let width = (T::BITS / 4) as usize;
    required(write!(s, "{:0width$x}", x.to_bits_u64()), "write bits");
    s
}

/// A tolerance tier token: `absrel:<abs>:<rel>` or `ulps:<n>`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Tier<T> {
    /// `abs + rel * |expected|`.
    AbsRel(T, T),
    /// A bound in ULP.
    Ulps(u64),
}

/// The tier of a token.
pub(crate) fn tier<T: Float>(token: &str) -> Tier<T> {
    let parts: Vec<&str> = token.split(':').collect();
    assert!(
        matches!(parts.as_slice(), ["absrel", _, _] | ["ulps", _]),
        "bad tier {token:?}"
    );
    match parts.as_slice() {
        ["absrel", a, r] => Tier::AbsRel(float::<T>(a), float::<T>(r)),
        ["ulps", n] => Tier::Ulps(required(n.parse(), token)),
        _ => Tier::Ulps(0),
    }
}

/// The tiers of a `,` list of tier tokens.
pub(crate) fn tiers<T: Float>(list: &str) -> Vec<Tier<T>> {
    list.split(',').map(tier::<T>).collect()
}

/// An input axis: `linear` or `log10`, `lo`, `hi` (the text `<kind>,<lo>,<hi>`).
pub(crate) fn axis(text: &str) -> (bool, f64, f64) {
    let p: Vec<&str> = text.split(',').collect();
    let [kind, lo, hi]: [&str; 3] = required(p.try_into(), &format!("bad axis {text:?}"));
    assert!(matches!(kind, "linear" | "log10"), "bad axis kind {kind:?}");
    (kind == "log10", float::<f64>(lo), float::<f64>(hi))
}

/// One case of a score row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Case<T> {
    /// The case index.
    pub(crate) index: usize,
    /// The input value (the histogram axis).
    pub(crate) input: f64,
    /// The expected value.
    pub(crate) expected: T,
    /// The computed value.
    pub(crate) got: T,
}

/// The cases of a `,` list of `index:input:expected:got` tokens (`-`: none).
pub(crate) fn cases<T: Float>(list: &str) -> Vec<Case<T>> {
    if list == "-" {
        return Vec::new();
    }
    list.split(',')
        .map(|c| {
            let p: Vec<&str> = c.split(':').collect();
            let [index, input, expected, got]: [&str; 4] =
                required(p.try_into(), &format!("bad case {c:?}"));
            Case {
                index: required(index.parse(), c),
                input: float::<f64>(input),
                expected: float::<T>(expected),
                got: float::<T>(got),
            }
        })
        .collect()
}

/// The decoders on a fixed probe (so that every decoder is used by every test crate).
fn probe() {
    assert_eq!(unescape("a\\tb\\n\\\\\\r"), "a\tb\n\\\r");
    assert_eq!(
        float::<f64>("0x3ff0000000000000").to_bits_u64(),
        1.0_f64.to_bits()
    );
    assert_eq!(floats::<f32>("0x3f800000,0x80000000").len(), 2);
    assert!(matches!(floats::<f64>("-").as_slice(), []));
    assert_eq!(hex(1.0_f32), "0x3f800000");
    assert_eq!(tier::<f64>("ulps:4"), Tier::Ulps(4));
    let t = tiers::<f32>("absrel:0x00000000:0x3f800000,ulps:1");
    assert!(
        matches!(t.first(), Some(Tier::AbsRel(a, r)) if a.to_bits_u64() == 0 && r.to_bits_u64() == 0x3F80_0000)
    );
    assert_eq!(
        axis("log10,0x3ff0000000000000,0x4000000000000000"),
        (true, 1.0, 2.0)
    );
    let c = cases::<f64>("3:0x3ff0000000000000:0x0000000000000000:0x8000000000000000");
    let case = c.first();
    assert_eq!(case.map(|c| (c.index, c.input)), Some((3, 1.0)));
    assert_eq!(
        case.map(|c| (c.expected.to_bits_u64(), c.got.to_bits_u64() >> 63)),
        Some((0, 1))
    );
    assert!(matches!(cases::<f32>("-").as_slice(), []));
    assert!(repo_path("Cargo.toml").is_file());
    assert_eq!(token(&Error::NoValue { reason: "r" }), "NoValue");
    assert_eq!(type_name::<f32>(), "f32");
    let r = Report {
        rows: 1,
        error_rows: 0,
        x_rows: 0,
        worst: 0.0,
    };
    assert_eq!(r.counts(), (1, 0, 0));
    // Both replay helpers count as used in every test crate.
    let exact: fn(&str, &str, ExactFn) -> Report = replay_exact;
    let values: fn(&str, ValueFn) -> Report = replay_values;
    let values_in: fn(&str, &str, ValueFn) -> Report = replay_values_in;
    core::hint::black_box((exact, values, values_in));
}

/// The type of an exact closure, for the probe.
type ExactFn = fn(&str) -> Result<String, Error>;
/// The type of a float closure, for the probe.
type ValueFn = fn(&str) -> Result<f64, Error>;

/// Runs `f` over the rows of `exact.tsv` with this function name and type name (`f64`,
/// `f32` or `-`). A value row passes when the text equals the value (and the route X text,
/// where the row has one); an error row passes when the error token equals the expected one.
/// Panics with `failed rows` and the list when a row fails, and when no row matches.
pub(crate) fn replay_exact<F>(function: &str, ty: &str, f: F) -> Report
where
    F: Fn(&str) -> Result<String, Error>,
{
    probe();
    let mut report = Report {
        rows: 0,
        error_rows: 0,
        x_rows: 0,
        worst: 0.0,
    };
    let mut failed = Vec::new();
    for row in exact_rows()
        .into_iter()
        .filter(|r| r.function == function && r.ty == ty)
    {
        report.rows += 1;
        let got = f(&row.args);
        match (&row.error, got) {
            (Some(want), Err(e)) if token(&e) == *want => report.error_rows += 1,
            (None, Ok(text)) if text == row.value => {
                if let Some(x) = &row.x {
                    report.x_rows += 1;
                    if *x != text {
                        failed.push(format!("{}: route X {x} differs from {text}", row.args));
                    }
                }
            }
            (want, got) => failed.push(format!(
                "{} {} {}: want {:?} {:?}, got {got:?}",
                row.function, row.ty, row.args, want, row.value
            )),
        }
    }
    assert!(report.rows > 0, "no rows for {function} {ty}");
    assert!(
        failed.is_empty(),
        "failed rows of {function} {ty}: {}\n{}",
        failed.len(),
        failed.join("\n")
    );
    report
}

/// Runs `f` over the rows of `values.tsv` with this function name and the type of `T`. A value
/// row passes when `|y - o| <= k (eps |o| + tiny)` and, with route X, `|y - x| <= bound +
/// |x - o|`; an error row passes when the error token equals the expected one. Panics with
/// `failed rows` and the list when a row fails, and when no row matches.
pub(crate) fn replay_values<T, F>(function: &str, f: F) -> Report
where
    T: Float,
    F: Fn(&str) -> Result<T, Error>,
{
    replay_values_in::<T, F>(function, type_name::<T>(), f)
}

/// [`replay_values`] for a function whose result type `R` is not the type of the rows
/// (`ty`): the rows of `ulp_error` with type `f32` have an `f64` result.
pub(crate) fn replay_values_in<R, F>(function: &str, ty: &str, f: F) -> Report
where
    R: Float,
    F: Fn(&str) -> Result<R, Error>,
{
    probe();
    let eps = R::EPSILON.to_f64();
    let tiny = R::MIN_POSITIVE.to_f64();
    let mut report = Report {
        rows: 0,
        error_rows: 0,
        x_rows: 0,
        worst: 0.0,
    };
    let mut failed = Vec::new();
    for row in value_rows()
        .into_iter()
        .filter(|r| r.function == function && r.ty == ty)
    {
        report.rows += 1;
        match (&row.error, f(&row.args)) {
            (Some(want), Err(e)) if token(&e) == *want => report.error_rows += 1,
            (None, Ok(y)) => {
                let y = y.to_f64();
                let unit = eps * row.o.abs() + tiny;
                let bound = row.k * unit;
                let err = (y - row.o).abs();
                report.worst = report.worst.max(err / unit);
                if err.is_nan() || err > bound {
                    failed.push(format!(
                        "{} {} {}: y {y:e}, o {:e}, error {:.3} of the bound",
                        row.function,
                        row.ty,
                        row.args,
                        row.o,
                        err / bound
                    ));
                }
                if let Some(x) = row.x {
                    report.x_rows += 1;
                    if (y - x).abs() > bound + (x - row.o).abs() {
                        failed.push(format!("{}: route X {x:e}, y {y:e}", row.args));
                    }
                }
            }
            (want, got) => failed.push(format!(
                "{} {} {}: want {want:?}, got {got:?}",
                row.function, row.ty, row.args
            )),
        }
    }
    assert!(report.rows > 0, "no rows for {function} {ty}");
    assert!(
        failed.is_empty(),
        "failed rows of {function} {ty}: {}\n{}",
        failed.len(),
        failed.join("\n")
    );
    report
}
