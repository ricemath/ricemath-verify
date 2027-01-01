# Python

## Status

`python/pyrmathverify/` is the Python 3.11+ package `pyrmathverify`. The wheel uses the compiled pyo3
module `pyrmathverify._native_pyo3`: `import pyrmathverify` loads it and takes every public function from it.
The wheel also holds the ctypes layer and the C library in `pyrmathverify/_lib/`; the package uses the
ctypes layer only when the compiled module does not import (for example a source checkout without a
pyo3 build). The package uses only the Python standard library at runtime. The tests use pytest.

## Install

```sh
pip install pyrmathverify
```

```python
import pyrmathverify
```

The package needs Python 3.11 or later. A wheel has no runtime dependency.

The wheels are abi3 platform wheels (`cp311-abi3-<platform>`, one wheel for CPython 3.11 and later)
for Linux x86_64 and aarch64, macOS x86_64 and arm64, and Windows AMD64. maturin builds them
(`python/pyproject.toml`: `bindings = "pyo3"`, `module-name = "pyrmathverify._native_pyo3"`, abi3 through
the pyo3 feature `abi3-py311`). `.github/workflows/wheels.yml` builds them with maturin-action, installs
each wheel and replays the fixtures through both layers. On a `py-v*` tag it publishes the wheels to PyPI by
trusted publishing, with no token and no secret; see [python-release.md](python-release.md). To build from source, run
maturin. The C library goes into `python/pyrmathverify/_lib/` first; that folder is not tracked:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-verify-capi
mkdir -p python/pyrmathverify/_lib
cp target/release/libricemath_verify_capi.so python/pyrmathverify/_lib/
(cd python && CARGO_TARGET_DIR=../target/pyo3 maturin build --release --locked --offline --out ../target/wheels)
```

`tools/gate.sh` runs the same build, installs the wheel in a fresh virtual environment, checks that
`pyrmathverify._native_pyo3` is the module in use, and replays the fixtures through the pyo3 module and the
ctypes layer with equal bits (f64 and f32).

## Why ctypes

`ctypes` calls the existing shared C library without a Python extension build or a second implementation
of the scoring formulas. The C library calls the Rust core. Python owns the argument buffers and copies
the result and error detail before returning. See [c-api.md](c-api.md) for the C boundary rules.

## Setup

From the repository root, build the C shared library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-verify-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. The library is
`libricemath_verify_capi.so` on Linux, `libricemath_verify_capi.dylib` on macOS, or
`ricemath_verify_capi.dll` on Windows. The lookup order is: `RICEMATH_VERIFY_LIB` when set, then
`_lib/` next to `_native.py` (installed wheel), then the repository's `target/release/`.
A missing library raises `LibraryNotFoundError`, naming all three lookup paths.

## API

Import with `import pyrmathverify as verify`. The table names every export in `__all__`.
Each operation's C name is `rm_verify_` followed by the name shown in the C column. The `_f32`
variants convert inputs to binary32 and return floating results as Python `float`; other forms use
binary64. The fractional ULP functions always return binary64. Integers retain their full width.
Array arguments accept sequences; text arguments accept `str` encoded as UTF-8.

| Python name | C name (after `rm_verify_`) | Result or role |
|---|---|---|
| `class_`, `class_f32` | `class`, `class_f32` | `Class` |
| `class_match`, `class_match_f32` | `class_match`, `class_match_f32` | `bool` |
| `abs_error`, `abs_error_f32` | `abs_error`, `abs_error_f32` | `float` |
| `rel_error`, `rel_error_f32` | `rel_error`, `rel_error_f32` | `float` |
| `ulp_distance`, `ulp_distance_f32` | `ulp_distance`, `ulp_distance_f32` | `int` or `None` |
| `ulp_size`, `ulp_size_f32` | `ulp_size`, `ulp_size_f32` | `float` |
| `parse_f64`, `parse_f32` | `parse_f64`, `parse_f32` | `float` |
| `ulp_error`, `ulp_error_f32` | `ulp_error`, `ulp_error_f32` | `float` |
| `signed_ulp_error`, `signed_ulp_error_f32` | `signed_ulp_error`, `signed_ulp_error_f32` | `float` |
| `max_ulp_error`, `max_ulp_error_f32` | `max_ulp_error`, `max_ulp_error_f32` | `UlpMaximum` |
| `parse_table`, `parse_table_f32` | `parse_table`, `parse_table_f32` | `Table` counts |
| `read_file`, `read_file_f32` | `read_file`, `read_file_f32` | UTF-8 `str` |
| `check`, `check_f32` | `check`, `check_f32` | `bool` |
| `first_passing`, `first_passing_f32` | `first_passing`, `first_passing_f32` | tier index `int` or `None` |
| `min_abs`, `min_abs_f32` | `min_abs`, `min_abs_f32` | `float` |
| `min_rel`, `min_rel_f32` | `min_rel`, `min_rel_f32` | `float` |
| `growth_fit`, `growth_fit_f32` | `growth_fit`, `growth_fit_f32` | `Growth` |
| `write_summary`, `write_summary_f32` | `write_summary`, `write_summary_f32` | byte count `int` |
| `write_markdown`, `write_markdown_f32` | `write_markdown`, `write_markdown_f32` | byte count `int` |
| `l2_norm`, `l2_norm_f32` | `l2_norm`, `l2_norm_f32` | `float` |
| `l1_norm`, `l1_norm_f32` | `l1_norm`, `l1_norm_f32` | `float` |
| `rel_l2_error`, `rel_l2_error_f32` | `rel_l2_error`, `rel_l2_error_f32` | `float` |
| `rel_max_error`, `rel_max_error_f32` | `rel_max_error`, `rel_max_error_f32` | `float` |
| `max_abs_error`, `max_abs_error_f32` | `max_abs_error`, `max_abs_error_f32` | `AbsMaximum` |
| `rel_l1_error`, `rel_l1_error_f32` | `rel_l1_error`, `rel_l1_error_f32` | `float` |
| `max_ulp_distance`, `max_ulp_distance_f32` | `max_ulp_distance`, `max_ulp_distance_f32` | `UlpMaximum` with integer value |
| `x_bin`, `x_bin_f32` | `x_bin`, `x_bin_f32` | `(kind, index)` of `int`: kind 0 bin, 1 under, 2 over, 3 NaN |
| `error_bin`, `error_bin_f32` | `error_bin`, `error_bin_f32` | error bin `int`; `ulps` is an `int` or `None` |
| `parse_expect`, `parse_expect_f32` | `parse_expect`, `parse_expect_f32` | `(kind, name, line)`: kind 0 value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io; `name` is `str` or `None` |
| `list`, `list_f32` | `list`, `list_f32` | `list` of `str`, split at a comma or semicolon separator |
| `write_repr_f64`, `write_repr_f32` | `write_repr_f64`, `write_repr_f32` | byte count `int`; the Python repr goes to the callback, a failing callback raises `IoError` |
| `merge_histograms`, `merge_histograms_f32` | `merge_histograms`, `merge_histograms_f32` | `tuple` of 35 `int`: 32 cells row by row, then under, over, NaN |
| `histogram_total`, `histogram_total_f32` | `histogram_total`, `histogram_total_f32` | `int`, the saturating total |
| `error_quantile`, `error_quantile_f32` | `error_quantile`, `error_quantile_f32` | error bin `int` or `None` |
| `ulp_error_ratio`, `ulp_error_i64` | `ulp_error` | same result as `ulp_error`; argument forms in `Number types` of `python/README.md` |
| `signed_ulp_error_ratio`, `signed_ulp_error_i64` | `signed_ulp_error` | same result as `signed_ulp_error`; argument forms in `Number types` of `python/README.md` |
| `class_match_ratio`, `class_match_i64` | `class_match` | same result as `class_match`; argument forms in `Number types` of `python/README.md` |
| `abs_error_ratio`, `abs_error_i64` | `abs_error` | same result as `abs_error`; argument forms in `Number types` of `python/README.md` |
| `rel_error_ratio`, `rel_error_i64` | `rel_error` | same result as `rel_error`; argument forms in `Number types` of `python/README.md` |
| `min_abs_ratio`, `min_abs_i64` | `min_abs` | same result as `min_abs`; argument forms in `Number types` of `python/README.md` |
| `min_rel_ratio`, `min_rel_i64` | `min_rel` | same result as `min_rel`; argument forms in `Number types` of `python/README.md` |
| `ulp_distance_ratio`, `ulp_distance_i64` | `ulp_distance` | same result as `ulp_distance`; argument forms in `Number types` of `python/README.md` |
| `ulp_size_ratio`, `ulp_size_i64` | `ulp_size` | same result as `ulp_size`; argument forms in `Number types` of `python/README.md` |
| `Class` | class tag | Enum: Nan, NegInfinite, NegNormal, NegSubnormal, NegZero, PosZero, PosSubnormal, PosNormal, PosInfinite |
| `AbsMaximum` | AbsMaximum structure | Frozen record: `value: float`, `index: int` |
| `UlpMaximum` | Maximum or DistanceMaximum structure | Frozen record: `value`, `index: int` |
| `Growth` | Growth structure | Frozen record: `exponent: float`, `intercept: float` |
| `Table` | Table structure | Frozen record: `columns`, `header`, `records` (integers) |
| `Tolerance` | Tolerance structure | Frozen record: `kind`, `abs=0.0`, `rel=0.0`, `ulps=0`; kind 0 is abs/rel, 1 is ULP |
| `Case` | Case structure | Frozen record: `index`, `input`, `expected`, `got` |
| `Score` | Score structure | Frozen record: `tiers`, `axis`, `lo`, `hi`, `cases=()`; exactly three tiers; axis 0 linear, 1 log10 |
| `__version__` | `version` | Version `str` |
| `VerifyError` | error detail | Base class of C failures |
| `InvalidInputError` | kind 1 | Also `ValueError` |
| `NoValueError` | kind 2 | Also `ArithmeticError` |
| `FormatError` | kind 3 | Also `ValueError` |
| `IoError` | kind 4 | Also `OSError` |
| `NullPointerError` | kind 5 | Also `ValueError` |
| `PanicError` | kind 6 | Also `RuntimeError` |
| `UnknownError` | kind 7 | Also `RuntimeError` |
| `LibraryNotFoundError` | library loading | `OSError`; raised at import, without C error detail |
| `abs_error_batch`, `rel_error_batch`, `ulp_size_batch`, `ulp_error_batch`, `signed_ulp_error_batch` | Native-double input buffers and caller-owned writable output buffer; see [table batches](benchmarks.md). |

The operation signatures are in `python/pyrmathverify/__init__.pyi` and available through
`inspect.signature`. Writer functions take a callable `w(bytes)` and a `Score`; `write_markdown` also
takes a title between them. They return the total byte count. A callback failure becomes a C failure
and can leave a written prefix. Give each concurrent writer its own sink.

A `VerifyError` has `status` (the C code), `kind`, `kind_name`, `name` (the argument field), `reason`,
and `position` (zero-based argument position, or `None`). Numeric fields `expected`, `found`, `index`,
`expected_value`, `found_value` exist only when the C detail marks them present. Errors carry no shared
state. Python argument binding and conversion can also raise ordinary Python exceptions.

The ctypes layer binds `parse_expect`, `list`, `write_repr_f64`, `write_repr_f32`, `x_bin` and
`error_bin` too. The pyo3 module does not have these six names. In the stub, `list` is declared through a
typed module `__getattr__`, because a `def list` would shadow the builtin.

## Threads

The C library has no state. Each Python call creates its own detail structure and argument and output
buffers. `ctypes.CDLL` releases the Python interpreter lock during C calls; Python callbacks acquire it
again. Do not share a mutable writer sink without synchronization. `python/tests/test_threads.py` uses
`ThreadPoolExecutor(max_workers=8)` to run every bound fixture transcript row four times, checking each
result against a serial run by bits and each error by class, `status` and `name`, in under 20 seconds.

## Equal bits

`python/tests/test_replay.py` decodes the `R` lines of `RICEMATH_VERIFY_RESULTS`, produced by the native
Rust `fixture_results` example. Bound calls must return the same bits, status and named field as that
transcript, with logical argument positions translated to C parameter positions. Rows without C exports
are counted and skipped explicitly. This checks transport through the bindings; the core fixture tests
check the numerical rules against the independent oracle. Signed zeros and NaN payloads are compared
through their bit encodings where the C result preserves them.

## Example

`python/examples/example.py` calls the same operations as `capi/examples/example.c`, including two
failures, and writes the same formats with `sys.stdout.write`. Run it with the setup command above.
`python/tests/test_example.py` runs it in a subprocess, compares the output with this block and then
compares this block with the C guide. It also checks the API table against `__all__`.

<!-- expected output of python/examples/example.py -->
```text
abs_error(1, 1.25) = 0.25
ulp_distance(1, 1 + eps) = 1 present 1
l2_norm({3, 4}) = 5
parse_f64("2.5") = 2.5
rel_error_f32(1, 1.1) = 0.1
parse_f64("2.5x") code 257 kind 1 (invalid_input)
position 0 field "text" reason "invalid f64 text"
max_abs_error with 2 and 3 values: code 769 kind invalid_input position 2 field "got"
```

## Histogram functions

`merge_histograms`, `histogram_total` and `error_quantile` work on a histogram of 4 input bins and 8 error bins.
An axis is a tuple `(kind, lo, hi)`: kind 0 is linear and kind 1 is log10. A case list holds tuples `(x, ulps)`;
`ulps` is `None` when there is no distance. `merge_histograms(axis, cases, from_axis, from_cases)` returns 35 counts.
`error_quantile(axis, cases, num, den)` returns the first error bin at the rank, or `None`. An unknown axis kind,
axes that differ, `den` zero or `num` more than `den` raise `InvalidInputError`. The f32 forms give the same results.
`python/tests/test_histogram.py` compares each function with `tests/data/histogram_merge.tsv`.
