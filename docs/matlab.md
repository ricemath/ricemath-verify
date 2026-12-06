# MATLAB and Octave

## Status

The directory `matlab/` holds a MEX gateway over the C library, generated wrapper functions in the
package `ricemath.verify` and an Octave package `ricemath-verify`. None of them is published; there is
no File Exchange upload. The gate builds and tests the Octave form only. The MATLAB form is not run by the gate.

## Build with Octave

From the repository root:

```sh
cargo build --offline --locked --release -p ricemath-verify-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_verify_mex.mex
```

Then add the folders to the path in Octave:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make the package, run `build_pkg` from `matlab/pkg/` and install the tarball:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempdir(), 'target/matlab/ricemath_verify_mex.mex');
pkg('install', '-local', tarball);
pkg('load', 'ricemath-verify');
```

`build_pkg(out_dir, mex_file)` writes a staging folder and `ricemath-verify-<version>.tar.gz` under
`out_dir` and nothing into the repository.

## Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_verify_capi.a -output ricemath_verify_mex
```

The gate does not run this line: there is no MATLAB licence on the build host. `checkcode` is an owner step (D54).

## API

Each function is `ricemath.verify.<name>`. The C export is `rm_verify_<name>`; the `_f32` export is used
for `single` input and the result is `single`, except where the table says double. Inputs are full real
arrays of `double` or `single`; singleton dimensions broadcast. Slice functions take vectors.
Text arguments are char rows and text results are uint8 columns.

| Function | C export | MATLAB call | Result |
|---|---|---|---|
| `class` | `rm_verify_class` | `ricemath.verify.class(x)` | int32 class code |
| `class_match` | `rm_verify_class_match` | `ricemath.verify.class_match(expected, got)` | int32 flag |
| `abs_error` | `rm_verify_abs_error` | `ricemath.verify.abs_error(expected, got)` | number |
| `rel_error` | `rm_verify_rel_error` | `ricemath.verify.rel_error(expected, got)` | number |
| `ulp_distance` | `rm_verify_ulp_distance` | `ricemath.verify.ulp_distance(a, b)` | struct `out` (uint64), `present` (int32) |
| `ulp_size` | `rm_verify_ulp_size` | `ricemath.verify.ulp_size(x)` | number |
| `parse_f64` | `rm_verify_parse_f64` | `ricemath.verify.parse_f64(text)` | number |
| `parse_f32` | `rm_verify_parse_f32` | `ricemath.verify.parse_f32(text)` | single number |
| `ulp_error` | `rm_verify_ulp_error` | `ricemath.verify.ulp_error(oracle, got)` | number (double) |
| `signed_ulp_error` | `rm_verify_signed_ulp_error` | `ricemath.verify.signed_ulp_error(oracle, got)` | number (double) |
| `max_ulp_error` | `rm_verify_max_ulp_error` | `ricemath.verify.max_ulp_error(oracle, got)` | struct `value`, `index` |
| `parse_table` | `rm_verify_parse_table` | `ricemath.verify.parse_table(text)` | table struct |
| `read_file` | `rm_verify_read_file` | `ricemath.verify.read_file(path)` | uint8 column |
| `check` | `rm_verify_check` | `ricemath.verify.check(tolerance struct, expected, got)` | int32 flag |
| `first_passing` | `rm_verify_first_passing` | `ricemath.verify.first_passing(tolerance struct array, expected, got)` | struct `value`, `present` |
| `min_abs` | `rm_verify_min_abs` | `ricemath.verify.min_abs(expected, got)` | number |
| `min_rel` | `rm_verify_min_rel` | `ricemath.verify.min_rel(expected, got)` | number |
| `growth_fit` | `rm_verify_growth_fit` | `ricemath.verify.growth_fit(sizes, errors)` | struct `exponent`, `intercept` |
| `write_summary` | `rm_verify_write_summary` | `ricemath.verify.write_summary(score struct)` | uint8 column |
| `write_markdown` | `rm_verify_write_markdown` | `ricemath.verify.write_markdown(title, score struct)` | uint8 column |
| `l2_norm` | `rm_verify_l2_norm` | `ricemath.verify.l2_norm(x)` | number |
| `l1_norm` | `rm_verify_l1_norm` | `ricemath.verify.l1_norm(x)` | number |
| `rel_l2_error` | `rm_verify_rel_l2_error` | `ricemath.verify.rel_l2_error(expected, got)` | number |
| `rel_max_error` | `rm_verify_rel_max_error` | `ricemath.verify.rel_max_error(expected, got)` | number |
| `max_abs_error` | `rm_verify_max_abs_error` | `ricemath.verify.max_abs_error(expected, got)` | struct `value`, `index` |
| `rel_l1_error` | `rm_verify_rel_l1_error` | `ricemath.verify.rel_l1_error(expected, got)` | number |
| `max_ulp_distance` | `rm_verify_max_ulp_distance` | `ricemath.verify.max_ulp_distance(expected, got)` | struct with the largest distance and its index |
| `version` | `rm_verify_version` | `ricemath.verify.version()` | char row, the core version |
| `error_kind` | `rm_verify_error_kind` | `ricemath.verify.error_kind(code)` | int32 kind number |
| `error_kind_name` | `rm_verify_error_kind_name` | `ricemath.verify.error_kind_name(code)` | char row |

Two output forms exist. `result = f(...)` throws an error whose identifier is `ricemath:verify:<kind>`
(`invalid_input`, `no_value`, `format`, `io`). `[result, err] = f(...)` never throws for a C status: the
result is `[]` and `err` is a struct with `status`, `kind_name`, `message` and the detail fields
(`field`, `reason`, and `index` where the C detail has one).

## Bits

Results are bit-exact copies of the C results. A `double` result is the `double` of the C library; a `single`
call uses the `_f32` export and returns `single`. Integer results keep their width (`uint64`, `int32`).

## Lint and tests

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) checks every `.m` file under `matlab/`.
- The gateway C file `matlab/src/mex_core.c` passes `gcc -fanalyzer`, `clang-tidy` and `cppcheck`.
- `python3 -I tools/matlab/gen_mex.py --check` checks that the generated files match the C header.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` and replays the fixtures against the Rust results.
- A test file is an empty function followed by `%!test` blocks; the gate runs them with Octave `test`.

## Example

```matlab
% EXAMPLE Typical calls of the ricemath-verify functions.
% Copyright (c) 2026 Kevin J. Rice

fprintf('ulp_size(1) = %.12g\n', ricemath.verify.ulp_size(1));
fprintf('abs_error(1, 3.5) = %.12g\n', ricemath.verify.abs_error(1, 3.5));
fprintf('l2_norm([3 4]) = %.12g\n', ricemath.verify.l2_norm([3, 4]));
worst = ricemath.verify.max_abs_error([1, 2, 3], [1, 2.5, 3]);
fprintf('max_abs_error: value = %.12g, index = %d\n', worst.value, worst.index);
fprintf('ulp_size(single(1)) = %.12g\n', ricemath.verify.ulp_size(single(1)));
[value, err] = ricemath.verify.ulp_size(Inf);
fprintf('error: empty = %d, kind = %s, field = %s\n', isempty(value), err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
ulp_size(1) = 2.22044604925e-16
abs_error(1, 3.5) = 2.5
l2_norm([3 4]) = 5
max_abs_error: value = 0.5, index = 1
ulp_size(single(1)) = 1.19209289551e-07
error: empty = 1, kind = invalid_input, field = x
```
