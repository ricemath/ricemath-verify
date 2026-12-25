// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 module `pyrmathverify._native_pyo3`.
//!
//! This row adds the module and its exception classes. The classes have the names, bases,
//! instance fields and status numbers of `python/pyrmathverify/_errors.py` (the ctypes layer).

use pyo3::prelude::*;

pub mod errors;
mod functions;
mod keep;

/// The full import name of the module.
pub const MODULE: &str = "pyrmathverify._native_pyo3";

/// Fills the module `pyrmathverify._native_pyo3`.
///
/// # Errors
///
/// Returns the Python error when a class cannot be made or added.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
pub fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.setattr("__name__", MODULE)?;
    errors::register(m)?;
    functions::register(m)
}
