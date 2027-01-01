# Copyright (c) 2026 Kevin J. Rice
"""C ABI mirrors and prototypes, in capi/src/lib.rs export order."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path

from ._types import LibraryNotFoundError

_SCALARS = "i:int32 u:uint32 q:uint64 n:size_t d:double f:float y:uint8"
TYPES = {key: getattr(c, "c_" + value) for key, value in (s.split(":") for s in _SCALARS.split())}
TYPES.update(a=c.c_char * 32, b=c.c_char * 128)
_STRUCTS = """
Detail code:i set:u expected:q found:q index:q expected_value:d found_value:d field:a reason:b
Maximum value:d index:n | Tier value:n present:i | DistanceMaximum value:q index:n
Table columns:n header:n records:n | Tolerance@ kind:i abs:F rel:F ulps:q
Growth@ exponent:F intercept:F | AbsMaximum@ value:F index:n
Case@ index:n input:d expected:F got:F
Axis kind:i lo:d hi:d | HistCase x:d ulps:q present:i
XBin kind:i index:n | Text data:*y len:n | Expect kind:i name:Text line:n
Score@ tiers:Tolerance@[3] axis:i lo:d hi:d cases:*Case@ len:n"""
_ROWS: list[list[str]] = [
    row.strip().split(" ", 1) for row in _STRUCTS.strip().replace("\n", "|").split("|")
]
SCHEMAS: dict[str, str] = {row[0]: row[1] for row in _ROWS}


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
        _fields = (s.split(":") for s in _schema.replace("F", _float).replace("@", _suffix).split())
        _layout = {"_fields_": [(field, kind(token)) for field, token in _fields]}
        TYPES[_name.replace("@", _suffix)] = type(_name, (c.Structure,), _layout)
TYPES.update(
    text=c.c_char_p,
    buffer=c.POINTER(c.c_uint8),
    context=c.c_void_p,
    writer=c.CFUNCTYPE(c.c_int32, c.c_void_p, c.POINTER(c.c_uint8), c.c_size_t),
)

_ABI = """class F *i | class_match F F *i | abs_error F F *F | rel_error F F *F |
ulp_distance F F *q *i | ulp_size F *F | parse_f64 text n *F |
ulp_error d F *d | signed_ulp_error d F *d |
max_ulp_error *d n *F n *Maximum | parse_table text n *Table | read_file text n buffer n *n |
check *Tolerance@ F F *i | first_passing *Tolerance@ n F F *Tier | min_abs F F *F |
min_rel F F *F | growth_fit *F n *F n *Growth@ | write_summary writer context *Score@ *n |
write_markdown writer context text n *Score@ *n | l2_norm *F n *F | l1_norm *F n *F |
rel_l2_error *F n *F n *F | rel_max_error *F n *F n *F | max_abs_error *F n *F n *AbsMaximum@ |
rel_l1_error *F n *F n *F | max_ulp_distance *F n *F n *DistanceMaximum |
merge_histograms *Axis *HistCase n *Axis *HistCase n *q | histogram_total *Axis *HistCase n *q |
error_quantile *Axis *HistCase n q q *Tier |
parse_expect buffer n *Expect | list buffer n u *Text n *n | write_repr_f64 writer context F *n |
x_bin *Axis n d *XBin | error_bin n q i *n"""
PROTOTYPES = {}
for _row in _ABI.replace("\n", " ").split("|"):
    _name, _schema = _row.strip().split(" ", 1)
    for _scalar, _suffix in (("d", ""), ("f", "_f32")):
        _export = _name + _suffix
        if _suffix and _name in {"parse_f64", "write_repr_f64"}:
            _export = _name.replace("f64", "f32")
        PROTOTYPES[_export] = _schema.replace("F", _scalar).replace("@", _suffix) + " *Detail -> i"
for _name in ("abs_error_batch", "rel_error_batch", "ulp_error_batch", "signed_ulp_error_batch"):
    PROTOTYPES[_name] = "*d n *d n *d n *Detail -> i"
PROTOTYPES["ulp_size_batch"] = "*d n *d n *Detail -> i"
PROTOTYPES.update(error_kind="i -> i", error_kind_name="i -> text", version=" -> text")


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without an import, or None when it is absent."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> c.CDLL:
    """Load the explicit path, the _lib copy, the repository build, or the pyo3 module file."""
    filenames = {
        "darwin": "libricemath_verify_capi.dylib",
        "win32": "ricemath_verify_capi.dll",
    }
    filename = filenames.get(sys.platform, "libricemath_verify_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    explicit = os.environ.get("RICEMATH_VERIFY_LIB")
    module = _module_file()
    candidates = [Path(explicit).resolve()] if explicit else [bundled, default]
    if not explicit and module is not None:
        candidates.append(module)
    chosen = next((path for path in candidates if path.is_file()), None)
    if chosen is None:
        message = (
            f"Library not found: RICEMATH_VERIFY_LIB={explicit or '(unset)'}; "
            f"installed wheel={bundled}; repository build={default}; pyo3 module file={module}"
        )
        raise LibraryNotFoundError(message)
    library = c.CDLL(str(chosen))
    for name, schema in PROTOTYPES.items():
        arguments, result = schema.split(" -> ")
        function = getattr(library, "rm_verify_" + name)
        function.argtypes, function.restype = (
            [kind(t) for t in arguments.split()],
            kind(result),
        )
    return library


LIB = load()
