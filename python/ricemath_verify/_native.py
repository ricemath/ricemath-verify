"""C ABI mirrors and prototypes, in capi/src/lib.rs export order."""

import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library path nor the repository build is available."""


# Field schemas mirror capi/include/ricemath_verify.h; no packing overrides.
SCHEMAS = {
    "Detail": "code:i set:u expected:q found:q index:q expected_value:d found_value:d field:a reason:b",
    "Maximum": "value:d index:n",
    "Tier": "value:n present:i",
    "DistanceMaximum": "value:q index:n",
    "Table": "columns:n header:n records:n",
}
TYPES = dict(
    i=c.c_int32,
    u=c.c_uint32,
    q=c.c_uint64,
    n=c.c_size_t,
    d=c.c_double,
    f=c.c_float,
    a=c.c_char * 32,
    b=c.c_char * 128,
)
for _name, _schema in SCHEMAS.items():
    TYPES[_name] = type(
        _name,
        (c.Structure,),
        {
            "_fields_": [
                (field, TYPES[kind]) for field, kind in (s.split(":") for s in _schema.split())
            ]
        },
    )
for _suffix, _float in (("", c.c_double), ("_f32", c.c_float)):
    TYPES["Tolerance" + _suffix] = type(
        "Tolerance" + _suffix,
        (c.Structure,),
        {"_fields_": [("kind", c.c_int32), ("abs", _float), ("rel", _float), ("ulps", c.c_uint64)]},
    )
    for _name, _fields in {
        "Growth": [("exponent", _float), ("intercept", _float)],
        "AbsMaximum": [("value", _float), ("index", c.c_size_t)],
        "Case": [
            ("index", c.c_size_t),
            ("input", c.c_double),
            ("expected", _float),
            ("got", _float),
        ],
    }.items():
        TYPES[_name + _suffix] = type(_name + _suffix, (c.Structure,), {"_fields_": _fields})
    TYPES["Score" + _suffix] = type(
        "Score" + _suffix,
        (c.Structure,),
        {
            "_fields_": [
                ("tiers", TYPES["Tolerance" + _suffix] * 3),
                ("axis", c.c_int32),
                ("lo", c.c_double),
                ("hi", c.c_double),
                ("cases", c.POINTER(TYPES["Case" + _suffix])),
                ("len", c.c_size_t),
            ]
        },
    )
TYPES.update(
    text=c.c_char_p,
    buffer=c.POINTER(c.c_uint8),
    context=c.c_void_p,
    writer=c.CFUNCTYPE(c.c_int32, c.c_void_p, c.POINTER(c.c_uint8), c.c_size_t),
)

# Each row expands to f64 then f32, including parsers with their distinct names.
PROTOTYPES = (
    ("class", "class_f32", "F *i"),
    ("class_match", "class_match_f32", "F F *i"),
    ("abs_error", "abs_error_f32", "F F *F"),
    ("rel_error", "rel_error_f32", "F F *F"),
    ("ulp_distance", "ulp_distance_f32", "F F *q *i"),
    ("ulp_size", "ulp_size_f32", "F *F"),
    ("parse_f64", "parse_f32", "text n *F"),
    ("ulp_error", "ulp_error_f32", "d F *d"),
    ("signed_ulp_error", "signed_ulp_error_f32", "d F *d"),
    ("max_ulp_error", "max_ulp_error_f32", "*d n *F n *Maximum"),
    ("parse_table", "parse_table_f32", "text n *Table"),
    ("read_file", "read_file_f32", "text n buffer n *n"),
    ("check", "check_f32", "*ToleranceS F F *i"),
    ("first_passing", "first_passing_f32", "*ToleranceS n F F *Tier"),
    ("min_abs", "min_abs_f32", "F F *F"),
    ("min_rel", "min_rel_f32", "F F *F"),
    ("growth_fit", "growth_fit_f32", "*F n *F n *GrowthS"),
    ("write_summary", "write_summary_f32", "writer context *ScoreS *n"),
    ("write_markdown", "write_markdown_f32", "writer context text n *ScoreS *n"),
    ("l2_norm", "l2_norm_f32", "*F n *F"),
    ("l1_norm", "l1_norm_f32", "*F n *F"),
    ("rel_l2_error", "rel_l2_error_f32", "*F n *F n *F"),
    ("rel_max_error", "rel_max_error_f32", "*F n *F n *F"),
    ("max_abs_error", "max_abs_error_f32", "*F n *F n *AbsMaximumS"),
    ("rel_l1_error", "rel_l1_error_f32", "*F n *F n *F"),
    ("max_ulp_distance", "max_ulp_distance_f32", "*F n *F n *DistanceMaximum"),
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
            arguments = []
            for token in schema.replace("F", scalar).replace("S", suffix).split():
                arguments.append(
                    c.POINTER(TYPES[token[1:]]) if token.startswith("*") else TYPES[token]
                )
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
