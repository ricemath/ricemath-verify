# pyrmathverify

`pyrmathverify` measures how far a computed float is from the expected value.
It gives ULP distance, absolute error, relative error and tolerance tiers.
It works with 32-bit and 64-bit floats (`f32` and `f64`).
Use it to test numerical code and to write accuracy reports.
The ULP distance comes from the bit patterns of the two values, as IEEE 754 defines them.

## Install

```sh
pip install pyrmathverify
```

- The package needs Python 3.11 or later.
- The wheels are abi3 wheels: one wheel works with CPython 3.11 and later.
- The wheels are for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-verify/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-verify/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-verify/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathverify as verify

print(verify.abs_error(1.0, 1.25))
print(verify.ulp_distance(1.0, 1.0 + 2.0**-52))
print(verify.l2_norm([3.0, 4.0]))
```

Output:

```text
0.25
1
5.0
```

## What you can calculate

Most functions have an `f64` form and an `f32` form. The `f32` form ends in `_f32`.

- Errors of one value: `abs_error`, `rel_error`, `ulp_error`, `signed_ulp_error`.
- ULP distance and size: `ulp_distance`, `ulp_size`, `max_ulp_distance`, `max_ulp_error`.
- Value class: `class_`, `class_match`.
- Tolerance checks: `check`, `first_passing`, `min_abs`, `min_rel`, `Tolerance`.
- Norms and errors of vectors: `l1_norm`, `l2_norm`, `rel_l1_error`, `rel_l2_error`,
  `rel_max_error`, `max_abs_error`.
- Fixture files: `parse_f64`, `parse_f32`, `parse_table`, `read_file`.
- Reports: `Score`, `Case`, `write_summary`, `write_markdown`, `growth_fit`.

## Errors and number types

A failed call raises a subclass of `VerifyError`.
`VerifyError` has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.

- `InvalidInputError` is also a `ValueError`.
- `NoValueError` is also an `ArithmeticError`.
- `FormatError` is also a `ValueError`.
- `IoError` is also an `OSError`.
- `NullPointerError` is also a `ValueError`.
- `PanicError` and `UnknownError` are also a `RuntimeError`.

The functions take Python `float` values. The `f32` forms convert the inputs to binary32.
Array arguments accept sequences. Text arguments accept `str`.
Integer results keep their full width.

## Accuracy

The test suite replays every function against fixtures from an independent exact model.
The result bits are equal to the bits of the Rust core.
The validation report lists the fixture rows and the largest measured error of each function.
It does not tell you how a function behaves on other inputs.
Read the [validation report](https://github.com/ricemath/ricemath-verify/blob/main/docs/validation-report.json)
and the [Python guide](https://github.com/ricemath/ricemath-verify/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate `ricemath-verify`.
The crate is on [crates.io](https://crates.io/crates/ricemath-verify).

## Licence

MIT OR Apache-2.0
