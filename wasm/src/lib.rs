//! WebAssembly module with a plain C ABI for the ricemath accuracy scoring core.
//!
//! The host writes the argument list (f64 slots) into the module memory, calls one numbered
//! function and reads the result list (f64 slots). The module has no import.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_verify::histogram::{Axis, Histogram, XBin};
use ricemath_verify::{
    Class, Error, Float, field, fractional, histogram, metric, report, score, table, tolerance,
    ulp, vector,
};
use ricemath_verify::{score::Score, tolerance::Tolerance};
use ricemath_verify_capi::{RmVerifyErrorDetail, fault_of};

/// The status of a call with a wrong argument count, an unknown number or a list that is too long.
pub const RM_VERIFY_WASM_BAD_CALL: i32 = 100;
/// The longest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;

/// The function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 36] = [
    c"class",
    c"class_match",
    c"abs_error",
    c"rel_error",
    c"ulp_distance",
    c"ulp_size",
    c"parse_f64",
    c"ulp_error",
    c"signed_ulp_error",
    c"max_ulp_error",
    c"parse_table",
    c"read_file",
    c"check",
    c"first_passing",
    c"min_abs",
    c"min_rel",
    c"growth_fit",
    c"write_summary",
    c"write_markdown",
    c"l2_norm",
    c"l1_norm",
    c"rel_l2_error",
    c"rel_max_error",
    c"max_abs_error",
    c"rel_l1_error",
    c"max_ulp_distance",
    c"list",
    c"parse_expect",
    c"parse_f32",
    c"write_repr_f64",
    c"error_bin",
    c"x_bin",
    c"write_repr_f32",
    c"merge_histograms",
    c"histogram_total",
    c"error_quantile",
];

// The argument names of each function, in order; they place a core error in the C code.
const PARAMS: [&str; 36] = [
    "x",
    "expected,got",
    "expected,got",
    "expected,got",
    "a,b",
    "x",
    "text",
    "oracle,got",
    "oracle,got",
    "oracle,got",
    "text",
    "path",
    "tolerance,expected,got",
    "tiers,expected,got",
    "expected,got",
    "expected,got",
    "sizes,errors",
    "score",
    "title,score",
    "x",
    "x",
    "expected,got",
    "expected,got",
    "expected,got",
    "expected,got",
    "expected,got",
    "text,separator",
    "text",
    "text",
    "x",
    "bins,ulps",
    "axis,bins,x",
    "x",
    "into,from",
    "h",
    "h,num,den",
];

/// A failed call.
#[derive(Debug)]
pub enum Fault {
    /// A wrong argument count, an unknown function number or a list that is too long.
    BadCall(&'static str),
    /// An error of the core, with the C library code and detail.
    Core(ricemath_verify_capi::Fault),
}

impl Fault {
    /// The status: the C code of a core error, or 100.
    #[must_use]
    pub fn status(&self) -> i32 {
        self.detail().code
    }

    /// The detail record of the C library.
    #[must_use]
    pub fn detail(&self) -> RmVerifyErrorDetail {
        match self {
            Self::Core(fault) => fault.detail(),
            Self::BadCall(reason) => {
                let mut d = RmVerifyErrorDetail {
                    code: RM_VERIFY_WASM_BAD_CALL,
                    ..RmVerifyErrorDetail::default()
                };
                for (dest, byte) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
                    *dest = c_char::from_ne_bytes([byte]);
                }
                d
            }
        }
    }
}

const SHORT: Fault = Fault::BadCall("wrong argument count");

fn core_fault(e: &Error, function: usize) -> Fault {
    let names: Vec<[&str; 1]> = PARAMS
        .get(function)
        .map_or_else(Vec::new, |p| p.split(',').map(|n| [n]).collect());
    let params: Vec<&[&str]> = names.iter().map(<[&str; 1]>::as_slice).collect();
    Fault::Core(fault_of(e, &params))
}

fn num(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::NAN, f64::from)
}

// A count in a slot: a whole number of at most 2^53.
fn count_of(v: f64) -> Result<usize, Fault> {
    format!("{v}")
        .parse::<usize>()
        .ok()
        .filter(|&n| u64::try_from(n).is_ok_and(|n| n <= 1_u64 << 53))
        .ok_or(Fault::BadCall("not a count"))
}

struct Args<'a>(&'a [f64]);

impl<'a> Args<'a> {
    fn one(&mut self) -> Result<f64, Fault> {
        let (&head, tail) = self.0.split_first().ok_or(SHORT)?;
        self.0 = tail;
        Ok(head)
    }
    fn float<T: Float>(&mut self) -> Result<T, Fault> {
        Ok(T::from_f64(self.one()?))
    }
    fn count(&mut self) -> Result<usize, Fault> {
        count_of(self.one()?)
    }
    fn bits(&mut self) -> Result<u64, Fault> {
        Ok(self.one()?.to_bits())
    }
    fn rest(&mut self) -> &'a [f64] {
        core::mem::take(&mut self.0)
    }
    fn take(&mut self, n: usize) -> Result<&'a [f64], Fault> {
        let (head, tail) = self.0.split_at_checked(n).ok_or(SHORT)?;
        self.0 = tail;
        Ok(head)
    }
    fn done(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(SHORT)
        }
    }
    // Two slices: a length prefix for the first, the rest of the list for the second.
    fn pair(&mut self) -> Result<(&'a [f64], &'a [f64]), Fault> {
        let n = self.count()?;
        let first = self.take(n)?;
        Ok((first, self.rest()))
    }
    fn text(&mut self) -> Result<String, Fault> {
        let bytes = self
            .rest()
            .iter()
            .map(|&v| count_of(v).and_then(|n| u8::try_from(n).map_err(|_| SHORT)));
        let bytes = bytes.collect::<Result<Vec<u8>, Fault>>()?;
        String::from_utf8(bytes).map_err(|_| Fault::BadCall("text is not UTF-8"))
    }
    fn tier<T: Float>(&mut self) -> Result<Tolerance<T>, Fault> {
        let (kind, abs, rel, ulps) = (self.count()?, self.float()?, self.float()?, self.bits()?);
        match kind {
            0 => Ok(Tolerance::AbsRel { abs, rel }),
            1 => Ok(Tolerance::Ulps(ulps)),
            _ => Err(Fault::BadCall("unknown tolerance kind")),
        }
    }
    fn axis(&mut self) -> Result<Axis, Fault> {
        let (kind, lo, hi) = (self.count()?, self.one()?, self.one()?);
        match kind {
            0 => Ok(Axis::Linear { lo, hi }),
            1 => Ok(Axis::Log10 { lo, hi }),
            _ => Err(Fault::BadCall("unknown axis kind")),
        }
    }
    // A histogram: the axis, the sample count, then per sample x, ULP bits and a present flag.
    fn histogram(&mut self, function: usize) -> Result<Histogram<4, 8>, Fault> {
        let mut h = Histogram::new(self.axis()?).map_err(|e| core_fault(&e, function))?;
        for _ in 0..self.count()? {
            let (x, ulps, present) = (self.one()?, self.bits()?, self.count()?);
            h.add(x, (present != 0).then_some(ulps));
        }
        Ok(h)
    }
    // A score: three tiers, the axis, then cases of index, input, expected and got.
    fn score<T: Float>(&mut self, function: usize) -> Result<Score<T, 3, 4, 8>, Fault> {
        let tiers = [self.tier()?, self.tier()?, self.tier()?];
        let axis = self.axis()?;
        let h = Histogram::new(axis).map_err(|e| core_fault(&e, function))?;
        let mut s = Score::new(tiers, h).map_err(|e| core_fault(&e, function))?;
        while !self.0.is_empty() {
            s.add(self.count()?, self.one()?, self.float()?, self.float()?);
        }
        Ok(s)
    }
}

fn floats<T: Float>(s: &[f64]) -> Vec<T> {
    s.iter().map(|&v| T::from_f64(v)).collect()
}

fn text_out(out: &mut Vec<f64>, s: &str) {
    out.extend(s.bytes().map(f64::from));
}

fn class_code(c: Class) -> Result<f64, Fault> {
    Ok(match c {
        Class::Nan => 0.0,
        Class::NegInfinite => 1.0,
        Class::NegNormal => 2.0,
        Class::NegSubnormal => 3.0,
        Class::NegZero => 4.0,
        Class::PosZero => 5.0,
        Class::PosSubnormal => 6.0,
        Class::PosNormal => 7.0,
        Class::PosInfinite => 8.0,
        _ => return Err(Fault::BadCall("unknown class")),
    })
}

fn dispatch<T: Float>(f: usize, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut a = Args(args);
    let ce = |e: Error| core_fault(&e, f);
    match f {
        0 => {
            let x = a.float::<T>()?;
            a.done()?;
            out.push(class_code(metric::class(x))?);
        }
        1 | 2 | 3 | 14 | 15 => {
            let (e, g) = (a.float::<T>()?, a.float::<T>()?);
            a.done()?;
            match f {
                1 => out.push(f64::from(u8::from(metric::class_match(e, g)))),
                2 => out.push(metric::abs_error(e, g).map_err(ce)?.to_f64()),
                3 => out.push(metric::rel_error(e, g).map_err(ce)?.to_f64()),
                14 => out.push(tolerance::min_abs(e, g).map_err(ce)?.to_f64()),
                _ => out.push(tolerance::min_rel(e, g).map_err(ce)?.to_f64()),
            }
        }
        4 => {
            let (x, y) = (a.float::<T>()?, a.float::<T>()?);
            a.done()?;
            let d = ulp::ulp_distance(x, y);
            out.extend([
                f64::from_bits(d.unwrap_or(0)),
                f64::from(u8::from(d.is_some())),
            ]);
        }
        5 => {
            let x = a.float::<T>()?;
            a.done()?;
            out.push(ulp::ulp_size(x).map_err(ce)?.to_f64());
        }
        6 => out.push(field::parse_f64(&a.text()?).map_err(ce)?),
        28 => out.push(f64::from(field::parse_f32(&a.text()?).map_err(ce)?)),
        7 | 8 => {
            let (oracle, got) = (a.one()?, a.float::<T>()?);
            a.done()?;
            let r = if f == 7 {
                fractional::ulp_error(oracle, got)
            } else {
                fractional::signed_ulp_error(oracle, got)
            };
            out.push(r.map_err(ce)?);
        }
        9 => {
            let (oracle, got) = a.pair()?;
            let (v, i) = fractional::max_ulp_error(oracle, &floats::<T>(got)).map_err(ce)?;
            out.extend([v, num(i)]);
        }
        _ => return part_text::<T>(f, a, out),
    }
    Ok(())
}

fn part_text<T: Float>(f: usize, mut a: Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let ce = |e: Error| core_fault(&e, f);
    match f {
        10 => {
            let text = a.text()?;
            let t = table::parse_table(&text).map_err(ce)?;
            out.extend([
                num(t.column_count()),
                num(t.header_lines()),
                num(t.record_count()),
            ]);
        }
        11 => text_out(
            out,
            &table::read_file(std::path::Path::new(&a.text()?)).map_err(ce)?,
        ),
        12 => {
            let tier = a.tier::<T>()?;
            let (e, g) = (a.float::<T>()?, a.float::<T>()?);
            a.done()?;
            out.push(f64::from(u8::from(
                tolerance::check(&tier, e, g).map_err(ce)?,
            )));
        }
        13 => {
            let (e, g) = (a.float::<T>()?, a.float::<T>()?);
            let mut tiers = Vec::new();
            while !a.0.is_empty() {
                tiers.push(a.tier::<T>()?);
            }
            let r = tolerance::first_passing(&tiers, e, g).map_err(ce)?;
            out.extend([r.map_or(0.0, num), f64::from(u8::from(r.is_some()))]);
        }
        _ => return part_list::<T>(f, a, out),
    }
    Ok(())
}

fn part_list<T: Float>(f: usize, mut a: Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let ce = |e: Error| core_fault(&e, f);
    match f {
        16 => {
            let (sizes, errors) = a.pair()?;
            let (k, b) =
                score::growth_fit(&floats::<T>(sizes), &floats::<T>(errors)).map_err(ce)?;
            out.extend([k.to_f64(), b.to_f64()]);
        }
        17 | 18 => {
            let title = if f == 18 {
                let n = a.count()?;
                a.take(n)?
            } else {
                &[]
            };
            let title = Args(title).text()?;
            let s = a.score::<T>(f)?;
            let mut w = String::new();
            let r = if f == 17 {
                score::write_summary(&mut w, &s)
            } else {
                report::write_markdown(&mut w, &title, &s)
            };
            r.map_err(|_| Fault::BadCall("write failed"))?;
            text_out(out, &w);
        }
        19 | 20 => {
            let x = floats::<T>(a.rest());
            let r = if f == 19 {
                vector::l2_norm(&x)
            } else {
                vector::l1_norm(&x)
            };
            out.push(r.map_err(ce)?.to_f64());
        }
        21 | 22 | 24 => {
            let (e, g) = a.pair()?;
            let (e, g) = (floats::<T>(e), floats::<T>(g));
            let r = match f {
                21 => vector::rel_l2_error(&e, &g),
                22 => vector::rel_max_error(&e, &g),
                _ => vector::rel_l1_error(&e, &g),
            };
            out.push(r.map_err(ce)?.to_f64());
        }
        23 => {
            let (e, g) = a.pair()?;
            let (v, i) = vector::max_abs_error(&floats::<T>(e), &floats::<T>(g)).map_err(ce)?;
            out.extend([v.to_f64(), num(i)]);
        }
        25 => {
            let (e, g) = a.pair()?;
            let (v, i) = vector::max_ulp_distance(&floats::<T>(e), &floats::<T>(g)).map_err(ce)?;
            out.extend([f64::from_bits(v), num(i)]);
        }
        _ => return part_core(f, a, out),
    }
    Ok(())
}

fn part_core(f: usize, mut a: Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let ce = |e: Error| core_fault(&e, f);
    match f {
        26 => {
            let separator = u32::try_from(a.count()?)
                .ok()
                .and_then(char::from_u32)
                .ok_or(SHORT)?;
            for item in field::list(&a.text()?, separator).map_err(ce)? {
                out.push(num(item.len()));
                text_out(out, item);
            }
        }
        27 => match field::parse_expect(&a.text()?).map_err(ce)? {
            field::Expect::Value => out.push(0.0),
            field::Expect::NoValue => out.push(1.0),
            field::Expect::InvalidInput(name) => {
                out.push(2.0);
                text_out(out, name);
            }
            field::Expect::Format(line) => out.extend([3.0, num(line)]),
            field::Expect::Io => out.push(4.0),
        },
        29 | 32 => {
            let x = a.one()?;
            a.done()?;
            let mut w = String::new();
            let r = if f == 29 {
                field::write_repr_f64(&mut w, x)
            } else {
                field::write_repr_f32(&mut w, f32::from_f64(x))
            };
            r.map_err(|_| Fault::BadCall("write failed"))?;
            text_out(out, &w);
        }
        30 => {
            let (bins, ulps, present) = (a.count()?, a.bits()?, a.count()?);
            a.done()?;
            out.push(num(histogram::error_bin(
                bins,
                (present != 0).then_some(ulps),
            )
            .map_err(ce)?));
        }
        31 => {
            let axis = a.axis()?;
            let (bins, x) = (a.count()?, a.one()?);
            a.done()?;
            out.extend(match histogram::x_bin(&axis, bins, x).map_err(ce)? {
                XBin::Bin(i) => [0.0, num(i)],
                XBin::Under => [1.0, 0.0],
                XBin::Over => [2.0, 0.0],
                XBin::Nan => [3.0, 0.0],
            });
        }
        33 => {
            let mut into = a.histogram(f)?;
            let from = a.histogram(f)?;
            a.done()?;
            histogram::merge_histograms(&mut into, &from).map_err(ce)?;
            for i in 0..4 {
                out.extend((0..8).map(|j| f64::from_bits(into.cell(i, j))));
            }
        }
        34 => {
            let h = a.histogram(f)?;
            a.done()?;
            out.push(f64::from_bits(histogram::histogram_total(&h)));
        }
        35 => {
            let (num_, den) = (a.bits()?, a.bits()?);
            let h = a.histogram(f)?;
            a.done()?;
            let r = histogram::error_quantile(&h, num_, den).map_err(ce)?;
            out.extend([r.map_or(0.0, num), f64::from(u8::from(r.is_some()))]);
        }
        _ => return Err(Fault::BadCall("unknown function")),
    }
    Ok(())
}

/// Calls the function with this number on an argument list; `T` is the float type of the call.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above 16777216 values;
/// [`Fault::Core`] for a core error. The result list is empty after an error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let result = if args.len() > MAX_VALUES {
        Err(Fault::BadCall("list too long"))
    } else {
        usize::try_from(function)
            .map_err(|_| SHORT)
            .and_then(|f| dispatch::<T>(f, args, out))
    };
    if result.is_err() {
        out.clear();
    }
    result
}

#[derive(Default)]
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmVerifyErrorDetail,
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State {
            args,
            result,
            detail,
        } = &mut *s;
        let status = match call::<T>(function, args, result) {
            Ok(()) => RmVerifyErrorDetail::default(),
            Err(fault) => fault.detail(),
        };
        *detail = status;
        status.code
    })
}

/// Sizes the argument list to `count` values and returns its address (0 above the limit).
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        match usize::try_from(count) {
            Ok(n) if n <= MAX_VALUES => {
                s.args.clear();
                s.args.resize(n, 0.0);
                address(s.args.as_ptr())
            }
            _ => 0,
        }
    })
}

/// Calls a function with the f64 form; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Calls a function with the f32 form (each float argument is rounded to f32); returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// The address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_result_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().result.as_ptr()))
}

/// The length of the result list, in values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0))
}

/// The address of the detail record (`RmVerifyErrorDetail`) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_error_ptr() -> u32 {
    STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail)))
}

/// The number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// The address of the terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|f| FUNCTION_NAMES.get(f))
        .map_or(0, |name| address(name.as_ptr()))
}

/// The address of the terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_status_name(status: i32) -> u32 {
    if status == RM_VERIFY_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(ricemath_verify_capi::rm_verify_error_kind_name(status))
    }
}

/// The address of the terminated version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_verify_wasm_version() -> u32 {
    address(ricemath_verify_capi::rm_verify_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_call<T: Float>(f: u32, args: &[f64]) -> (i32, Vec<f64>) {
        let mut out = Vec::new();
        let status = call::<T>(f, args, &mut out).err().map_or(0, |e| e.status());
        (status, out)
    }
    fn same(got: &[f64], want: &[f64]) -> bool {
        got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| g.to_bits() == w.to_bits())
    }
    fn bytes(s: &str) -> Vec<f64> {
        s.bytes().map(f64::from).collect()
    }
    fn cat(parts: &[&[f64]]) -> Vec<f64> {
        parts.concat()
    }
    fn ok<T: Float>(f: u32, args: &[f64], want: &[f64]) -> bool {
        let (status, got) = run_call::<T>(f, args);
        status == 0 && same(&got, want)
    }
    fn lists<T: Float>() -> bool {
        let (x, y) = (T::from_f64(1.5), T::from_f64(1.75));
        let (xs, ys) = ([x.to_f64(), 2.0, 3.0], [y.to_f64(), 2.5, 3.0]);
        let both = cat(&[&[3.0], &xs, &ys]);
        let tier = [0.0, 0.5, 0.25, 0.0];
        let tiers = cat(&[&tier, &[1.0, 0.0, 0.0, f64::from_bits(2)], &tier]);
        let xf = [x.to_f64(), y.to_f64()];
        let (ex, gx): (Vec<T>, Vec<T>) = (floats(&xs), floats(&ys));
        let one = |r: Result<T, Error>| [r.map_or(f64::NAN, Float::to_f64)];
        ok::<T>(19, &cat(&[&xs]), &one(vector::l2_norm(&ex)))
            && ok::<T>(20, &cat(&[&xs]), &one(vector::l1_norm(&ex)))
            && ok::<T>(21, &both, &one(vector::rel_l2_error(&ex, &gx)))
            && ok::<T>(22, &both, &one(vector::rel_max_error(&ex, &gx)))
            && ok::<T>(24, &both, &one(vector::rel_l1_error(&ex, &gx)))
            && vector::max_abs_error(&ex, &gx)
                .is_ok_and(|(v, i)| ok::<T>(23, &both, &[v.to_f64(), num(i)]))
            && vector::max_ulp_distance(&ex, &gx)
                .is_ok_and(|(v, i)| ok::<T>(25, &both, &[f64::from_bits(v), num(i)]))
            && fractional::max_ulp_error(&xs, &gx)
                .is_ok_and(|(v, i)| ok::<T>(9, &both, &[v, num(i)]))
            && score::growth_fit(&[x, y], &[y, x]).is_ok_and(|(k, b)| {
                ok::<T>(
                    16,
                    &cat(&[&[2.0], &xf, &[y.to_f64(), x.to_f64()]]),
                    &[k.to_f64(), b.to_f64()],
                )
            })
            && tolerance::first_passing(
                &[
                    Tolerance::AbsRel {
                        abs: T::from_f64(0.5),
                        rel: T::from_f64(0.25),
                    },
                    Tolerance::Ulps(2),
                    Tolerance::AbsRel {
                        abs: T::from_f64(0.5),
                        rel: T::from_f64(0.25),
                    },
                ],
                x,
                y,
            )
            .is_ok_and(|r| {
                ok::<T>(
                    13,
                    &cat(&[&xf, &tiers]),
                    &[r.map_or(0.0, num), f64::from(u8::from(r.is_some()))],
                )
            })
            && tolerance::check(&Tolerance::Ulps(2), x, y).is_ok_and(|r| {
                ok::<T>(
                    12,
                    &cat(&[&[1.0, 0.0, 0.0, f64::from_bits(2)], &xf]),
                    &[f64::from(u8::from(r))],
                )
            })
    }
    fn scalars<T: Float>() -> bool {
        let (x, y) = (T::from_f64(1.5), T::from_f64(1.75));
        let xy = [x.to_f64(), y.to_f64()];
        let one = |r: Result<T, Error>| [r.map_or(f64::NAN, Float::to_f64)];
        let d = ulp::ulp_distance(x, y);
        ok::<T>(0, &xy[..1], &[7.0])
            && ok::<T>(1, &xy, &[f64::from(u8::from(metric::class_match(x, y)))])
            && ok::<T>(2, &xy, &one(metric::abs_error(x, y)))
            && ok::<T>(3, &xy, &one(metric::rel_error(x, y)))
            && ok::<T>(
                4,
                &xy,
                &[
                    f64::from_bits(d.unwrap_or(0)),
                    f64::from(u8::from(d.is_some())),
                ],
            )
            && ok::<T>(5, &xy[..1], &one(ulp::ulp_size(x)))
            && ok::<T>(14, &xy, &one(tolerance::min_abs(x, y)))
            && ok::<T>(15, &xy, &one(tolerance::min_rel(x, y)))
            && ok::<T>(
                7,
                &[1.5, y.to_f64()],
                &[fractional::ulp_error(1.5, y).unwrap_or(f64::NAN)],
            )
            && ok::<T>(
                8,
                &[1.5, y.to_f64()],
                &[fractional::signed_ulp_error(1.5, y).unwrap_or(f64::NAN)],
            )
    }
    fn texts<T: Float>() -> bool {
        let table_text = "a\tb\n1\t2\n";
        let mut repr = String::new();
        let _ = field::write_repr_f64(&mut repr, 1.5);
        let mut repr32 = String::new();
        let _ = field::write_repr_f32(&mut repr32, 1.5);
        ok::<T>(6, &bytes("1.5"), &[1.5])
            && ok::<T>(28, &bytes("1.5"), &[1.5])
            && table::parse_table(table_text).is_ok_and(|t| {
                ok::<T>(
                    10,
                    &bytes(table_text),
                    &[
                        num(t.column_count()),
                        num(t.header_lines()),
                        num(t.record_count()),
                    ],
                )
            })
            && ok::<T>(29, &[1.5], &bytes(&repr))
            && ok::<T>(32, &[1.5], &bytes(&repr32))
            && ok::<T>(
                26,
                &cat(&[&[44.0], &bytes("a,bc")]),
                &cat(&[&[1.0], &bytes("a"), &[2.0], &bytes("bc")]),
            )
            && ok::<T>(27, &bytes("NoValue"), &[1.0])
    }
    fn histograms<T: Float>() -> bool {
        let axis = [0.0, 0.0, 8.0];
        let sample = [0.5, f64::from_bits(3), 1.0];
        let h = cat(&[&axis, &[1.0], &sample]);
        let two = cat(&[&h, &h]);
        let quantile = cat(&[&[f64::from_bits(1), f64::from_bits(2)], &h]);
        let Ok(mut into) = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 8.0 }) else {
            return false;
        };
        into.add(0.5, Some(3));
        let q = histogram::error_quantile(&into, 1, 2).unwrap_or(None);
        let from = into.clone();
        let _ = histogram::merge_histograms(&mut into, &from);
        let cells: Vec<f64> = (0..4)
            .flat_map(|i| (0..8).map(move |j| (i, j)))
            .map(|(i, j)| f64::from_bits(into.cell(i, j)))
            .collect();
        ok::<T>(33, &two, &cells)
            && ok::<T>(34, &h, &[f64::from_bits(1)])
            && ok::<T>(
                35,
                &quantile,
                &[q.map_or(0.0, num), f64::from(u8::from(q.is_some()))],
            )
            && ok::<T>(
                30,
                &[10.0, f64::from_bits(3), 1.0],
                &[num(histogram::error_bin(10, Some(3)).unwrap_or(0))],
            )
            && ok::<T>(31, &[0.0, 0.0, 8.0, 4.0, 5.0], &[0.0, num(2)])
    }

    #[test]
    fn each_function_gives_the_core_bits() {
        assert!(scalars::<f64>() && scalars::<f32>());
        assert!(lists::<f64>() && lists::<f32>());
        assert!(texts::<f64>() && texts::<f32>());
        assert!(histograms::<f64>() && histograms::<f32>());
    }

    #[test]
    fn score_text_is_the_core_text() {
        let tier = [0.0, 0.5, 0.25, 0.0];
        let args = cat(&[
            &tier,
            &tier,
            &tier,
            &[0.0, 0.0, 8.0],
            &[5.0, 1.0, 1.5, 1.75],
        ]);
        let t = Tolerance::AbsRel {
            abs: 0.5,
            rel: 0.25,
        };
        let Ok(h) = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 8.0 }) else {
            return;
        };
        let Ok(mut s) = Score::new([t, t, t], h) else {
            return;
        };
        s.add(5, 1.0, 1.5, 1.75);
        let mut want = String::new();
        let _ = score::write_summary(&mut want, &s);
        assert!(ok::<f64>(17, &args, &bytes(&want)));
        let mut md = String::new();
        let _ = report::write_markdown(&mut md, "T", &s);
        assert!(ok::<f64>(
            18,
            &cat(&[&[1.0], &bytes("T"), &args]),
            &bytes(&md)
        ));
    }

    #[test]
    fn core_error_gives_its_c_code_and_detail() {
        let (status, out) = run_call::<f64>(6, &bytes("x"));
        assert!(status & 255 == 1 && out.is_empty());
        let Err(e) = call::<f64>(6, &bytes("x"), &mut Vec::new()) else {
            return;
        };
        assert_eq!(
            e.detail().field.first().copied(),
            Some(c_char::from_ne_bytes(*b"t"))
        );
        assert_eq!(run_call::<f64>(2, &[1.0, f64::NAN]).0 & 255, 1);
    }

    #[test]
    fn wrong_count_or_number_is_bad_call() {
        for (f, args) in [
            (2_u32, vec![1.0]),
            (2, vec![1.0, 2.0, 3.0]),
            (36, vec![]),
            (u32::MAX, vec![]),
        ] {
            let mut out = vec![1.0];
            let status = call::<f64>(f, &args, &mut out).err().map(|e| e.status());
            assert_eq!(status, Some(RM_VERIFY_WASM_BAD_CALL));
            assert_eq!(out.len(), 0);
        }
        let mut out = Vec::new();
        assert!(call::<f64>(19, &vec![0.0; MAX_VALUES + 1], &mut out).is_err());
    }

    #[test]
    fn function_names_count_the_exports_and_the_core_only_functions() {
        let c_exports = 26;
        let core_only = 10;
        assert_eq!(FUNCTION_NAMES.len(), c_exports + core_only);
        assert_eq!(PARAMS.len(), FUNCTION_NAMES.len());
        assert_eq!(rm_verify_wasm_function_count(), 36);
    }

    #[test]
    fn exports_run_a_call() {
        let p = rm_verify_wasm_args(2);
        // A native address does not fit 32 bits; on wasm32 it is not 0.
        assert_eq!(p != 0, usize::BITS == 32);
        STATE.with(|s| s.borrow_mut().args.clone_from(&vec![1.0, 2.0]));
        assert_eq!(rm_verify_wasm_call(2), 0);
        assert_eq!(rm_verify_wasm_result_len(), 1);
        assert_eq!(rm_verify_wasm_call_f32(99), RM_VERIFY_WASM_BAD_CALL);
        assert_eq!(rm_verify_wasm_result_len(), 0);
    }
}
