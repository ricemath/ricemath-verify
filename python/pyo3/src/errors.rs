// Copyright (c) 2026 Kevin J. Rice
//! The exception classes of `python/pyrmathverify/_errors.py`, and the map from a Rust error to
//! the class that the ctypes layer raises for the same C status.
//!
//! The ctypes layer raises `ERRORS[min((code & 255) - 1, len(ERRORS) - 1)]`. The classes are
//! made with `type(name, bases, namespace)`, as in the ctypes layer, so that each class has
//! the two bases `(VerifyError, <builtin base>)`.

use pyo3::exceptions::{PyArithmeticError, PyException, PyOSError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_verify::Error;

use crate::MODULE;

/// The class names without the `Error` suffix, in the order of the C status kinds 1 to 7.
pub const NAMES: [&str; 7] = [
    "InvalidInput",
    "NoValue",
    "Format",
    "Io",
    "NullPointer",
    "Panic",
    "Unknown",
];

/// The names that the C function `rm_verify_error_kind_name` gives for the kinds 1 to 7.
pub const KIND_NAMES: [&str; 7] = [
    "invalid_input",
    "no_value",
    "format",
    "io",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The C status kind of a Rust error: the low byte of the C return code.
#[must_use]
pub fn status_kind(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::NoValue { .. } => 2,
        Error::Format { .. } => 3,
        Error::Io { .. } => 4,
        _ => 7,
    }
}

/// The index in `ERRORS` of the class that the ctypes layer raises for a C status.
#[must_use]
pub fn class_index_of_status(code: i32) -> usize {
    usize::try_from((code & 255) - 1).map_or(NAMES.len() - 1, |i| i.min(NAMES.len() - 1))
}

/// The index in `ERRORS` of the class for a Rust error.
#[must_use]
pub fn class_index(e: &Error) -> usize {
    class_index_of_status(status_kind(e))
}

/// The builtin base class of the class with index `i`, as `_BASES` in the ctypes layer.
fn base(py: Python<'_>, i: usize) -> Bound<'_, PyType> {
    match i {
        1 => py.get_type::<PyArithmeticError>(),
        3 => py.get_type::<PyOSError>(),
        5 | 6 => py.get_type::<PyRuntimeError>(),
        _ => py.get_type::<PyValueError>(),
    }
}

/// Makes a class with `type(name, bases, {"__module__": ..., "__doc__": doc})`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// Adds `VerifyError`, the seven classes and the tuple `ERRORS` to the module.
///
/// # Errors
///
/// Returns the Python error when a class cannot be made or added.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let verify = make_class(
        py,
        "VerifyError",
        PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A C failure with its status, position, text, and present numeric fields.",
    )?;
    m.add("VerifyError", &verify)?;
    let mut classes = Vec::with_capacity(NAMES.len());
    for (i, name) in NAMES.iter().enumerate() {
        let class_name = format!("{name}Error");
        let bases = PyTuple::new(py, [verify.clone(), base(py, i).into_any()])?;
        let class = make_class(py, &class_name, bases, &format!("C {name}Error failure."))?;
        m.add(class_name.as_str(), &class)?;
        classes.push(class);
    }
    m.add("ERRORS", PyTuple::new(py, classes)?)
}

/// Converts a Rust error to an instance of the class that the ctypes layer raises for the
/// same C status, with the instance fields of the ctypes layer.
///
/// # Errors
///
/// Returns the Python error when the module or a class cannot be read.
pub fn to_pyerr(py: Python<'_>, e: &Error) -> PyResult<PyErr> {
    to_pyerr_at(py, e, &[])
}

/// As `to_pyerr`, for a C export with the parameter names `params`, each with its aliases.
/// An `InvalidInput` error that names a parameter gets the C parameter position in `status`
/// (position + 1 in the bits 8 and up) and in `position`, as the ctypes layer reads them.
///
/// # Errors
///
/// Returns the Python error when the module or a class cannot be read.
pub fn to_pyerr_at(py: Python<'_>, e: &Error, params: &[&[&str]]) -> PyResult<PyErr> {
    let i = class_index(e);
    let class = PyModule::import(py, MODULE)?
        .getattr("ERRORS")?
        .get_item(i)?;
    let kind_name = KIND_NAMES.get(i).copied().unwrap_or("unknown");
    let (name, reason, index) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason, None),
        Error::NoValue { reason } | Error::Io { reason } => ("", *reason, None),
        Error::Format { line, reason } => ("", *reason, Some(*line)),
        _ => ("", "unknown error", None),
    };
    let value = class.call1((format!("{kind_name}: {name}: {reason}"),))?;
    let kind = status_kind(e);
    let position = match e {
        Error::InvalidInput { name, .. } => params.iter().position(|a| a.contains(name)),
        _ => None,
    };
    let status = position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .map_or(kind, |shift| kind + shift);
    value.setattr("status", status)?;
    value.setattr("kind", kind)?;
    value.setattr("kind_name", kind_name)?;
    value.setattr("name", name)?;
    value.setattr("reason", reason)?;
    value.setattr("position", position)?;
    if let Some(index) = index {
        value.setattr("index", index)?;
    }
    Ok(PyErr::from_value(value))
}

#[cfg(test)]
mod tests {
    use super::{Error, NAMES, class_index, class_index_of_status, status_kind};
    use ricemath_verify_capi::error_code;

    #[test]
    fn error_status_maps_to_ctypes_class() {
        let cases = [
            (
                Error::InvalidInput {
                    name: "got",
                    reason: "r",
                },
                "InvalidInput",
            ),
            (Error::NoValue { reason: "r" }, "NoValue"),
            (
                Error::Format {
                    line: 3,
                    reason: "r",
                },
                "Format",
            ),
            (Error::Io { reason: "r" }, "Io"),
        ];
        for (e, want) in &cases {
            // The C status that the C library returns, with and without a parameter position.
            for params in [&[][..], &[&["got"][..]][..]] {
                let code = error_code(e, params);
                assert_eq!(code & 255, status_kind(e));
                assert_eq!(class_index(e), class_index_of_status(code));
            }
            assert_eq!(NAMES.get(class_index(e)), Some(want));
        }
    }

    #[test]
    fn statuses_outside_the_table_map_to_unknown() {
        for code in [0, 7, 8, 255, -1] {
            assert_eq!(NAMES.get(class_index_of_status(code)), Some(&"Unknown"));
        }
        assert_eq!(NAMES.get(class_index_of_status(5)), Some(&"NullPointer"));
        assert_eq!(
            NAMES.get(class_index_of_status(6 + 3 * 256)),
            Some(&"Panic")
        );
    }
}
