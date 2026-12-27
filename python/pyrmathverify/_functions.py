# Copyright (c) 2026 Kevin J. Rice
"""Table-driven Python calls; each invocation owns its buffers and error detail."""

import ctypes as c
import os
from collections.abc import Callable
from inspect import Parameter, Signature
from pathlib import Path
from typing import Any, TypeAlias

from ._errors import ERRORS, check
from ._native import LIB, TYPES
from ._types import AbsMaximum, Class, Growth, Table, UlpMaximum

Dyn: TypeAlias = Any

_PARAMETERS = """class_ x | class_match expected got | abs_error expected got |
rel_error expected got | ulp_distance a b | ulp_size x | parse_f64 text | parse_f32 text |
ulp_error oracle got | signed_ulp_error oracle got | max_ulp_error oracle got |
parse_table text | read_file path | check tolerance expected got |
first_passing tiers expected got | min_abs expected got | min_rel expected got |
growth_fit sizes errors | write_summary w score | write_markdown w title score |
l2_norm x | rel_l2_error expected got | rel_max_error expected got |
max_abs_error expected got | l1_norm x | rel_l1_error expected got |
max_ulp_distance expected got |
merge_histograms axis cases from_axis from_cases | histogram_total axis cases |
error_quantile axis cases num den"""
FUNCTIONS = {
    row.split()[0]: tuple(row.split()[1:]) for row in _PARAMETERS.replace("\n", " ").split("|")
}
for _name, _params in tuple(FUNCTIONS.items()):
    if not _name.startswith("parse_") or _name == "parse_table":
        FUNCTIONS[_name.rstrip("_") + "_f32"] = _params

FUNCTIONS.update(
    parse_expect=("text",),
    list=("text", "separator"),
    write_repr_f64=("w", "x"),
    write_repr_f32=("w", "x"),
    x_bin=("axis", "bins", "x"),
    x_bin_f32=("axis", "bins", "x"),
    error_bin=("bins", "ulps"),
    error_bin_f32=("bins", "ulps"),
    parse_expect_f32=("text",),
    list_f32=("text", "separator"),
)
_BINS = {"x_bin", "error_bin", "parse_expect", "list", "write_repr_f64", "write_repr"}

_EXTRA_NAMES = {
    "parse_table",
    "read_file",
    "check",
    "first_passing",
    "min_abs",
    "min_rel",
    "growth_fit",
    "write_summary",
    "write_markdown",
    "l2_norm",
    "rel_l2_error",
    "rel_max_error",
    "max_abs_error",
    "l1_norm",
    "rel_l1_error",
    "max_ulp_distance",
}
public_names = (
    [
        *(
            "AbsMaximum",
            "Case",
            "Class",
            "Growth",
            "LibraryNotFoundError",
            "Score",
            "Table",
        ),
    ]
    + ["Tolerance", "UlpMaximum", "VerifyError", "__version__"]
    + [error.__name__ for error in ERRORS]
    + list(FUNCTIONS)
)


_SHAPES = {"Table": Table, "Growth": Growth, "AbsMaximum": AbsMaximum}


def _array(item: Dyn, values: Dyn) -> tuple[Dyn, int]:
    """Copy a sequence into a caller-owned C array; empty arrays stay non-null."""
    items = list(values)
    return (item * max(len(items), 1))(*items), len(items)


def _tolerances(suffix: str, values: Dyn) -> tuple[Dyn, int]:
    """Copy Tolerance values into a C array."""
    kind = TYPES["Tolerance" + suffix]
    return _array(kind, [kind(t.kind, t.abs, t.rel, t.ulps) for t in values])


def _score(suffix: str, value: Dyn, keep: list[Dyn]) -> Dyn:
    """Build a C score descriptor; the arrays stay alive in keep."""
    case = TYPES["Case" + suffix]
    cases, count = _array(case, [case(k.index, k.input, k.expected, k.got) for k in value.cases])
    tiers, _ = _tolerances(suffix, value.tiers)
    pointer = c.cast(cases, c.POINTER(case))
    keep += [
        cases,
        tiers,
        TYPES["Score" + suffix](tiers, value.axis, value.lo, value.hi, pointer, count),
    ]
    return c.byref(keep[-1])


def _writer(kind: Dyn, sink: Dyn) -> Dyn:
    """Wrap a Python callable taking bytes as a C writer; a failure returns nonzero."""

    def forward(_ctx: Dyn, data: Dyn, size: int) -> int:
        try:
            sink(c.string_at(data, size))
        except (
            ArithmeticError,
            LookupError,
            OSError,
            TypeError,
            ValueError,
            RuntimeError,
        ):
            return 1
        return 0

    return kind(forward)


def _convert(kind: Dyn, values: Dyn, suffix: str, keep: list[Dyn]) -> list[Dyn]:
    """Convert the next Python value for one C parameter; sizes follow their pointers."""
    if kind is TYPES["writer"]:
        return [_writer(kind, next(values))]
    if kind in {c.c_double, c.c_float}:
        return [next(values)]
    if kind is TYPES["text"]:
        text = os.fsdecode(next(values)).encode("utf-8")
        return [text, len(text)]
    if kind is c.POINTER(TYPES["Score" + suffix]):
        return [_score(suffix, next(values), keep)]
    if kind is c.POINTER(TYPES["Tolerance" + suffix]):
        value = next(values)
        array, count = _tolerances(suffix, value if isinstance(value, (list, tuple)) else [value])
        keep.append(array)
        return [array, count] if isinstance(value, (list, tuple)) else [array]
    array, count = _array(kind._type_, next(values))
    keep.append(array)
    return [array, count]


def _result(base: str, output: Dyn, result: Dyn) -> Dyn:
    """Shape the C output into the Python result."""
    if base == "first_passing":
        return result.value if result.present else None
    if base == "check":
        return bool(result.value)
    if base == "max_ulp_distance":
        return UlpMaximum(result.value, result.index)
    shape = _SHAPES.get(output.__name__.rstrip("@"))
    if shape is not None:
        return shape(**{field: getattr(result, field) for field, _ in result._fields_})
    return result.value


def _size(path: bytes) -> int:
    """Return the file size, or zero so that C reports the failure."""
    try:
        return Path(os.fsdecode(path)).stat().st_size
    except OSError:
        return 0


def _finish(call: Callable[..., Dyn], name: str, signature: Signature) -> Callable[..., Dyn]:
    """Name the wrapper and attach its signature and one-line doc."""
    call.__name__ = name
    for key, value in (
        ("__doc__", f"Call C {name}; raise VerifyError on failure."),
        ("__signature__", signature),
    ):
        setattr(call, key, value)
    return call


def _extra(name: str, params: tuple[str, ...]) -> Callable[..., Dyn]:
    """Build a wrapper for the table, tolerance, score, report and vector functions."""
    native = getattr(LIB, "rm_verify_" + name)
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    suffix, base = ("_f32" if name.endswith("_f32") else ""), name.removesuffix("_f32")
    output = native.argtypes[-2]._type_
    fixed = native.argtypes[:-2]
    if base == "read_file":
        fixed = fixed[:2]

    def call(*args: Dyn, **kwargs: Dyn) -> Dyn:
        values, inputs, keep = (
            iter(signature.bind(*args, **kwargs).arguments.values()),
            [],
            [],
        )
        for kind in fixed:
            if kind is TYPES["context"]:
                inputs.append(None)
            elif kind is not c.c_size_t:
                inputs += _convert(kind, values, suffix, keep)
        buffer = None
        if base == "read_file":
            capacity = _size(inputs[0])
            buffer = (c.c_uint8 * max(capacity, 1))()
            inputs += [buffer, capacity]
        result, detail = output(), TYPES["Detail"]()
        check(native(*inputs, c.byref(result), c.byref(detail)), detail)
        if buffer is not None:
            return bytes(buffer[: result.value]).decode("utf-8")
        return _result(base, output, result)

    return _finish(call, name, signature)


_HISTOGRAMS = {"merge_histograms", "histogram_total", "error_quantile"}


def _histogram(axis: Dyn, cases: Dyn) -> tuple[Dyn, Dyn, int]:
    """Copy an axis (kind, lo, hi) and cases of (x, ulps or None) into C structures."""
    kind, lo, hi = axis
    items = [(x, 0 if u is None else u, int(u is not None)) for x, u in cases]
    array, count = _array(TYPES["HistCase"], [TYPES["HistCase"](*item) for item in items])
    return c.byref(TYPES["Axis"](kind, lo, hi)), array, count


def _histogram_call(name: str, params: tuple[str, ...]) -> Callable[..., Dyn]:
    """Build the wrapper of a histogram function: counts tuple, total, or quantile bin."""
    native = getattr(LIB, "rm_verify_" + name)
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    base = name.removesuffix("_f32")

    def call(*args: Dyn, **kwargs: Dyn) -> Dyn:
        values = list(signature.bind(*args, **kwargs).arguments.values())
        inputs = [*_histogram(values[0], values[1])]
        detail = TYPES["Detail"]()
        if base == "merge_histograms":
            inputs += _histogram(values[2], values[3])
            counts = (c.c_uint64 * 35)()
            check(native(*inputs, counts, c.byref(detail)), detail)
            return tuple(counts)
        if base == "histogram_total":
            total = c.c_uint64()
            check(native(*inputs, c.byref(total), c.byref(detail)), detail)
            return total.value
        inputs += [values[2], values[3]]
        tier = TYPES["Tier"]()
        check(native(*inputs, c.byref(tier), c.byref(detail)), detail)
        return tier.value if tier.present else None

    return _finish(call, name, signature)


def _slice(raw: Dyn, text: Dyn) -> str | None:
    """Decode a borrowed C text slice that points into the copied input buffer."""
    if not text.data:
        return None
    start = c.cast(text.data, c.c_void_p).value - c.addressof(raw)
    return bytes(raw[start : start + text.len]).decode("utf-8")


def _bins_call(name: str, params: tuple[str, ...]) -> Callable[..., Dyn]:
    """Build the wrapper of x_bin, error_bin, parse_expect, list and the repr writers."""
    native = getattr(LIB, "rm_verify_" + name)
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    base = name.removesuffix("_f32")

    def call(*args: Dyn, **kwargs: Dyn) -> Dyn:
        values = [*signature.bind(*args, **kwargs).arguments.values()]
        detail = TYPES["Detail"]()
        if base == "x_bin":
            out = TYPES["XBin"]()
            axis = TYPES["Axis"](*values[0])
            check(
                native(c.byref(axis), values[1], values[2], c.byref(out), c.byref(detail)), detail
            )
            return (out.kind, out.index)
        if base == "error_bin":
            bins, ulps = values
            index = c.c_size_t()
            present = int(ulps is not None)
            check(native(bins, ulps or 0, present, c.byref(index), c.byref(detail)), detail)
            return index.value
        if base.startswith("write_repr"):
            written = c.c_size_t()
            writer = _writer(TYPES["writer"], values[0])
            check(native(writer, None, values[1], c.byref(written), c.byref(detail)), detail)
            return written.value
        data = os.fsdecode(values[0]).encode("utf-8")
        raw = (c.c_uint8 * (len(data) + 1)).from_buffer_copy(data + b"\0")
        if base == "parse_expect":
            out = TYPES["Expect"]()
            check(native(raw, len(data), c.byref(out), c.byref(detail)), detail)
            return (out.kind, _slice(raw, out.name), out.line)
        capacity = len(data) + 1
        pieces, count = (TYPES["Text"] * capacity)(), c.c_size_t()
        args_c = (raw, len(data), ord(values[1]), pieces, capacity, c.byref(count))
        check(native(*args_c, c.byref(detail)), detail)
        return [_slice(raw, pieces[i]) for i in range(count.value)]

    return _finish(call, name, signature)


def factory(name: str, params: tuple[str, ...]) -> Callable[..., Dyn]:
    """Build a signature-aware wrapper from the public table and typed C prototype."""
    if name.removesuffix("_f32") in _BINS:
        return _bins_call(name, params)
    if name.removesuffix("_f32") in _HISTOGRAMS:
        return _histogram_call(name, params)
    if name.removesuffix("_f32") in _EXTRA_NAMES:
        return _extra(name, params)
    native = getattr(LIB, "rm_verify_" + name.rstrip("_"))
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    output = native.argtypes[-3 if "distance" in name else -2]._type_

    def call(*args: Dyn, **kwargs: Dyn) -> Dyn:
        bound = signature.bind(*args, **kwargs)
        inputs = list(bound.arguments.values())
        if name.startswith("parse_"):
            text = inputs[0].encode("utf-8")
            inputs = [text, len(text)]
        if name.startswith("max_ulp_error"):
            inputs = [
                item
                for ty, values in zip(native.argtypes[::2], inputs, strict=False)
                for item in ((ty._type_ * len(values))(*values), len(values))
            ]
        result, present, detail = output(), c.c_int32(), TYPES["Detail"]()
        outputs = [c.byref(result), c.byref(present)] if "distance" in name else [c.byref(result)]
        check(native(*inputs, *outputs, c.byref(detail)), detail)
        if name.startswith("max_ulp_error"):
            return UlpMaximum(result.value, result.index)
        if name.startswith("ulp_distance"):
            return result.value if present.value else None
        if name.startswith("class_match"):
            return bool(result.value)
        return Class(result.value) if name.startswith("class") else result.value

    return _finish(call, name, signature)
