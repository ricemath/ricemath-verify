# C library

`ricemath-verify-capi` (directory `capi/`) exports 55 C functions: 26 pairs (`f64` and `_f32`) of the Rust
functions of `ricemath-verify`, plus `rm_verify_error_kind`, `rm_verify_error_kind_name` and
`rm_verify_version`. It is thin: it holds no formula of its own and returns the bits of the Rust result.
It is not published.

## Build and link

```text
cargo build --release -p ricemath-verify-capi
```

This writes `target/release/libricemath_verify_capi.a` (static) and `libricemath_verify_capi.so` (shared).

```text
cc -std=c99 -I capi/include prog.c target/release/libricemath_verify_capi.a -ldl -lpthread -lm
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_verify_capi -lm
```

For the shared library, set `LD_LIBRARY_PATH` to `target/release` when you run the program.

## Header

`capi/include/ricemath_verify.h` is made by `python3 -I tools/gen_capi.py`; the gate runs it with `--check`.
Do not edit it by hand.

## Names

The `f64` function is `rm_verify_<name>`; the `f32` function is `rm_verify_<name>_f32`. Arrays are a pointer
and a length counted in elements. Text is UTF-8 bytes and a length. Every function returns a code and writes
its result through an output pointer.

## Codes and detail

`code & 255` is the kind: `RM_VERIFY_OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `FORMAT` 3, `IO` 4,
`NULL_POINTER` 5, `PANIC` 6, `UNKNOWN_ERROR` 7. `code >> 8` is the one-based position of the parameter at
fault, or 0 when none is named; the zero-based position is `code / 256 - 1`. The last parameter of each
function is `RmVerifyErrorDetail *detail` (caller-owned or `NULL`): the code, the presence bits
`RM_VERIFY_DETAIL_*` in `set`, the numbers `expected`, `found`, `index`, `expected_value`, `found_value`, and
the texts `field` and `reason`. Unset fields are zero.

## Threads

The library stores no state; calls from different threads with different buffers do not interfere.

## Functions

See `capi/include/ricemath_verify.h` for each C signature. The Rust function of a pair is the name without
the prefix `rm_verify_` and without `_f32`, in the crate `ricemath_verify`. The outputs are the `out`
parameter (a value, a struct such as `RmVerifyUlpMaximum`, or a count) and `detail`.

## Example

The program `capi/examples/example.c` prints the lines below. The gate builds it against the static and the
shared library and compares the output with the block.

<!-- expected output of capi/examples/example.c -->
```text
```
