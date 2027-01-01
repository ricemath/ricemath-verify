# Copyright (c) 2026 Kevin J. Rice
"""Type dispatch shared by the ctypes and pyo3 public functions."""

import ctypes as c
import inspect
import math
import sys
from collections.abc import Callable
from dataclasses import fields, is_dataclass
from fractions import Fraction
from typing import Any, TypeAlias

from ._errors import VerifyError, check
from ._native import LIB, TYPES
from ._number_forms import FORMS

Dyn: TypeAlias = Any


class _Ratio(c.Structure):
    _fields_ = [("num", c.c_int64), ("den", c.c_int64)]


def _is_float32(value: object) -> bool:
    """Recognize numpy.float32 only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _leaves(value: Dyn) -> list[Dyn]:
    """Inspect caller-owned composite inputs without changing their shape."""
    if isinstance(value, type):
        return [value]
    if is_dataclass(value):
        return [
            x
            for field in fields(value)
            if field.name
            in {"abs", "rel", "input", "expected", "got", "tiers", "lo", "hi", "cases"}
            for x in _leaves(getattr(value, field.name))
        ]
    numpy = sys.modules.get("numpy")
    if isinstance(value, (list, tuple)) or (
        numpy is not None and isinstance(value, numpy.ndarray) and value.ndim > 0
    ):
        return [x for item in value for x in _leaves(item)]
    return [value]


def _checked(value: Dyn, *, narrow: bool = False) -> Dyn:
    """Refuse booleans, lossy integers, and finite values outside binary32."""
    if isinstance(value, bool):
        msg = "bool is not a real argument"
        raise TypeError(msg)
    if isinstance(value, int):
        result = float(value)
        if result != value:
            msg = "integer cannot be represented by float"
            raise ValueError(msg)
        value = result
    if narrow and isinstance(value, (float, Fraction)):
        result = float(value)
        if math.isfinite(result) and not math.isfinite(c.c_float(result).value):
            msg = "value is outside f32 range"
            raise OverflowError(msg)
    return value


def _ratio_call(name: str, values: list[Dyn]) -> Dyn:
    """Call the checked scalar ratio ABI with caller-owned arguments and detail."""
    inputs = []
    for value in values:
        if isinstance(value, bool) or not isinstance(value, (int, Fraction)):
            msg = "ratio arguments must be int or Fraction"
            raise TypeError(msg)
        exact = Fraction(value)
        if not -(2**63) <= exact.numerator < 2**63 or not 0 < exact.denominator < 2**63:
            msg = "ratio must fit signed 64-bit numerator and denominator"
            raise OverflowError(msg)
        inputs.append(_Ratio(exact.numerator, exact.denominator))
    kind = (
        c.c_int32 if name == "class_match" else c.c_uint64 if name == "ulp_distance" else c.c_double
    )
    result, present, detail = kind(), c.c_int32(), TYPES["Detail"]()
    outputs = [c.byref(result), c.byref(present)] if name == "ulp_distance" else [c.byref(result)]
    native = getattr(LIB, "rm_verify_" + name + "_ratio")
    native.argtypes = [_Ratio] * len(inputs) + [c.POINTER(kind)]
    if name == "ulp_distance":
        native.argtypes += [c.POINTER(c.c_int32)]
    native.argtypes += [c.POINTER(TYPES["Detail"])]
    native.restype = c.c_int32
    try:
        check(native(*inputs, *outputs, c.byref(detail)), detail)
    except VerifyError as error:
        error_type = getattr(sys.modules[__name__.rpartition(".")[0]], type(error).__name__)
        if isinstance(error, error_type):
            raise
        public = error_type(str(error))
        vars(public).update(vars(error))
        raise public from None
    if name == "ulp_distance":
        return result.value if present.value else None
    return bool(result.value) if name == "class_match" else result.value


def _validate(name: str, values: list[Dyn], forced: str) -> None:
    """Check real inputs while keeping fractional-error oracles in binary64."""
    leaves = [x for value in values for x in _leaves(value)]
    for index, value in enumerate(values):
        narrow_input = forced == "f32" and not (index == 0 and "ulp_error" in name)
        for leaf in _leaves(value):
            _checked(leaf, narrow=narrow_input)
    if forced == "i64" and any(type(x) is not int for x in leaves):
        msg = "integer arguments required"
        raise TypeError(msg)


def _wrap(
    name: str,
    plain: Callable[..., Dyn],
    narrow: Callable[..., Dyn] | None,
    *,
    ratio: bool,
    forced: str = "",
) -> Callable[..., Dyn]:
    """Preserve the public signature while selecting an available number form."""
    composite = FORMS[name][3]
    signature = inspect.signature(plain)

    def call(*args: Dyn, **kwargs: Dyn) -> Dyn:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        leaves = [x for value in values for x in _leaves(value)]
        _validate(name, values, forced)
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
                msg = "this function has no f32 form"
                raise TypeError(msg)
            return narrow(*args, **kwargs)
        if any(isinstance(x, Fraction) for x in leaves):
            msg = "this composite binding has no ratio form"
            raise TypeError(msg)
        return plain(*args, **kwargs)

    call.__name__ = name.rstrip("_") + "_" + forced if forced else name
    call.__doc__ = f"Call C {call.__name__}; raise VerifyError on failure."
    for key, value in (
        ("__signature__", signature),
        ("__wrapped__", plain),
        ("__module__", plain.__module__),
    ):
        setattr(call, key, value)
    return call


def _install(namespace: dict[str, Dyn]) -> None:
    """Install generated forms after either backend has populated the public API."""
    exports = list(namespace["__all__"])
    for name, (has_f32, ratio, integer, _composite) in FORMS.items():
        if name not in namespace:
            continue
        plain = namespace[name]
        narrow_name = name.rstrip("_") + "_f32"
        narrow = namespace.get(narrow_name) if has_f32 else None
        namespace[name] = _wrap(name, plain, narrow, ratio=ratio)
        if narrow is not None:
            namespace[narrow_name] = _wrap(name, narrow, narrow, ratio=False, forced="f32")
        for ending, exists in (("ratio", ratio), ("i64", integer)):
            if exists:
                export = name + "_" + ending
                namespace[export] = _wrap(name, plain, narrow, ratio=ratio, forced=ending)
                exports.append(export)
    namespace["__all__"] = exports
