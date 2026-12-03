# Copyright (c) 2026 Kevin J. Rice
"""C ABI mirrors and prototypes, in capi/src/lib.rs export order."""

import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library path nor the repository build is available."""


# Field schemas mirror the header; pointers and fixed arrays retain native alignment.
TYPES = {
    "i": c.c_int32,
    "u": c.c_uint32,
    "q": c.c_uint64,
    "n": c.c_size_t,
    "d": c.c_double,
    "f": c.c_float,
    "a": c.c_char * 32,
    "b": c.c_char * 128,
}
SCHEMAS = {
    "Detail": (
        "code:i set:u expected:q found:q index:q expected_value:d found_value:d field:a reason:b"
    ),
    "Maximum": "value:d index:n",
    "Tier": "value:n present:i",
    "DistanceMaximum": "value:q index:n",
    "Table": "columns:n header:n records:n",
    "ToleranceS": "kind:i abs:F rel:F ulps:q",
    "GrowthS": "exponent:F intercept:F",
    "AbsMaximumS": "value:F index:n",
    "CaseS": "index:n input:d expected:F got:F",
    "ScoreS": "tiers:ToleranceS[3] axis:i lo:d hi:d cases:*CaseS len:n",
}


def kind(token: str) -> type:
    """Resolve a scalar, structure, fixed array, or pointer from an ABI token."""
    if token.startswith("*"):
        return c.POINTER(TYPES[token[1:]])
    if "[" in token:
        name, count = token.rstrip("]").split("[")
        return TYPES[name] * int(count)
    return TYPES[token]


for _suffix, _float in (("", "d"), ("_f32", "f")):
    for _name, _schema in SCHEMAS.items():
        _fields = (s.split(":") for s in _schema.replace("F", _float).replace("S", _suffix).split())
        TYPES[_name.replace("S", _suffix)] = type(
            _name,
            (c.Structure,),
            {"_fields_": [(field, kind(token)) for field, token in _fields]},
        )
TYPES.update(
    text=c.c_char_p,
    buffer=c.POINTER(c.c_uint8),
    context=c.c_void_p,
    writer=c.CFUNCTYPE(c.c_int32, c.c_void_p, c.POINTER(c.c_uint8), c.c_size_t),
)

# Each row expands to f64 then f32, including parsers with their distinct names.
PROTOTYPES = tuple(
    (
        row.split()[0],
        "parse_f32" if row.split()[0] == "parse_f64" else row.split()[0] + "_f32",
        " ".join(row.split()[1:]),
    )
    for row in [
        "class F *i ",
        " class_match F F *i ",
        " abs_error F F *F ",
        " rel_error F F *F ",
        "\nulp_distance F F *q *i ",
        " ulp_size F *F ",
        " parse_f64 text n *F ",
        " ulp_error d F *d ",
        "\nsigned_ulp_error d F *d ",
        " max_ulp_error *d n *F n *Maximum ",
        " parse_table text n *Table ",
        "\nread_file text n buffer n *n ",
        " check *ToleranceS F F *i ",
        "\nfirst_passing *ToleranceS n F F *Tier ",
        " min_abs F F *F ",
        " min_rel F F *F ",
        "\ngrowth_fit *F n *F n *GrowthS ",
        " write_summary writer context *ScoreS *n ",
        "\nwrite_markdown writer context text n *ScoreS *n ",
        " l2_norm *F n *F ",
        " l1_norm *F n *F ",
        "\nrel_l2_error *F n *F n *F ",
        " rel_max_error *F n *F n *F ",
        " max_abs_error *F n *F n *AbsMaximumS ",
        "\nrel_l1_error *F n *F n *F ",
        " max_ulp_distance *F n *F n *DistanceMaximum",
    ]
)


def load() -> c.CDLL:
    """Load the explicit path, or the platform library under target/release."""
    filename = {"darwin": "libricemath_verify_capi.dylib", "win32": "ricemath_verify_capi.dll"}
    default = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / filename.get(sys.platform, "libricemath_verify_capi.so")
    )
    chosen = Path(os.environ.get("RICEMATH_VERIFY_LIB", default)).resolve()
    if not chosen.is_file():
        message = f"Library not found: RICEMATH_VERIFY_LIB={chosen}; repository build={default}"
        raise LibraryNotFoundError(message)
    library = c.CDLL(str(chosen))
    for name64, name32, schema in PROTOTYPES:
        for name, scalar, suffix in ((name64, "d", ""), (name32, "f", "_f32")):
            arguments = [
                kind(token) for token in schema.replace("F", scalar).replace("S", suffix).split()
            ]
            function = getattr(library, "rm_verify_" + name)
            function.argtypes, function.restype = (
                [*arguments, c.POINTER(TYPES["Detail"])],
                c.c_int32,
            )
    for name, args, result in (
        ("error_kind", [c.c_int32], c.c_int32),
        ("error_kind_name", [c.c_int32], c.c_char_p),
        ("version", [], c.c_char_p),
    ):
        function = getattr(library, "rm_verify_" + name)
        function.argtypes, function.restype = args, result
    return library


LIB = load()
