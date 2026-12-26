//! Replays fixture rows through the exported C functions and the Rust core, then repeats them on four threads.
#![cfg(test)]
use ricemath_verify::{Error, Float, metric::Class};
use ricemath_verify_capi::*;

// The fixture files of the named functions.
#[rustfmt::skip]
const FILES: [(&str, &str); 6] = [
    ("repr_f32.tsv", include_str!("../../tests/data/repr_f32.tsv")),
    ("exact.tsv", include_str!("../../tests/fixtures/exact.tsv")),
    ("values.tsv", include_str!("../../tests/fixtures/values.tsv")),
    ("fractional_signed.tsv", include_str!("../../tests/data/fractional_signed.tsv")),
    ("vector_l1.tsv", include_str!("../../tests/data/vector_l1.tsv")),
    ("tolerance_min.tsv", include_str!("../../tests/data/tolerance_min.tsv")),
];

/// What a C call returns: the full code and the bits of every output.
#[derive(Clone, Debug, PartialEq)]
struct Obs {
    code: i32,
    bits: Vec<u64>,
}
/// An output object of a C function, with the value that a failing call must leave.
trait Out {
    fn bits(&self) -> Vec<u64>;
    fn sentinel() -> Self;
}
#[derive(Clone, Copy)]
struct Dist {
    value: u64,
    present: i32,
}
#[rustfmt::skip]
macro_rules! out {
    ($(@ $g:ident:)? $t:ty, $s:ident => $bits:expr, $sentinel:expr) => {
        impl$(<$g: Float>)? Out for $t {
            fn bits(&self) -> Vec<u64> { let $s = self; $bits }
            fn sentinel() -> Self { $sentinel }
        }
    };
}
out!(f64, s => vec![s.to_bits()], 42.0);
out!(f32, s => vec![u64::from(s.to_bits())], 42.0);
out!(usize, s => vec![u64::try_from(*s).unwrap()], 99);
out!(RmVerifyXBin, s => vec![u64::from(s.kind.cast_unsigned()), u64::try_from(s.index).unwrap()], Self { kind: -1, index: 99 });
out!(StringBytes, s => s.0.bytes().map(u64::from).collect(), Self(String::new()));
out!(ExpectBits, s => vec![u64::from(s.kind.cast_unsigned()), u64::try_from(s.line).unwrap()].into_iter().chain(s.name.bytes().map(u64::from)).collect(), Self { kind: -1, line: 99, name: String::new() });

out!(i32, s => vec![u64::from(s.cast_unsigned())], -7);
out!(Dist, s => vec![s.value, u64::from(s.present.cast_unsigned())], Dist { value: 99, present: -1 });
out!(RmVerifyUlpMaximum, s => vec![s.value.to_bits(), s.index as u64], Self { value: 42.0, index: 99 });
out!(RmVerifyDistanceMaximum, s => vec![s.value, s.index as u64], Self { value: 99, index: 98 });
out!(@ T: RmVerifyAbsMaximum<T>, s => vec![s.value.to_bits_u64(), s.index as u64], Self { value: T::from_f64(42.0), index: 99 });

#[derive(Clone)]
struct StringBytes(String);
#[derive(Clone)]
struct ExpectBits {
    kind: i32,
    line: usize,
    name: String,
}
fn expect_bits(e: RmVerifyExpect) -> ExpectBits {
    let name = if e.name.len == 0 {
        String::new()
    } else {
        // SAFETY: expectation names borrow the live input string.
        String::from_utf8_lossy(unsafe { core::slice::from_raw_parts(e.name.data, e.name.len) })
            .into_owned()
    };
    ExpectBits {
        kind: e.kind,
        line: e.line,
        name,
    }
}
unsafe extern "C" fn collect_repr(
    ctx: *mut core::ffi::c_void,
    bytes: *const u8,
    len: usize,
) -> i32 {
    // SAFETY: replay supplies a live String as context.
    let out = unsafe { &mut *ctx.cast::<String>() };
    // SAFETY: writer contract supplies len live bytes.
    out.push_str(core::str::from_utf8(unsafe { core::slice::from_raw_parts(bytes, len) }).unwrap());
    0
}
// Given every field/histogram fixture, when either alias runs, then outputs match the core.
#[rustfmt::skip]
fn field_histogram(row: &Row, single_alias: bool, label: &str, d: &mut Vec<String>) -> Option<Obs> {
    let a = unescape(row.args);
    let mut parts = a.split(',');
    Some(match row.name {
        "error_bin" => {
            let bins = parts.next().unwrap().parse().unwrap();
            let ulps = parts.next().unwrap().parse::<u64>().ok();
            judge(ricemath_verify::histogram::error_bin(bins, ulps), &["bins"], &|o, d| {
                // SAFETY: judge supplies valid disjoint outputs.
                unsafe { (if single_alias { rm_verify_error_bin_f32 } else { rm_verify_error_bin })(bins, ulps.unwrap_or(0), i32::from(ulps.is_some()), o, d) }
            }, d, label)
        }
        "x_bin" => {
            let kind = i32::from(parts.next().unwrap() == "log10");
            let lo = dec::<f64>(parts.next().unwrap()); let hi = dec::<f64>(parts.next().unwrap());
            let bins = parts.next().unwrap().parse().unwrap(); let x = dec::<f64>(parts.next().unwrap());
            let axis = RmVerifyAxis { kind, lo, hi };
            let core = if kind == 0 { ricemath_verify::histogram::Axis::Linear { lo, hi } } else { ricemath_verify::histogram::Axis::Log10 { lo, hi } };
            judge(ricemath_verify::histogram::x_bin(&core, bins, x).map(RmVerifyXBin::from), &["axis", "bins", "x"], &|o, d| {
                // SAFETY: axis and judge outputs are live and disjoint.
                unsafe { (if single_alias { rm_verify_x_bin_f32 } else { rm_verify_x_bin })(&raw const axis, bins, x, o, d) }
            }, d, label)
        }
        "parse_expect" => judge(ricemath_verify::field::parse_expect(&a).map(RmVerifyExpect::from).map(expect_bits), &["text"], &|o: *mut ExpectBits, d| {
            let mut result = RmVerifyExpect::from(ricemath_verify::field::Expect::Value);
            // SAFETY: text, result and detail are live and disjoint.
            let code = unsafe { (if single_alias { rm_verify_parse_expect_f32 } else { rm_verify_parse_expect })(a.as_ptr(), a.len(), &raw mut result, d) };
            if code == 0 {
                // SAFETY: judge supplies a valid output object.
                unsafe { o.write(expect_bits(result)); }
            } code
        }, d, label),
        "list" => {
            let (sep, text) = a.split_once('|').unwrap(); let sep = sep.chars().next().unwrap();
            let reference = ricemath_verify::field::list(text, sep).map(|items| StringBytes(items.collect::<Vec<_>>().join("|")));
            judge(reference, &["text", "len", "separator"], &|o: *mut StringBytes, d| {
                let mut items = vec![RmVerifyText::from(""); text.len() + 1]; let mut count = 99;
                // SAFETY: all buffers are live, valid and disjoint.
                let code = unsafe { (if single_alias { rm_verify_list_f32 } else { rm_verify_list })(text.as_ptr(), text.len(), u32::from(sep), items.as_mut_ptr(), items.len(), &raw mut count, d) };
                if code == 0 {
                    let texts: Vec<_> = items.iter().take(count).map(|item| {
                        // SAFETY: returned slices borrow the live input text.
                        core::str::from_utf8(unsafe { core::slice::from_raw_parts(item.data, item.len) }).unwrap()
                    }).collect();
                    // SAFETY: judge supplies a valid output object.
                    unsafe { o.write(StringBytes(texts.join("|"))); }
                } code
            }, d, label)
        }
        "write_repr_f64" | "write_repr_f32" => {
            let mut reference = String::new();
            let single = row.name == "write_repr_f32";
            if single { ricemath_verify::field::write_repr_f32(&mut reference, dec::<f32>(&a)).unwrap(); }
            else { ricemath_verify::field::write_repr_f64(&mut reference, dec::<f64>(&a)).unwrap(); }
            judge(Ok(StringBytes(reference)), &[], &|o: *mut StringBytes, d| {
                let mut count = 99; let mut output = String::new();
                // SAFETY: callback context and outputs are valid disjoint locals.
                let code = if single {
                    // SAFETY: callback context and outputs are valid disjoint locals.
                    unsafe { rm_verify_write_repr_f32(Some(collect_repr), (&raw mut output).cast(), dec::<f32>(&a), &raw mut count, d) } }
                    else {
                    // SAFETY: callback context and outputs are valid disjoint locals.
                    unsafe { rm_verify_write_repr_f64(Some(collect_repr), (&raw mut output).cast(), dec::<f64>(&a), &raw mut count, d) } };
                assert_eq!(count, output.len());
                // SAFETY: judge supplies a valid output object.
                unsafe { o.write(StringBytes(output)); } code
            }, d, label)
        }
        _ => return None,
    })
}
// Expected code from an explicit table: kind, then (position + 1) * 256 for a named argument.
// A core error that is not in this table is a failure of the test.
fn expected(params: &[&str], e: &Error) -> Option<(i32, &'static str)> {
    match e {
        Error::InvalidInput { name, .. } => {
            let at = i32::try_from(
                params
                    .iter()
                    .position(|p| p == name || (*p == "axis" && ["lo", "hi"].contains(name)))?,
            )
            .ok()?;
            Some(((at + 1) * 256 + 1, name))
        }
        Error::NoValue { .. } => Some((2, "")),
        _ => None,
    }
}
fn text(chars: &[core::ffi::c_char]) -> String {
    let b: Vec<u8> = chars
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8_lossy(&b).into_owned()
}
/// A core result: a plain value is a success.
trait Reference<O> {
    fn result(self) -> Result<O, Error>;
}
impl<O> Reference<O> for Result<O, Error> {
    fn result(self) -> Result<O, Error> {
        self
    }
}
impl Reference<i32> for i32 {
    fn result(self) -> Result<i32, Error> {
        Ok(self)
    }
}
impl Reference<Dist> for Dist {
    fn result(self) -> Result<Dist, Error> {
        Ok(self)
    }
}
fn judge<O: Out>(
    reference: impl Reference<O>,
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
    match &reference.result() {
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
                let got = text(&d.field);
                if got != field {
                    miss(format!("detail.field {got:?} expected {field:?}"));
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
#[rustfmt::skip]
impl Parse for f64 { fn parse(text: &str) -> Result<Self, Error> { ricemath_verify::field::parse_f64(text) } }
#[rustfmt::skip]
impl Parse for f32 { fn parse(text: &str) -> Result<Self, Error> { ricemath_verify::field::parse_f32(text) } }
fn parse_core<T: Parse>(s: &str) -> Result<T, Error> {
    T::parse(s)
}
fn class_core<T: Float>(x: T) -> i32 {
    match ricemath_verify::class(x) {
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
    }
}
fn match_core<T: Float>(a: T, b: T) -> i32 {
    i32::from(ricemath_verify::class_match(a, b))
}
#[rustfmt::skip]
fn dist_core<T: Float>(a: T, b: T) -> Dist {
    let v = ricemath_verify::ulp_distance(a, b);
    Dist { value: v.unwrap_or(0), present: i32::from(v.is_some()) }
}
#[rustfmt::skip]
fn abs_max<T: Float>(a: &[T], b: &[T]) -> Result<RmVerifyAbsMaximum<T>, Error> {
    ricemath_verify::vector::max_abs_error(a, b).map(|(value, index)| RmVerifyAbsMaximum { value, index })
}
#[rustfmt::skip]
fn dist_max<T: Float>(a: &[T], b: &[T]) -> Result<RmVerifyDistanceMaximum, Error> {
    ricemath_verify::vector::max_ulp_distance(a, b).map(|(value, index)| RmVerifyDistanceMaximum { value, index })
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
#[rustfmt::skip]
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
        let call = |o, d| {
            // SAFETY: the pointer and length describe the live string; outputs are valid and disjoint.
            unsafe { $c(s.as_ptr(), s.len(), o, d) }
        };
        judge(core, $p, &call, $d, $l)
    }};
    (v1, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let v = vecs::<$t>($a);
        let call = |o, d| {
            // SAFETY: the pointer and length describe the live vector; outputs are valid and disjoint.
            unsafe { $c(v.as_ptr(), v.len(), o, d) }
        };
        judge($core(&v), $p, &call, $d, $l)
    }};
    (vv, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once('|').unwrap();
        let (a, b) = (vecs::<$t>(a), vecs::<$t>(b));
        let call = |o, d| {
            // SAFETY: pointers and lengths describe live vectors; outputs are valid and disjoint.
            unsafe { $c(a.as_ptr(), a.len(), b.as_ptr(), b.len(), o, d) }
        };
        judge($core(&a, &b), $p, &call, $d, $l)
    }};
    (ov, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once('|').unwrap();
        let (a, b) = (vecs::<f64>(a), vecs::<$t>(b));
        let call = |o, d| {
            // SAFETY: pointers and lengths describe live vectors; outputs are valid and disjoint.
            unsafe { $c(a.as_ptr(), a.len(), b.as_ptr(), b.len(), o, d) }
        };
        judge($core(&a, &b), $p, &call, $d, $l)
    }};
    (dist, $t:ty, $core:path, $c:path, $p:expr, $a:expr, $l:expr, $d:expr) => {{
        let (a, b) = $a.split_once(',').unwrap();
        let (a, b) = (dec::<$t>(a), dec::<$t>(b));
        let call = |o: *mut Dist, d| {
            // SAFETY: valid inputs; both outputs are fields of the one valid object that judge owns.
            unsafe { $c(a, b, &raw mut (*o).value, &raw mut (*o).present, d) }
        };
        judge($core(a, b), $p, &call, $d, $l)
    }};
}

// One table: the core function and the C function of each float type are named once per row.
#[rustfmt::skip]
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
    let label = format!("{} {} {}", row.label, row.name, row.ty);
    if let Some(result) = field_histogram(row, false, &label, diffs) {
        assert_eq!(
            Some(result.clone()),
            field_histogram(row, true, &label, diffs)
        );
        return Some(result);
    }
    let name = row
        .name
        .strip_prefix("parse_")
        .map_or(row.name, |_| "parse");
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
    for (file, body) in FILES {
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
            done += 1;
        } else {
            skipped += 1;
        }
    }
    println!("replayed {done} rows, skipped {skipped} rows");
    assert!(done > 0);
    report(&diffs);
}
// Fails at the end, with at most 20 lines.
fn report(diffs: &[String]) {
    let lines: Vec<&str> = diffs.iter().take(20).map(String::as_str).collect();
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        lines.join("\n")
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
    report(&diffs);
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
    report(&bad);
}
