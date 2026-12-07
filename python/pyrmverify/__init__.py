# Copyright (c) 2026 Kevin J. Rice
"""ctypes bindings over the repository C library (Python 3.10+); class_ binds C class.

Table, tolerance, score, report and vector functions are bound with their _f32 twins.
Not yet bound: parse_expect, list, write_repr_f64, write_repr_f32, x_bin,
error_bin, merge_histograms, histogram_total, error_quantile: no C exports.
Set RICEMATH_VERIFY_LIB to override the repository target/release library.
"""

from ._errors import ERRORS
from ._errors import VerifyError as VerifyError
from ._functions import FUNCTIONS, factory
from ._functions import AbsMaximum as AbsMaximum
from ._functions import Case as Case
from ._functions import Class as Class
from ._functions import Growth as Growth
from ._functions import Score as Score
from ._functions import Table as Table
from ._functions import Tolerance as Tolerance
from ._functions import UlpMaximum as UlpMaximum
from ._functions import public_names as __all__
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_verify_version().decode()
globals().update({error.__name__: error for error in ERRORS})
globals().update({name: factory(name, FUNCTIONS[name]) for name in __all__ if name in FUNCTIONS})
