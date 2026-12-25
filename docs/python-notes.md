# pyrmathverify: notes for Python users

## Number types

The functions take Python `float` values. They also take `int` values.
The `f32` forms end in `_f32`, for example `abs_error_f32`.
They convert each input to binary32.
Integer results, such as the ULP distance, keep their full width.

```python
import pyrmathverify as verify

print(verify.abs_error(1, 3))
print(verify.abs_error_f32(1.0, 1.25))
```

## Sequences and buffers

Array arguments accept any iterable of numbers: `list`, `tuple` or `array.array`.
The compiled pyo3 module reads a buffer of the right item type directly.
Other iterables are read item by item.
Text arguments accept `str`. The function `read_file` takes a path as `str`.

```python
import array

import pyrmathverify as verify

print(verify.l2_norm([3.0, 4.0]))
print(verify.l2_norm((3.0, 4.0)))
print(verify.l2_norm(array.array("d", [3.0, 4.0])))
```

## NaN and infinity

Some functions reject NaN and infinity as input.
The tests show `abs_error(nan, 1.0)`, `ulp_size(inf)`, `ulp_error(inf, 1.0)`
and `parse_f64("bad")`. Each raises `InvalidInputError`.

## Exceptions

A failed call raises a subclass of `VerifyError`.
The low byte of the C status code selects the class.
The classes are `InvalidInputError`, `NoValueError`, `FormatError`, `IoError`,
`NullPointerError`, `PanicError` and `UnknownError`, in the order of the status codes 1 to 7.
A larger low byte gives `UnknownError`.
Each class is also a built-in class:

- `InvalidInputError`, `FormatError` and `NullPointerError` are also a `ValueError`.
- `NoValueError` is also an `ArithmeticError`.
- `IoError` is also an `OSError`.
- `PanicError` and `UnknownError` are also a `RuntimeError`.

`VerifyError` has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The `position` is the index of the failing C parameter, or `None`.

```python
import pyrmathverify as verify

try:
    verify.abs_error(float("nan"), 1.0)
except verify.InvalidInputError as error:
    print(isinstance(error, verify.VerifyError), isinstance(error, ValueError))
```

## Keyword arguments and defaults

Every function accepts its parameters by name.
The names are the same in both layers.
The functions have no default values.
Only `Tolerance` has defaults: `abs` and `rel` are `0.0`, and `ulps` is `0`.

```python
import pyrmathverify as verify

print(verify.abs_error(expected=1.0, got=1.25))
```

## Threads and the GIL

The ctypes layer calls the C library, and ctypes releases the GIL during each call.
The C library has no state. Each call owns its error detail.
The pyo3 module releases the GIL for the vector functions, `max_ulp_error`,
`growth_fit` and `read_file`.
The tests run eight threads and get the same bits and errors as serial calls.

## pyo3 module or ctypes layer

The package uses the compiled pyo3 module `pyrmathverify._native_pyo3` when it is present.
Otherwise it uses the ctypes layer over the C library.
Both layers have the same names, signatures, `f64` and `f32` forms, and error classes.
The wheels have both. The pyo3 module is used first.
To see which layer is in use, check `pyrmathverify._backend`.
It is the pyo3 module, or `None` for the ctypes layer.

```python
import pyrmathverify as verify

print(verify._backend is not None)
```

## Differences from the Rust API

- The function `class_` has an underscore at the end, because `class` is a Python keyword.
  It returns a `Class` value, an `IntEnum`.
- `ulp_distance` returns an `int`, or `None` when the C function reports no value.
- `first_passing` returns the value, or `None` when no tier passes.
- `check` and `class_match` return `bool`.
- `max_ulp_error` and `max_ulp_distance` return an `UlpMaximum` with `value` and `index`.
  The result classes are frozen dataclasses.
- `write_summary` and `write_markdown` take a callable that receives `bytes`.
- The package does not bind `parse_expect`, `list`, `write_repr_f64`, `write_repr_f32`,
  `x_bin`, `error_bin`, `merge_histograms`, `histogram_total` and `error_quantile`.
  The C library has no export for them.

## Source package and free-threaded wheels

- The source package holds the Rust sources and no built C library: the pyo3 module keeps the C exports (the list `python/pyo3/src/keep.rs` comes from `tools/gen_keep.py`), and the ctypes layer loads them from the module file when `RICEMATH_VERIFY_LIB`, `_lib/` and the repository build are absent.
- The wheels for free-threaded Python 3.14t use `--no-default-features --features free-threaded`, which turns off the abi3 feature and declares the module with `gil_used = false`.
- The workflow names the source package and the 3.14t wheels `extra-*`, so the `publish` job does not upload them.
