// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes package, with the same names, parameter names and f64
//! and f32 forms. Grouped by the source module of the crate: metric, field, fractional,
//! table, tolerance, score and report, vector.
//!
//! Slice inputs are read through the buffer protocol when the buffer has the element type of
//! the form, else item by item. Pure math runs with the GIL released (`Python::detach`).

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};
use ricemath_verify::histogram::{Axis, Histogram};
use ricemath_verify::metric::Class;
use ricemath_verify::score::Score;
use ricemath_verify::tolerance::Tolerance;
use ricemath_verify::{Error, Float};

use crate::errors::to_pyerr_at;

/// The pure-Python module with the result classes.
const TYPES: &str = "pyrmathverify._types";

/// The parameter names of the C export, in order, with the aliases of each parameter.
type Params = &'static [&'static [&'static str]];

const P_X: Params = &[&["x"]];
const P_EG: Params = &[&["expected"], &["got"]];
const P_AB: Params = &[&["a"], &["b"]];
const P_OG: Params = &[&["oracle"], &["got"]];
const P_TEXT: Params = &[&["text"], &["len"]];
const P_PATH: Params = &[&["path"], &["len"], &["buffer"], &["capacity"]];
const P_X_LEN: Params = &[&["x"], &["len"]];
const P_EG_LEN: Params = &[&["expected"], &["expected_len"], &["got"], &["got_len"]];
const P_OG_LEN: Params = &[&["oracle"], &["oracle_len"], &["got"], &["got_len"]];
const P_GROWTH: Params = &[&["sizes"], &["sizes_len"], &["errors"], &["errors_len"]];
const P_CHECK: Params = &[&["tolerance", "abs", "rel"], &["expected"], &["got"]];
const P_TIERS: Params = &[&["tiers", "abs", "rel"], &["len"], &["expected"], &["got"]];
const P_SUMMARY: Params = &[&["w"], &["ctx"], &["score", "tiers", "axis", "lo", "hi"]];
const P_MARKDOWN: Params = &[
    &["w"],
    &["ctx"],
    &["title"],
    &["title_len"],
    &["score", "tiers", "axis", "lo", "hi"],
];

/// A float element type of the f64 and f32 forms.
trait Elem: Float + Element + Copy + Send + Sync + 'static {
    /// Reads one Python number as this type, as ctypes `c_double` or `c_float` does.
    fn pick(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// Widens the value to a Python float.
    fn widen(self) -> f64;
    /// Writes the shortest representation of this element type.
    fn repr(self, sink: &mut Sink<'_>) -> core::fmt::Result;
}

impl Elem for f64 {
    fn pick(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract::<Self>()
    }
    fn widen(self) -> f64 {
        self
    }
    fn repr(self, sink: &mut Sink<'_>) -> core::fmt::Result {
        ricemath_verify::field::write_repr_f64(sink, self)
    }
}

impl Elem for f32 {
    fn pick(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract::<Self>()
    }
    fn widen(self) -> f64 {
        f64::from(self)
    }
    fn repr(self, sink: &mut Sink<'_>) -> core::fmt::Result {
        ricemath_verify::field::write_repr_f32(sink, self)
    }
}

/// Converts a core error to the ctypes class, with the C parameter position.
fn fail(py: Python<'_>, e: &Error, params: Params) -> PyErr {
    to_pyerr_at(py, e, params).unwrap_or_else(|err| err)
}

/// Reads a slice input: the buffer protocol when the item type matches, else item by item.
fn slice<T: Elem>(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.to_vec(py);
    }
    obj.try_iter()?.map(|item| T::pick(&item?)).collect()
}

/// Makes an instance of a class of `pyrmathverify._types`.
fn make<'py>(
    py: Python<'py>,
    class: &str,
    args: impl pyo3::call::PyCallArgs<'py>,
) -> PyResult<Bound<'py, PyAny>> {
    PyModule::import(py, TYPES)?.getattr(class)?.call1(args)
}

/// Converts a value or core error to a Python float result.
fn float_out<T: Elem>(
    py: Python<'_>,
    value: Result<T, Error>,
    params: Params,
) -> PyResult<Bound<'_, PyAny>> {
    let value = value.map_err(|e| fail(py, &e, params))?;
    Ok(value.widen().into_pyobject(py)?.into_any())
}

// ---- metric ----

/// The position of a class in the order of `pyrmathverify._types.Class`.
fn class_code(class: Class) -> u8 {
    match class {
        Class::Nan => 0,
        Class::NegInfinite => 1,
        Class::NegNormal => 2,
        Class::NegSubnormal => 3,
        Class::NegZero => 4,
        Class::PosZero => 5,
        Class::PosSubnormal => 6,
        Class::PosNormal => 7,
        _ => 8,
    }
}

fn b_class<'py, T: Elem>(py: Python<'py>, x: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let x = T::pick(x)?;
    make(py, "Class", (class_code(ricemath_verify::class(x)),))
}

fn b_class_match<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    let same = ricemath_verify::class_match(e, g);
    Ok(pyo3::types::PyBool::new(py, same).to_owned().into_any())
}

fn b_abs_error<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    float_out(py, ricemath_verify::abs_error(e, g), P_EG)
}

fn b_rel_error<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    float_out(py, ricemath_verify::rel_error(e, g), P_EG)
}

fn b_ulp_distance<'py, T: Elem>(
    py: Python<'py>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (a, b) = (T::pick(a)?, T::pick(b)?);
    let _ = P_AB;
    Ok(ricemath_verify::ulp_distance(a, b)
        .into_pyobject(py)?
        .into_any())
}

fn b_ulp_size<'py, T: Elem>(py: Python<'py>, x: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let x = T::pick(x)?;
    float_out(py, ricemath_verify::ulp_size(x), P_X)
}

// ---- field ----

/// Reads a `str` argument, as the ctypes layer that calls `str.encode`.
fn text<'a>(obj: &'a Bound<'_, PyAny>) -> PyResult<std::borrow::Cow<'a, str>> {
    obj.cast::<PyString>()
        .map_err(|_| PyTypeError::new_err("text must be str"))?
        .to_cow()
}

// ---- fractional ----

fn b_ulp_error<'py, T: Elem>(
    py: Python<'py>,
    oracle: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (o, g) = (oracle.extract::<f64>()?, T::pick(got)?);
    float_out(py, ricemath_verify::fractional::ulp_error(o, g), P_OG)
}

fn b_signed_ulp_error<'py, T: Elem>(
    py: Python<'py>,
    oracle: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (o, g) = (oracle.extract::<f64>()?, T::pick(got)?);
    float_out(
        py,
        ricemath_verify::fractional::signed_ulp_error(o, g),
        P_OG,
    )
}

fn b_max_ulp_error<'py, T: Elem>(
    py: Python<'py>,
    oracle: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (o, g) = (slice::<f64>(py, oracle)?, slice::<T>(py, got)?);
    let result = py.detach(|| ricemath_verify::fractional::max_ulp_error(&o, &g));
    let (value, index) = result.map_err(|e| fail(py, &e, P_OG_LEN))?;
    make(py, "UlpMaximum", (value, index))
}

// ---- table ----

fn b_parse_table<'py, T: Elem>(
    py: Python<'py>,
    text_obj: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let source = os_text(py, text_obj)?;
    let table = ricemath_verify::table::parse_table(&source).map_err(|e| fail(py, &e, P_TEXT))?;
    let counts = (
        table.column_count(),
        table.header_lines(),
        table.record_count(),
    );
    make(py, "Table", counts)
}

/// Reads a `str`, bytes or path argument with `os.fsdecode`, as the ctypes layer does.
fn os_text(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<String> {
    PyModule::import(py, "os")?
        .getattr("fsdecode")?
        .call1((obj,))?
        .extract::<String>()
}

fn b_read_file<'py, T: Elem>(
    py: Python<'py>,
    path: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let path = os_text(py, path)?;
    let value = py
        .detach(|| ricemath_verify::table::read_file(std::path::Path::new(&path)))
        .map_err(|e| fail(py, &e, P_PATH))?;
    Ok(PyString::new(py, &value).into_any())
}

// ---- tolerance ----

/// Converts a `Tolerance` object, as the C mirror `core` conversion does.
fn tolerance<T: Elem>(
    obj: &Bound<'_, PyAny>,
    name: &'static str,
) -> PyResult<Result<Tolerance<T>, Error>> {
    let kind = obj.getattr("kind")?.extract::<i32>()?;
    let abs = T::pick(&obj.getattr("abs")?)?;
    let rel = T::pick(&obj.getattr("rel")?)?;
    let ulps = obj.getattr("ulps")?.extract::<u64>()?;
    Ok(match kind {
        0 => Ok(Tolerance::AbsRel { abs, rel }),
        1 => Ok(Tolerance::Ulps(ulps)),
        _ => Err(Error::InvalidInput {
            name,
            reason: "unknown tolerance kind",
        }),
    })
}

fn b_check<'py, T: Elem>(
    py: Python<'py>,
    tol: &Bound<'py, PyAny>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let tier = tolerance::<T>(tol, "tolerance")?;
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    let passed = tier
        .and_then(|t| ricemath_verify::tolerance::check(&t, e, g))
        .map_err(|err| fail(py, &err, P_CHECK))?;
    Ok(pyo3::types::PyBool::new(py, passed).to_owned().into_any())
}

fn b_first_passing<'py, T: Elem>(
    py: Python<'py>,
    tiers: &Bound<'py, PyAny>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let mut list = Vec::new();
    for item in tiers.try_iter()? {
        list.push(tolerance::<T>(&item?, "tiers")?);
    }
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    let found = first_tier(&list, e, g).map_err(|err| fail(py, &err, P_TIERS))?;
    Ok(found.into_pyobject(py)?.into_any())
}

/// The C rule: a nonempty list, each tier converted and checked in order.
fn first_tier<T: Elem>(
    tiers: &[Result<Tolerance<T>, Error>],
    expected: T,
    got: T,
) -> Result<Option<usize>, Error> {
    if tiers.is_empty() {
        return Err(Error::InvalidInput {
            name: "tiers",
            reason: "must not be empty",
        });
    }
    for (i, tier) in tiers.iter().enumerate() {
        let tier = (*tier)?;
        if ricemath_verify::tolerance::first_passing(&[tier], expected, got)?.is_some() {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

fn b_min_abs<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    float_out(py, ricemath_verify::tolerance::min_abs(e, g), P_EG)
}

fn b_min_rel<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (e, g) = (T::pick(expected)?, T::pick(got)?);
    float_out(py, ricemath_verify::tolerance::min_rel(e, g), P_EG)
}

// ---- score and report ----

fn b_growth_fit<'py, T: Elem>(
    py: Python<'py>,
    sizes: &Bound<'py, PyAny>,
    errors: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (s, e) = (slice::<T>(py, sizes)?, slice::<T>(py, errors)?);
    let fit = py.detach(|| ricemath_verify::score::growth_fit(&s, &e));
    let (exponent, intercept) = fit.map_err(|err| fail(py, &err, P_GROWTH))?;
    make(py, "Growth", (exponent.widen(), intercept.widen()))
}

/// Builds the core score of a `Score` object, as the C mirror conversion does.
fn score<T: Elem>(obj: &Bound<'_, PyAny>) -> PyResult<Result<Score<T, 3, 4, 8>, Error>> {
    let mut tiers = Vec::new();
    for item in obj.getattr("tiers")?.try_iter()? {
        tiers.push(tolerance::<T>(&item?, "tiers")?);
    }
    if tiers.len() != 3 {
        return Err(PyTypeError::new_err(
            "score.tiers must hold 3 Tolerance values",
        ));
    }
    let axis = obj.getattr("axis")?.extract::<i32>()?;
    let (lo, hi) = (
        obj.getattr("lo")?.extract::<f64>()?,
        obj.getattr("hi")?.extract::<f64>()?,
    );
    let mut cases = Vec::new();
    for item in obj.getattr("cases")?.try_iter()? {
        let case = item?;
        cases.push((
            case.getattr("index")?.extract::<usize>()?,
            case.getattr("input")?.extract::<f64>()?,
            T::pick(&case.getattr("expected")?)?,
            T::pick(&case.getattr("got")?)?,
        ));
    }
    Ok(build_score(&tiers, axis, lo, hi, &cases))
}

/// The core part of the score conversion.
fn build_score<T: Elem>(
    tiers: &[Result<Tolerance<T>, Error>],
    axis: i32,
    lo: f64,
    hi: f64,
    cases: &[(usize, f64, T, T)],
) -> Result<Score<T, 3, 4, 8>, Error> {
    let axis = match axis {
        0 => Axis::Linear { lo, hi },
        1 => Axis::Log10 { lo, hi },
        _ => {
            return Err(Error::InvalidInput {
                name: "axis",
                reason: "unknown axis kind",
            });
        }
    };
    let mut core = [Tolerance::Ulps(0); 3];
    for (out, tier) in core.iter_mut().zip(tiers) {
        *out = (*tier)?;
    }
    let mut result = Score::new(core, Histogram::new(axis)?)?;
    for &(index, input, expected, got) in cases {
        result.add(index, input, expected, got);
    }
    Ok(result)
}

/// A `core::fmt::Write` sink that calls a Python callable with each piece as bytes.
struct Sink<'py> {
    w: Bound<'py, PyAny>,
    count: usize,
}

impl core::fmt::Write for Sink<'_> {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let bytes = PyBytes::new(self.w.py(), text.as_bytes());
        self.w.call1((bytes,)).map_err(|_| core::fmt::Error)?;
        self.count += text.len();
        Ok(())
    }
}

/// Writes the summary (no title) or the markdown report (title) to `w`.
fn write_score<'py, T: Elem>(
    py: Python<'py>,
    w: &Bound<'py, PyAny>,
    title: Option<&str>,
    score_obj: &Bound<'py, PyAny>,
    params: Params,
) -> PyResult<Bound<'py, PyAny>> {
    let core = score::<T>(score_obj)?.map_err(|e| fail(py, &e, params))?;
    let mut sink = Sink {
        w: w.clone(),
        count: 0,
    };
    match title {
        Some(title) => ricemath_verify::report::write_markdown(&mut sink, title, &core),
        None => ricemath_verify::score::write_summary(&mut sink, &core),
    }
    .map_err(|_| {
        let e = Error::Io {
            reason: "the writer failed",
        };
        fail(py, &e, params)
    })?;
    Ok(sink.count.into_pyobject(py)?.into_any())
}

fn b_write_summary<'py, T: Elem>(
    py: Python<'py>,
    w: &Bound<'py, PyAny>,
    score_obj: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    write_score::<T>(py, w, None, score_obj, P_SUMMARY)
}

fn b_write_markdown<'py, T: Elem>(
    py: Python<'py>,
    w: &Bound<'py, PyAny>,
    title: &Bound<'py, PyAny>,
    score_obj: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let title = os_text(py, title)?;
    write_score::<T>(py, w, Some(&title), score_obj, P_MARKDOWN)
}

// ---- vector ----

/// A vector function of one slice, run with the GIL released.
fn norm<'py, T: Elem>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    f: fn(&[T]) -> Result<T, Error>,
) -> PyResult<Bound<'py, PyAny>> {
    let x = slice::<T>(py, x)?;
    let value = py.detach(|| f(&x));
    float_out(py, value, P_X_LEN)
}

/// A vector function of two slices, run with the GIL released.
fn pair_of<'py, T: Elem, R: Send>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
    f: fn(&[T], &[T]) -> Result<R, Error>,
) -> PyResult<R> {
    let (e, g) = (slice::<T>(py, expected)?, slice::<T>(py, got)?);
    py.detach(|| f(&e, &g))
        .map_err(|err| fail(py, &err, P_EG_LEN))
}

fn b_l2_norm<'py, T: Elem>(py: Python<'py>, x: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    norm(py, x, ricemath_verify::vector::l2_norm::<T>)
}

fn b_l1_norm<'py, T: Elem>(py: Python<'py>, x: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    norm(py, x, ricemath_verify::vector::l1_norm::<T>)
}

fn b_rel_l2_error<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let v = pair_of(
        py,
        expected,
        got,
        ricemath_verify::vector::rel_l2_error::<T>,
    )?;
    Ok(v.widen().into_pyobject(py)?.into_any())
}

fn b_rel_l1_error<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let v = pair_of(
        py,
        expected,
        got,
        ricemath_verify::vector::rel_l1_error::<T>,
    )?;
    Ok(v.widen().into_pyobject(py)?.into_any())
}

fn b_rel_max_error<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let v = pair_of(
        py,
        expected,
        got,
        ricemath_verify::vector::rel_max_error::<T>,
    )?;
    Ok(v.widen().into_pyobject(py)?.into_any())
}

fn b_max_abs_error<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (v, i) = pair_of(
        py,
        expected,
        got,
        ricemath_verify::vector::max_abs_error::<T>,
    )?;
    make(py, "AbsMaximum", (v.widen(), i))
}

fn b_max_ulp_distance<'py, T: Elem>(
    py: Python<'py>,
    expected: &Bound<'py, PyAny>,
    got: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (v, i) = pair_of(
        py,
        expected,
        got,
        ricemath_verify::vector::max_ulp_distance::<T>,
    )?;
    make(py, "UlpMaximum", (v, i))
}

// ---- the Python functions ----

// ---- histogram ----

const P_HIST: Params = &[&["axis"], &["cases"], &["len"]];
const P_MERGE: Params = &[
    &["axis"],
    &["cases"],
    &["len"],
    &["from", "from_axis"],
    &["from_cases"],
    &["from_len"],
];
const P_QUANTILE: Params = &[&["axis"], &["cases"], &["len"], &["num"], &["den"]];

/// Reads an axis `(kind, lo, hi)` and a case list of `(x, ulps or None)` into a 4 by 8 histogram.
fn hist_of(
    axis: &Bound<'_, PyAny>,
    cases: &Bound<'_, PyAny>,
) -> PyResult<Result<Histogram<4, 8>, Error>> {
    let (kind, lo, hi): (i32, f64, f64) = axis.extract()?;
    let mut list = Vec::new();
    for item in cases.try_iter()? {
        let (x, ulps): (f64, Option<u64>) = item?.extract()?;
        list.push((x, ulps));
    }
    let core = match kind {
        0 => Axis::Linear { lo, hi },
        1 => Axis::Log10 { lo, hi },
        _ => {
            return Ok(Err(Error::InvalidInput {
                name: "axis",
                reason: "unknown axis kind",
            }));
        }
    };
    Ok(Histogram::new(core).map(|mut h| {
        for (x, ulps) in list {
            h.add(x, ulps);
        }
        h
    }))
}

fn b_merge_histograms<'py, T: Elem>(
    py: Python<'py>,
    axis: &Bound<'py, PyAny>,
    cases: &Bound<'py, PyAny>,
    from_axis: &Bound<'py, PyAny>,
    from_cases: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let into = hist_of(axis, cases)?;
    let other = hist_of(from_axis, from_cases)?;
    let counts = (|| {
        let mut into = into?;
        let other = other?;
        ricemath_verify::histogram::merge_histograms(&mut into, &other)?;
        let cells = (0..4).flat_map(|i| (0..8).map(move |j| (i, j)));
        let all: Vec<u64> = cells
            .map(|(i, j)| into.cell(i, j))
            .chain([into.under(), into.over(), into.nan()])
            .collect();
        Ok::<_, Error>(all)
    })()
    .map_err(|e| fail(py, &e, P_MERGE))?;
    Ok(pyo3::types::PyTuple::new(py, counts)?.into_any())
}

fn b_histogram_total<'py, T: Elem>(
    py: Python<'py>,
    axis: &Bound<'py, PyAny>,
    cases: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let h = hist_of(axis, cases)?.map_err(|e| fail(py, &e, P_HIST))?;
    Ok(ricemath_verify::histogram::histogram_total(&h)
        .into_pyobject(py)?
        .into_any())
}

fn b_error_quantile<'py, T: Elem>(
    py: Python<'py>,
    axis: &Bound<'py, PyAny>,
    cases: &Bound<'py, PyAny>,
    num: &Bound<'py, PyAny>,
    den: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let h = hist_of(axis, cases)?.map_err(|e| fail(py, &e, P_QUANTILE))?;
    let (num, den) = (num.extract::<u64>()?, den.extract::<u64>()?);
    let found = ricemath_verify::histogram::error_quantile(&h, num, den)
        .map_err(|e| fail(py, &e, P_QUANTILE))?;
    Ok(found.into_pyobject(py)?.into_any())
}

const P_BIN: Params = &[&["axis", "lo", "hi"], &["bins"], &["x"]];
const P_ERROR_BIN: Params = &[&["bins"], &["ulps"], &["present"]];
const P_LIST: Params = &[&["text"], &["len"], &["separator"]];

fn b_x_bin<'py>(
    py: Python<'py>,
    axis: &Bound<'py, PyAny>,
    bins: &Bound<'py, PyAny>,
    x: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (kind, lo, hi): (i32, f64, f64) = axis.extract()?;
    let axis = match kind {
        0 => Axis::Linear { lo, hi },
        1 => Axis::Log10 { lo, hi },
        _ => {
            return Err(fail(
                py,
                &Error::InvalidInput {
                    name: "axis",
                    reason: "unknown axis kind",
                },
                P_BIN,
            ));
        }
    };
    let bin = ricemath_verify::histogram::x_bin(&axis, bins.extract()?, x.extract()?)
        .map_err(|e| fail(py, &e, P_BIN))?;
    use ricemath_verify::histogram::XBin;
    let result = match bin {
        XBin::Bin(index) => ("bin", index),
        XBin::Under => ("under", 0),
        XBin::Over => ("over", 0),
        XBin::Nan => ("nan", 0),
    };
    Ok(result.into_pyobject(py)?.into_any())
}

fn b_error_bin<'py>(
    py: Python<'py>,
    bins: &Bound<'py, PyAny>,
    ulps: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let result = ricemath_verify::histogram::error_bin(bins.extract()?, ulps.extract()?)
        .map_err(|e| fail(py, &e, P_ERROR_BIN))?;
    Ok(result.into_pyobject(py)?.into_any())
}

fn b_parse_expect<'py>(py: Python<'py>, text: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    use ricemath_verify::field::Expect;
    let source = self::text(text)?;
    let expected =
        ricemath_verify::field::parse_expect(&source).map_err(|e| fail(py, &e, P_TEXT))?;
    let result = match expected {
        Expect::Value => ("Value", "", 0),
        Expect::NoValue => ("NoValue", "", 0),
        Expect::InvalidInput(name) => ("InvalidInput", name, 0),
        Expect::Format(line) => ("Format", "", line),
        Expect::Io => ("Io", "", 0),
    };
    Ok(result.into_pyobject(py)?.into_any())
}

fn b_list<'py>(
    py: Python<'py>,
    text: &Bound<'py, PyAny>,
    separator: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let source = self::text(text)?;
    let separator = self::text(separator)?;
    let mut chars = separator.chars();
    let separator = chars
        .next()
        .filter(|_| chars.next().is_none())
        .unwrap_or('\0');
    let items =
        ricemath_verify::field::list(&source, separator).map_err(|e| fail(py, &e, P_LIST))?;
    let items: Vec<_> = items.collect();
    Ok(pyo3::types::PyTuple::new(py, items)?.into_any())
}

fn b_repr<'py, T: Elem>(
    py: Python<'py>,
    w: &Bound<'py, PyAny>,
    x: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let mut sink = Sink {
        w: w.clone(),
        count: 0,
    };
    T::pick(x)?.repr(&mut sink).map_err(|_| {
        fail(
            py,
            &Error::Io {
                reason: "the writer failed",
            },
            P_SUMMARY,
        )
    })?;
    Ok(sink.count.into_pyobject(py)?.into_any())
}

/// Makes two aliases whose arguments retain the same precision.
macro_rules! shared_pair {
    ($wide:ident, $narrow:ident, $body:ident, ($($p:ident),*)) => {
        #[doc = concat!("Call `", stringify!($wide), "`; raise `VerifyError` on failure.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $wide<'py>(py: Python<'py>, $($p: &Bound<'py, PyAny>),*) -> PyResult<Bound<'py, PyAny>> {
            $body(py, $($p),*)
        }
        #[doc = concat!("Call `", stringify!($narrow), "`; raise `VerifyError` on failure.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $narrow<'py>(py: Python<'py>, $($p: &Bound<'py, PyAny>),*) -> PyResult<Bound<'py, PyAny>> {
            $body(py, $($p),*)
        }
    };
}

shared_pair!(x_bin, x_bin_f32, b_x_bin, (axis, bins, x));
shared_pair!(error_bin, error_bin_f32, b_error_bin, (bins, ulps));
shared_pair!(parse_expect, parse_expect_f32, b_parse_expect, (text));
shared_pair!(list, list_f32, b_list, (text, separator));

/// Makes the f64 and f32 Python functions of one body.
macro_rules! pair {
    ($f64:ident, $f32:ident, $body:ident, ($($p:ident),*)) => {
        #[doc = concat!("Call `", stringify!($f64), "`; raise `VerifyError` on failure.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $f64<'py>(py: Python<'py>, $($p: &Bound<'py, PyAny>),*) -> PyResult<Bound<'py, PyAny>> {
            $body::<f64>(py, $($p),*)
        }
        #[doc = concat!("Call `", stringify!($f32), "`; raise `VerifyError` on failure.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $f32<'py>(py: Python<'py>, $($p: &Bound<'py, PyAny>),*) -> PyResult<Bound<'py, PyAny>> {
            $body::<f32>(py, $($p),*)
        }
    };
}

pair!(
    merge_histograms,
    merge_histograms_f32,
    b_merge_histograms,
    (axis, cases, from_axis, from_cases)
);
pair!(
    histogram_total,
    histogram_total_f32,
    b_histogram_total,
    (axis, cases)
);
pair!(
    error_quantile,
    error_quantile_f32,
    b_error_quantile,
    (axis, cases, num, den)
);
pair!(write_repr_f64, write_repr_f32, b_repr, (w, x));
pair!(class_, class_f32, b_class, (x));
pair!(class_match, class_match_f32, b_class_match, (expected, got));
pair!(abs_error, abs_error_f32, b_abs_error, (expected, got));
pair!(rel_error, rel_error_f32, b_rel_error, (expected, got));
pair!(ulp_distance, ulp_distance_f32, b_ulp_distance, (a, b));
pair!(ulp_size, ulp_size_f32, b_ulp_size, (x));
pair!(ulp_error, ulp_error_f32, b_ulp_error, (oracle, got));
pair!(
    signed_ulp_error,
    signed_ulp_error_f32,
    b_signed_ulp_error,
    (oracle, got)
);
pair!(
    max_ulp_error,
    max_ulp_error_f32,
    b_max_ulp_error,
    (oracle, got)
);
pair!(parse_table, parse_table_f32, b_parse_table, (text));
pair!(read_file, read_file_f32, b_read_file, (path));
pair!(check, check_f32, b_check, (tolerance, expected, got));
pair!(
    first_passing,
    first_passing_f32,
    b_first_passing,
    (tiers, expected, got)
);
pair!(min_abs, min_abs_f32, b_min_abs, (expected, got));
pair!(min_rel, min_rel_f32, b_min_rel, (expected, got));
pair!(growth_fit, growth_fit_f32, b_growth_fit, (sizes, errors));
pair!(
    write_summary,
    write_summary_f32,
    b_write_summary,
    (w, score)
);
pair!(
    write_markdown,
    write_markdown_f32,
    b_write_markdown,
    (w, title, score)
);
pair!(l2_norm, l2_norm_f32, b_l2_norm, (x));
pair!(
    rel_l2_error,
    rel_l2_error_f32,
    b_rel_l2_error,
    (expected, got)
);
pair!(
    rel_max_error,
    rel_max_error_f32,
    b_rel_max_error,
    (expected, got)
);
pair!(
    max_abs_error,
    max_abs_error_f32,
    b_max_abs_error,
    (expected, got)
);
pair!(l1_norm, l1_norm_f32, b_l1_norm, (x));
pair!(
    rel_l1_error,
    rel_l1_error_f32,
    b_rel_l1_error,
    (expected, got)
);
pair!(
    max_ulp_distance,
    max_ulp_distance_f32,
    b_max_ulp_distance,
    (expected, got)
);

/// Call `parse_f64`; raise `VerifyError` on failure.
#[pyfunction]
#[pyo3(signature = (text))]
fn parse_f64<'py>(py: Python<'py>, text: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let source = self::text(text)?;
    float_out(py, ricemath_verify::field::parse_f64(&source), P_TEXT)
}

/// Call `parse_f32`; raise `VerifyError` on failure.
#[pyfunction]
#[pyo3(signature = (text))]
fn parse_f32<'py>(py: Python<'py>, text: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let source = self::text(text)?;
    float_out(py, ricemath_verify::field::parse_f32(&source), P_TEXT)
}

/// Adds the functions, in the order of the ctypes table, and `__version__`.
///
/// # Errors
///
/// Returns the Python error when a function cannot be added.
/// Adds the three histogram functions and their f32 forms to the module.
fn register_histograms(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(
        merge_histograms,
        merge_histograms_f32,
        histogram_total,
        histogram_total_f32,
        error_quantile,
        error_quantile_f32
    );
    Ok(())
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(
        class_,
        class_f32,
        class_match,
        class_match_f32,
        abs_error,
        abs_error_f32
    );
    add!(
        rel_error,
        rel_error_f32,
        ulp_distance,
        ulp_distance_f32,
        ulp_size,
        ulp_size_f32
    );
    add!(
        parse_f64,
        parse_f32,
        ulp_error,
        ulp_error_f32,
        signed_ulp_error
    );
    add!(
        signed_ulp_error_f32,
        max_ulp_error,
        max_ulp_error_f32,
        parse_table
    );
    add!(
        parse_table_f32,
        read_file,
        read_file_f32,
        check,
        check_f32,
        first_passing
    );
    add!(
        first_passing_f32,
        min_abs,
        min_abs_f32,
        min_rel,
        min_rel_f32,
        growth_fit
    );
    add!(
        growth_fit_f32,
        write_summary,
        write_summary_f32,
        write_markdown
    );
    add!(
        write_markdown_f32,
        l2_norm,
        l2_norm_f32,
        rel_l2_error,
        rel_l2_error_f32
    );
    add!(
        rel_max_error,
        rel_max_error_f32,
        max_abs_error,
        max_abs_error_f32,
        l1_norm
    );
    add!(
        l1_norm_f32,
        rel_l1_error,
        rel_l1_error_f32,
        max_ulp_distance
    );
    add!(max_ulp_distance_f32);
    add!(
        x_bin,
        x_bin_f32,
        error_bin,
        error_bin_f32,
        parse_expect,
        parse_expect_f32,
        list,
        list_f32,
        write_repr_f64,
        write_repr_f32
    );
    register_histograms(m)?;
    m.add("__version__", ricemath_verify::VERSION)
}
