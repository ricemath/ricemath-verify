# Copyright (c) 2026 Kevin J. Rice
"""Table-driven Python calls; each invocation owns its buffers and error detail."""

import ctypes as c
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, TYPES

Class = IntEnum(
    "Class",
    "Nan NegInfinite NegNormal NegSubnormal NegZero PosZero PosSubnormal PosNormal PosInfinite",
    start=0,
)
UlpMaximum = make_dataclass("UlpMaximum", [("value", float), ("index", int)], frozen=True)
FUNCTIONS = {
    "class_": ("x",),
    "class_match": ("expected", "got"),
    "abs_error": ("expected", "got"),
    "rel_error": ("expected", "got"),
    "ulp_distance": ("a", "b"),
    "ulp_size": ("x",),
    "parse_f64": ("text",),
    "parse_f32": ("text",),
    "ulp_error": ("oracle", "got"),
    "signed_ulp_error": ("oracle", "got"),
    "max_ulp_error": ("oracle", "got"),
}
FUNCTIONS.update(
    {
        (name.rstrip("_") + "_f32"): params
        for name, params in tuple(FUNCTIONS.items())
        if not name.startswith("parse_")
    },
)


def factory(name: str, params: tuple[str, ...]) -> Callable[..., object]:
    """Build a signature-aware wrapper from the public table and typed C prototype."""
    native = getattr(LIB, "rm_verify_" + name.rstrip("_"))
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    output = native.argtypes[-2]._type_ if "distance" not in name else c.c_uint64

    def call(*args: object, **kwargs: object) -> object:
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
        return {
            "class_": Class,
            "class_f32": Class,
            "class_match": bool,
            "class_match_f32": bool,
        }.get(name, lambda x: x)(result.value)

    call.__name__, call.__doc__, call.__signature__ = (
        name,
        f"Call C {name}; raise VerifyError on failure.",
        signature,
    )
    return call
