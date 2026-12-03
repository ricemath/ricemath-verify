# Copyright (c) 2026 Kevin J. Rice
"""ctypes bindings over the repository C library (Python 3.10+); class_ binds C class.

Not yet bound: parse_expect, list, write_repr_f64, write_repr_f32, x_bin,
error_bin, merge_histograms, histogram_total, error_quantile: no C exports.
Set RICEMATH_VERIFY_LIB to override the repository target/release library.
"""

from ._errors import ERRORS, VerifyError
from ._functions import FUNCTIONS, Class, UlpMaximum, factory
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_verify_version().decode()
__all__ = [
    "Class",
    "LibraryNotFoundError",
    "UlpMaximum",
    "VerifyError",
    "__version__",
    "InvalidInputError",
    "NoValueError",
    "FormatError",
    "IoError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "class_",
    "class_f32",
    "class_match",
    "class_match_f32",
    "abs_error",
    "abs_error_f32",
    "rel_error",
    "rel_error_f32",
    "ulp_distance",
    "ulp_distance_f32",
    "ulp_size",
    "ulp_size_f32",
    "parse_f64",
    "parse_f32",
    "ulp_error",
    "ulp_error_f32",
    "signed_ulp_error",
    "signed_ulp_error_f32",
    "max_ulp_error",
    "max_ulp_error_f32",
]
globals().update({error.__name__: error for error in ERRORS})
globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})
