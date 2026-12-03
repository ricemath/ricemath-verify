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
__all__ = ["Class", "LibraryNotFoundError", "UlpMaximum", "VerifyError", "__version__"]
__all__ += [error.__name__ for error in ERRORS]
__all__ += list(FUNCTIONS)
globals().update({error.__name__: error for error in ERRORS})
globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})
