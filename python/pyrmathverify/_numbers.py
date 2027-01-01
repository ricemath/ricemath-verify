# Copyright (c) 2026 Kevin J. Rice
"""Type dispatch shared by the ctypes and pyo3 public functions."""

import ctypes as c
import inspect
import math
import sys
from collections.abc import Callable
from dataclasses import fields, is_dataclass
from fractions import Fraction
from typing import Any

from ._number_forms import FORMS


def _is_float32(value: object) -> bool:
    """Recognize numpy.float32 only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _leaves(value: Any) -> list[Any]:
    """Inspect caller-owned composite inputs without changing their shape."""
    if is_dataclass(value) and not isinstance(value, type):
        return [x for field in fields(value) for x in _leaves(getattr(value, field.name))]
    if isinstance(value, (list, tuple)):
        return [x for item in value for x in _leaves(item)]
    return [value]


def _checked(value: Any, *, narrow: bool = False) -> Any:
    """Refuse booleans, lossy integers, and finite values outside binary32."""
    if isinstance(value, bool):
        raise TypeError("bool is not a real argument")
    if isinstance(value, int):
        result = float(value)
        if result != value:
            raise ValueError("integer cannot be represented by float")
        return result
    if narrow and isinstance(value, (float, Fraction)):
        result = float(value)
        if math.isfinite(result) and not math.isfinite(c.c_float(result).value):
            raise OverflowError("value is outside f32 range")
    return value


def _ratio_call(name: str, values: list[Any]) -> Any:
    """Call the checked scalar ratio ABI with caller-owned arguments and detail."""
    from ._errors import check
    from ._native import LIB, TYPES

    class Ratio(c.Structure):
        _fields_ = [("num", c.c_int64), ("den", c.c_int64)]

    inputs = []
    for value in values:
        if isinstance(value, bool) or not isinstance(value, (int, Fraction)):
            raise TypeError("ratio arguments must be int or Fraction")
        exact = Fraction(value)
        if not -(2**63) <= exact.numerator < 2**63 or not 0 < exact.denominator < 2**63:
            raise OverflowError("ratio must fit signed 64-bit numerator and denominator")
        inputs.append(Ratio(exact.numerator, exact.denominator))
    kind = c.c_int32 if name == "class_match" else c.c_uint64 if name == "ulp_distance" else c.c_double
    result, present, detail = kind(), c.c_int32(), TYPES["Detail"]()
    outputs = [c.byref(result), c.byref(present)] if name == "ulp_distance" else [c.byref(result)]
    native = getattr(LIB, "rm_verify_" + name + "_ratio")
    native.argtypes = [Ratio] * len(inputs) + [c.POINTER(kind)]
    if name == "ulp_distance":
        native.argtypes += [c.POINTER(c.c_int32)]
    native.argtypes += [c.POINTER(TYPES["Detail"])]
    native.restype = c.c_int32
    check(native(*inputs, *outputs, c.byref(detail)), detail)
    if name == "ulp_distance":
        return result.value if present.value else None
    return bool(result.value) if name == "class_match" else result.value


def _wrap(name: str, plain: Callable[..., Any], narrow: Callable[..., Any] | None,
          *, ratio: bool, composite: bool, forced: str = "") -> Callable[..., Any]:
    """Preserve the public signature while selecting an available number form."""
    signature = inspect.signature(plain)

    def call(*args: Any, **kwargs: Any) -> Any:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        leaves = [x for value in values for x in _leaves(value)]
        for value in leaves:
            _checked(value, narrow=forced == "f32")
        if forced == "i64" and any(type(x) is not int for x in leaves):
            raise TypeError("integer arguments required")
        if forced in {"ratio", "i64"}:
            return _ratio_call(name, values)
        if not composite and ratio and any(isinstance(x, (int, Fraction)) for x in values):
            if not any(isinstance(x, float) or _is_float32(x) for x in values):
                return _ratio_call(name, values)
            values = [float(_checked(x)) for x in values]
            return plain(*values)
        real = [x for x in leaves if isinstance(x, (float, Fraction)) or _is_float32(x)]
        if forced == "f32" or (real and all(_is_float32(x) for x in real)):
            if narrow is None:
                raise TypeError("this function has no f32 form")
            return narrow(*args, **kwargs)
        if any(isinstance(x, Fraction) for x in leaves):
            raise TypeError("this composite binding has no ratio form")
        return plain(*args, **kwargs)

    call.__name__ = name + ("_" + forced if forced else "")
    call.__doc__ = f"Call C {call.__name__}; raise VerifyError on failure."
    call.__signature__ = signature
    return call


def _install(namespace: dict[str, Any]) -> None:
    """Install generated forms after either backend has populated the public API."""
    exports = list(namespace["__all__"])
    for name, (has_f32, ratio, integer, composite) in FORMS.items():
        if name not in namespace:
            continue
        plain = namespace[name]
        narrow_name = name.rstrip("_") + "_f32"
        narrow = namespace.get(narrow_name) if has_f32 else None
        namespace[name] = _wrap(name, plain, narrow, ratio=ratio, composite=composite)
        if narrow is not None:
            namespace[narrow_name] = _wrap(name, narrow, narrow, ratio=False, composite=composite, forced="f32")
        for ending, exists in (("ratio", ratio), ("i64", integer)):
            if exists:
                export = name + "_" + ending
                namespace[export] = _wrap(name, plain, narrow, ratio=ratio, composite=composite, forced=ending)
                exports.append(export)
    namespace["__all__"] = exports
