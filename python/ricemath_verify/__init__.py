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
_exports = {error.__name__: error for error in ERRORS}
_exports.update({name: factory(name, params) for name, params in FUNCTIONS.items()})
globals().update(_exports)
_exports.update(
    Class=Class,
    LibraryNotFoundError=LibraryNotFoundError,
    UlpMaximum=UlpMaximum,
    VerifyError=VerifyError,
    __version__=__version__,
)
__all__ = list(_exports)
