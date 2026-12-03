//! Replays fixture rows through the exported C functions and the Rust core, then repeats them on four threads.
#![cfg(test)]
use ricemath_verify::{Error, Float, metric::Class};
use ricemath_verify_capi::*;

// Each file with the zero-based column that holds the error name.
const FILES: [(&str, &str, usize); 5] = [
    (
        "exact.tsv",
        include_str!("../../tests/fixtures/exact.tsv"),
        3,
    ),
    (
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        3,
    ),
    (
        "fractional_signed.tsv",
        include_str!("../../tests/data/fractional_signed.tsv"),
        7,
    ),
    (
        "vector_l1.tsv",
        include_str!("../../tests/data/vector_l1.tsv"),
        3,
    ),
    (
        "tolerance_min.tsv",
        include_str!("../../tests/data/tolerance_min.tsv"),
        3,
    ),
];

/// What a C call returns: the full code and the bits of every output.
#[derive(Clone, Debug, PartialEq)]
struct Obs {
    code: i32,
    bits: Vec<u64>,
}
/// An output object of a C function, with the value that a failing call must leave.
trait Out: Copy {
    fn bits(&self) -> Vec<u64>;
    fn sentinel() -> Self;
}
impl Out for f64 {
    fn bits(&self) -> Vec<u64> {
        vec![self.to_bits()]
    }
    fn sentinel() -> Self {
        42.0
    }
}
impl Out for f32 {
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
    fn sentinel() -> Self {
        42.0
    }
}
impl Out for i32 {
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.cast_unsigned())]
    }
    fn sentinel() -> Self {
        -7
    }
}
#[derive(Clone, Copy)]
struct Dist {
    value: u64,
    present: i32,
}
impl Out for Dist {
    fn bits(&self) -> Vec<u64> {
        vec![self.value, u64::from(self.present.cast_unsigned())]
    }
    fn sentinel() -> Self {
        Self {
            value: 99,
            present: -1,
        }
    }
}
impl Out for RmVerifyUlpMaximum {
    fn bits(&self) -> Vec<u64> {
        vec![self.value.to_bits(), self.index as u64]
    }
    fn sentinel() -> Self {
        Self {
            value: 42.0,
            index: 99,
        }
    }
}
impl Out for RmVerifyDistanceMaximum {
    fn bits(&self) -> Vec<u64> {
        vec![self.value, self.index as u64]
    }
    fn sentinel() -> Self {
        Self {
            value: 99,
            index: 98,
        }
    }
}
impl<T: Float> Out for RmVerifyAbsMaximum<T> {
    fn bits(&self) -> Vec<u64> {
        vec![self.value.to_bits_u64(), self.index as u64]
    }
    fn sentinel() -> Self {
        Self {
            value: T::from_f64(42.0),
            index: 99,
        }
    }
}

// Expected code from an explicit table: kind, then (position + 1) * 256 for a named argument.
// A core error that is not in this table is a failure of the test.
fn expected(params: &[&str], e: &Error) -> Option<(i32, &'static str)> {
    match e {
        Error::InvalidInput { name, .. } => {
            let at = i32::try_from(params.iter().position(|p| p == name)?).ok()?;
            Some(((at + 1) * 256 + 1, name))
        }
        Error::NoValue { .. } => Some((2, "")),
        _ => None,
    }
}
fn text(chars: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.cast_unsigned())
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}
fn judge<O: Out>(
    core: Result<O, Error>,
    params: &[&str],
    call: &dyn Fn(*mut O, *mut RmVerifyErrorDetail) -> i32,
    diffs: &mut Vec<String>,
    label: &str,
) -> Obs {
    let mut out = O::sentinel();
    let mut d = RmVerifyErrorDetail {
        code: 99,
        ..RmVerifyErrorDetail::default()
    };
    let code = call(&raw mut out, &raw mut d);
    let mut miss = |m: String| diffs.push(format!("{label}: {m}"));
    match &core {
        Ok(v) => {
            if code != 0 || d != RmVerifyErrorDetail::default() {
                miss(format!("core Ok, C code {code}"));
            } else if out.bits() != v.bits() {
                miss(format!("bits C {:x?} core {:x?}", out.bits(), v.bits()));
            }
        }
        Err(e) => match expected(params, e) {
            None => miss(format!("core error {e:?} is not in the code table")),
            Some((want, field)) => {
                if code != want || d.code != want {
                    miss(format!("code C {code} expected {want} for {e:?}"));
                }
                if text(&d.field) != field {
                    miss(format!(
                        "detail.field {:?} expected {field:?}",
                        text(&d.field)
                    ));
                }
                if out.bits() != O::sentinel().bits() {
                    miss("*out was written on failure".to_string());
                }
            }
        },
    }
    Obs {
        code,
        bits: out.bits(),
    }
}

trait Parse: Sized {
    fn parse(text: &str) -> Result<Self, Error>;
}
impl Parse for f64 {
    fn parse(text: &str) -> Result<Self, Error> {
        ricemath_verify::field::parse_f64(text)
    }
}
impl Parse for f32 {
    fn parse(text: &str) -> Result<Self, Error> {
        ricemath_verify::field::parse_f32(text)
    }
}
fn parse_core<T: Parse>(s: &str) -> Result<T, Error> {
    T::parse(s)
}
fn class_core<T: Float>(x: T) -> Result<i32, Error> {
    Ok(match ricemath_verify::class(x) {
        Class::Nan => 0,
        Class::NegInfinite => 1,
        Class::NegNormal => 2,
        Class::NegSubnormal => 3,
        Class::NegZero => 4,
        Class::PosZero => 5,
        Class::PosSubnormal => 6,
        Class::PosNormal => 7,
        Class::PosInfinite => 8,
        _ => -1,
    })
}
fn match_core<T: Float>(a: T, b: T) -> Result<i32, Error> {
    Ok(i32::from(ricemath_verify::class_match(a, b)))
}
fn dist_core<T: Float>(a: T, b: T) -> Result<Dist, Error> {
    let v = ricemath_verify::ulp_distance(a, b);
    Ok(Dist {
        value: v.unwrap_or(0),
        present: i32::from(v.is_some()),
    })
}
fn abs_max<T: Float>(a: &[T], b: &[T]) -> Result<RmVerifyAbsMaximum<T>, Error> {
    ricemath_verify::vector::max_abs_error(a, b)
        .map(|(value, index)| RmVerifyAbsMaximum { value, index })
}
fn dist_max<T: Float>(a: &[T], b: &[T]) -> Result<RmVerifyDistanceMaximum, Error> {
    ricemath_verify::vector::max_ulp_distance(a, b)
        .map(|(value, index)| RmVerifyDistanceMaximum { value, index })
}
fn ulp_max<T: Float>(a: &[f64], b: &[T]) -> Result<RmVerifyUlpMaximum, Error> {
    ricemath_verify::fractional::max_ulp_error(a, b).map(RmVerifyUlpMaximum::from)
}

fn dec<T: Float>(s: &str) -> T {
    T::from_bits_u64(u64::from_str_radix(s.strip_prefix("0x").unwrap(), 16).unwrap())
}
fn vecs<T: Float>(s: &str) -> Vec<T> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(dec).collect()
    }
}
fn unescape(s: &str) -> String {
    let (mut out, mut chars) = (String::new(), s.chars());
    while let Some(c) = chars.next() {
        out.push(match (c, if c == '\\' { chars.next() } else { None }) {
            ('\\', Some('n')) => '\n',
            ('\\', Some('t')) => '\t',
            ('\\', Some('r')) => '\r',
            ('\\', Some(o)) => o,
            _ => c,
        });
    }
    out
}

// Every input shape: the core call and the C call take the same parsed arguments.
// Each C call is unsafe: inputs are live locals, the output and detail are disjoint buffers of the call.
macro_rules! shape {
    (x, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let x = dec::<$t>($a);
        // SAFETY: valid scalar input; judge passes valid disjoint output and detail objects.
        judge($core(x), $p, &|o, d| unsafe { $c(x, o, d) }, $d, $l)
    }};
    (ab, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once(',').unwrap();
        let (a, b) = (dec::<$t>(a), dec::<$t>(b));
        // SAFETY: valid scalar inputs; judge passes valid disjoint output and detail objects.
        judge($core(a, b), $p, &|o, d| unsafe { $c(a, b, o, d) }, $d, $l)
    }};
    (og, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once(',').unwrap();
        let (a, b) = (dec::<f64>(a), dec::<$t>(b));
        // SAFETY: valid scalar inputs; judge passes valid disjoint output and detail objects.
        judge($core(a, b), $p, &|o, d| unsafe { $c(a, b, o, d) }, $d, $l)
    }};
    (text, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let s = unescape($a);
        let core: Result<$t, Error> = $core(&s);
        // SAFETY: the pointer and length describe the live string; outputs are valid and disjoint.
        judge(
            core,
            $p,
            &|o, d| unsafe { $c(s.as_ptr(), s.len(), o, d) },
            $d,
            $l,
        )
    }};
    (v1, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let v = vecs::<$t>($a);
        // SAFETY: the pointer and length describe the live vector; outputs are valid and disjoint.
        judge(
            $core(&v),
            $p,
            &|o, d| unsafe { $c(v.as_ptr(), v.len(), o, d) },
            $d,
            $l,
        )
    }};
    (vv, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once('|').unwrap();
        let (a, b) = (vecs::<$t>(a), vecs::<$t>(b));
        // SAFETY: pointers and lengths describe live vectors; outputs are valid and disjoint.
        judge(
            $core(&a, &b),
            $p,
            &|o, d| unsafe { $c(a.as_ptr(), a.len(), b.as_ptr(), b.len(), o, d) },
            $d,
            $l,
        )
    }};
    (ov, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once('|').unwrap();
        let (a, b) = (vecs::<f64>(a), vecs::<$t>(b));
        // SAFETY: pointers and lengths describe live vectors; outputs are valid and disjoint.
        judge(
            $core(&a, &b),
            $p,
            &|o, d| unsafe { $c(a.as_ptr(), a.len(), b.as_ptr(), b.len(), o, d) },
            $d,
            $l,
        )
    }};
    (dist, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once(',').unwrap();
        let (a, b) = (dec::<$t>(a), dec::<$t>(b));
        // SAFETY: valid inputs; both outputs are fields of the one valid object that judge owns.
        let call =
            |o: *mut Dist, d| unsafe { $c(a, b, &raw mut (*o).value, &raw mut (*o).present, d) };
        judge($core(a, b), $p, &call, $d, $l)
    }};
}

// One table: the core function and the C function of each float type are named once per row.
macro_rules! table {
    ($($name:literal: $shape:ident $core:path, $c64:path, $c32:path, $p:expr;)*) => {
        fn call64(name: &str, args: &str, label: &str, d: &mut Vec<String>) -> Option<Obs> {
            Some(match name { $($name => shape!($shape, f64, $core, $c64, $p, args, label, d),)* _ => return None })
        }
        fn call32(name: &str, args: &str, label: &str, d: &mut Vec<String>) -> Option<Obs> {
            Some(match name { $($name => shape!($shape, f32, $core, $c32, $p, args, label, d),)* _ => return None })
        }
    };
}
const XG: &[&str] = &["expected", "got"];
const VV: &[&str] = &["expected", "expected_len", "got", "got_len"];
const OG: &[&str] = &["oracle", "got"];
table! {
    "class": x class_core, rm_verify_class, rm_verify_class_f32, &["x"];
    "class_match": ab match_core, rm_verify_class_match, rm_verify_class_match_f32, XG;
    "abs_error": ab ricemath_verify::abs_error, rm_verify_abs_error, rm_verify_abs_error_f32, XG;
    "rel_error": ab ricemath_verify::rel_error, rm_verify_rel_error, rm_verify_rel_error_f32, XG;
    "ulp_distance": dist dist_core, rm_verify_ulp_distance, rm_verify_ulp_distance_f32, &["a", "b"];
    "ulp_size": x ricemath_verify::ulp_size, rm_verify_ulp_size, rm_verify_ulp_size_f32, &["x"];
    "parse": text parse_core, rm_verify_parse_f64, rm_verify_parse_f32, &["text", "len"];
    "ulp_error": og ricemath_verify::fractional::ulp_error, rm_verify_ulp_error, rm_verify_ulp_error_f32, OG;
    "signed_ulp_error": og ricemath_verify::fractional::signed_ulp_error, rm_verify_signed_ulp_error, rm_verify_signed_ulp_error_f32, OG;
    "max_ulp_error": ov ulp_max, rm_verify_max_ulp_error, rm_verify_max_ulp_error_f32, &["oracle", "oracle_len", "got", "got_len"];
    "l2_norm": v1 ricemath_verify::vector::l2_norm, rm_verify_l2_norm, rm_verify_l2_norm_f32, &["x", "len"];
    "l1_norm": v1 ricemath_verify::vector::l1_norm, rm_verify_l1_norm, rm_verify_l1_norm_f32, &["x", "len"];
    "rel_l2_error": vv ricemath_verify::vector::rel_l2_error, rm_verify_rel_l2_error, rm_verify_rel_l2_error_f32, VV;
    "rel_max_error": vv ricemath_verify::vector::rel_max_error, rm_verify_rel_max_error, rm_verify_rel_max_error_f32, VV;
    "rel_l1_error": vv ricemath_verify::vector::rel_l1_error, rm_verify_rel_l1_error, rm_verify_rel_l1_error_f32, VV;
    "max_abs_error": vv abs_max, rm_verify_max_abs_error, rm_verify_max_abs_error_f32, VV;
    "max_ulp_distance": vv dist_max, rm_verify_max_ulp_distance, rm_verify_max_ulp_distance_f32, VV;
    "min_abs": ab ricemath_verify::tolerance::min_abs, rm_verify_min_abs, rm_verify_min_abs_f32, XG;
    "min_rel": ab ricemath_verify::tolerance::min_rel, rm_verify_min_rel, rm_verify_min_rel_f32, XG;
}

#[derive(Clone, Copy)]
struct Row {
    label: &'static str,
    name: &'static str,
    ty: &'static str,
    args: &'static str,
}
fn replay(row: &Row, diffs: &mut Vec<String>) -> Option<Obs> {
    let name = if row.name.starts_with("parse_") {
        "parse"
    } else {
        row.name
    };
    let label = format!("{} {} {}", row.label, row.name, row.ty);
    match row.ty {
        "f64" => call64(name, row.args, &label, diffs),
        "f32" => call32(name, row.args, &label, diffs),
        _ => None,
    }
}
// Every row of every file; rows of other functions or without a float type are skipped.
fn rows() -> Vec<Row> {
    let mut all = Vec::new();
    for (file, body, _) in FILES {
        for (n, line) in body.lines().enumerate() {
            let cols: Vec<&'static str> = line.split('\t').collect();
            if let [name, ty, args, ..] = cols[..] {
                if !line.starts_with('#') {
                    let label = format!("{file}:{}", n + 1);
                    all.push(Row {
                        label: label.leak(),
                        name,
                        ty,
                        args,
                    });
                }
            }
        }
    }
    all
}

#[test]
fn rows_replay_through_c() {
    let (mut diffs, mut done, mut skipped) = (Vec::new(), 0_usize, 0_usize);
    for row in rows() {
        if replay(&row, &mut diffs).is_some() {
            done += 1
        } else {
            skipped += 1
        }
    }
    println!("replayed {done} rows, skipped {skipped} rows");
    assert!(done > 0);
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        diffs
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn threads_match_the_serial_run() {
    const NAMES: [&str; 4] = ["abs_error", "ulp_error", "l2_norm", "parse_f64"];
    let rows: Vec<Row> = rows()
        .into_iter()
        .filter(|r| NAMES.contains(&r.name) || (r.name == "parse_f32"))
        .collect();
    let mut diffs = Vec::new();
    let serial: Vec<Option<Obs>> = rows.iter().map(|r| replay(r, &mut diffs)).collect();
    assert!(diffs.is_empty(), "serial run: {diffs:?}");
    let n = rows.len();
    assert!(serial.iter().filter(|o| o.is_some()).count() > 100);
    let bad: Vec<String> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let (rows, serial) = (&rows, &serial);
                s.spawn(move || {
                    let mut bad = Vec::new();
                    for _ in 0..3 {
                        for k in 0..n {
                            let i = (t * n / 4 + k) % n;
                            let got = replay(&rows[i], &mut bad);
                            if got != serial[i] {
                                bad.push(format!(
                                    "thread {t}: {} differs from the serial run",
                                    rows[i].label
                                ));
                            }
                        }
                    }
                    bad
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert!(
        bad.is_empty(),
        "{} differences:\n{}",
        bad.len(),
        bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
    );
}
