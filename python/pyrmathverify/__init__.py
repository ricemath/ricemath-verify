# Copyright (c) 2026 Kevin J. Rice
"""Accuracy scoring: the pyo3 module when it is present, else ctypes over the C library.

The pyo3 module pyrmathverify._native_pyo3 has the same public names, signatures, f64 and f32
forms and error classes as the ctypes layer. Without it, the ctypes layer (Python 3.10+)
loads the C library; set RICEMATH_VERIFY_LIB to override the repository target/release
library. The ctypes layer binds every function that capi/include/ricemath_verify.h exports,
including x_bin, error_bin, parse_expect, list, write_repr_f64 and write_repr_f32.
"""

import importlib

from . import _batch
from ._batch import abs_error_batch as abs_error_batch
from ._batch import rel_error_batch as rel_error_batch
from ._batch import signed_ulp_error_batch as signed_ulp_error_batch
from ._batch import ulp_error_batch as ulp_error_batch
from ._batch import ulp_size_batch as ulp_size_batch
from ._types import AbsMaximum as AbsMaximum
from ._types import Case as Case
from ._types import Class as Class
from ._types import Growth as Growth
from ._types import LibraryNotFoundError as LibraryNotFoundError
from ._types import Score as Score
from ._types import Table as Table
from ._types import Tolerance as Tolerance
from ._types import UlpMaximum as UlpMaximum

try:
    _backend = importlib.import_module("._native_pyo3", __package__)
except ImportError:
    _backend = None

if _backend is not None:
    VerifyError = _backend.VerifyError

    _CALLS = [name for name, value in vars(_backend).items() if type(value) is type(len)]
    _ERRORS = [error.__name__ for error in _backend.ERRORS]
    _TYPES = "AbsMaximum Case Class Growth LibraryNotFoundError Score Table Tolerance UlpMaximum"
    _public_names = [*_TYPES.split(), "VerifyError", "__version__", *_ERRORS, *_CALLS]
    __version__ = _backend.__version__
    globals().update({error.__name__: error for error in _backend.ERRORS})
    globals().update({name: getattr(_backend, name) for name in _CALLS})
else:
    from ._errors import ERRORS
    from ._errors import VerifyError as VerifyError
    from ._functions import FUNCTIONS
    from ._functions import factory as _factory
    from ._functions import public_names as _public_names
    from ._native import LIB

    __version__ = LIB.rm_verify_version().decode()
    globals().update({error.__name__: error for error in ERRORS})
    globals().update(
        {name: _factory(name, FUNCTIONS[name]) for name in _public_names if name in FUNCTIONS},
    )

if _backend is not None:
    _batch.ERROR_TYPES = _backend.ERRORS
globals()["__all__"] = [
    str(name) for name in (*_public_names, *(call.__name__ for call in _batch.CALLS))
]

# Preserve the complete Python API when the optional backend has fewer C bindings.
if _backend is not None:
    from ._functions import FUNCTIONS
    from ._functions import factory as _factory

    for _name, _parameters in FUNCTIONS.items():
        if _name not in globals():
            globals()[_name] = _factory(_name, _parameters)
            globals()["__all__"].append(_name)

from ._numbers import _install

_install(globals())
