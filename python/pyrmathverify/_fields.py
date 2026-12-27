# Copyright (c) 2026 Kevin J. Rice
"""Field and bin wrappers that copy borrowed C text before returning."""

import ctypes as c
from collections.abc import Callable
from inspect import Parameter, Signature
from typing import Any, TypeAlias

from ._errors import check
from ._native import LIB, TYPES

Dyn: TypeAlias = Any
FIELD_NAMES = {
    name + suffix
    for name in ("x_bin", "error_bin", "parse_expect", "list")
    for suffix in ("", "_f32")
} | {"write_repr_f64", "write_repr_f32"}


def _text(value: Dyn) -> str:
    """Copy a borrowed UTF-8 slice while its Python input is still alive."""
    return c.string_at(value.data, value.len).decode("utf-8") if value.len else ""


def _inputs(base: str, values: list[Dyn]) -> tuple[list[Dyn], Dyn]:
    """Own input storage and allocate the result for one C call."""
    if base == "x_bin":
        axis, bins, x = values
        return [c.byref(TYPES["Axis"](*axis)), bins, x], TYPES["XBin"]()
    if base == "error_bin":
        bins, ulps = values
        return [bins, 0 if ulps is None else ulps, int(ulps is not None)], c.c_size_t()
    text = values[0].encode("utf-8")
    if base == "parse_expect":
        return [text, len(text)], TYPES["Expect"]()
    separator = values[1]
    # Invalid separators still reach C and produce its named argument error.
    scalar = ord(separator) if len(separator) == 1 else 0
    capacity = len(text) + 1
    buffer = (TYPES["Text"] * capacity)()
    return [text, len(text), scalar, buffer, capacity], c.c_size_t()


def field_call(
    name: str,
    params: tuple[str, ...],
    finish: Callable[..., Dyn],
    writer: Callable[..., Dyn],
) -> Callable[..., Dyn]:
    """Build a wrapper with the public signature and a fresh detail per invocation."""
    native = getattr(LIB, "rm_verify_" + name)
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    base = name.removesuffix("_f32")

    def call(*args: Dyn, **kwargs: Dyn) -> Dyn:
        values = list(signature.bind(*args, **kwargs).arguments.values())
        result: Dyn
        if name.startswith("write_repr_"):
            inputs, result = [writer(TYPES["writer"], values[0]), None, values[1]], c.c_size_t()
        else:
            inputs, result = _inputs(base, values)
        detail = TYPES["Detail"]()
        check(native(*inputs, c.byref(result), c.byref(detail)), detail)
        if base == "x_bin":
            return ("bin", "under", "over", "nan")[result.kind], result.index
        if base == "parse_expect":
            return (
                ("Value", "NoValue", "InvalidInput", "Format", "Io")[result.kind],
                _text(result.name),
                result.line,
            )
        if base == "list":
            return tuple(_text(item) for item in inputs[3][: result.value])
        return result.value

    return finish(call, name, signature)
