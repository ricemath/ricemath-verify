# C library

`ricemath-verify-capi` (directory `capi/`) exports 65 C functions: 31 pairs (`f64` and `_f32`) of the Rust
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
and a length counted in elements. Text is UTF-8 bytes and a length. The 62 operation functions return a
code and write their results through output pointers; the three helpers return their values directly.
The repr writer names are `rm_verify_write_repr_f64` and `rm_verify_write_repr_f32`.
The parser names are `rm_verify_parse_f64` and `rm_verify_parse_f32`.

## Codes and detail

`code & 255` is the kind: `RM_VERIFY_OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `FORMAT` 3, `IO` 4,
`NULL_POINTER` 5, `PANIC` 6, `UNKNOWN_ERROR` 7. `code >> 8` is the one-based position of the parameter at
fault, or 0 when none is named; the zero-based position is `code / 256 - 1`. The last parameter of each
function is `RmVerifyErrorDetail *detail` (caller-owned or `NULL`): the code, the presence bits
`RM_VERIFY_DETAIL_*` in `set`, the numbers `expected`, `found`, `index`, `expected_value`, `found_value`, and
the texts `field[32]` and `reason[128]`. Unset fields are zero. Success clears every detail field.
The texts are zero-terminated UTF-8, shortened at character boundaries when needed. The fixed helpers
`rm_verify_error_kind`, `rm_verify_error_kind_name` and `rm_verify_version` have no detail argument.

## Threads

The library stores no state; calls from different threads with different buffers do not interfere.

## Functions

The table names 31 operation pairs and three helpers. Each operation name below also has an `_f32`
variant, except the parser and repr writer pairs whose names are shown together. `T` means `double` for the first form
and `float` for the second. Structs with floating fields have corresponding `_f32` forms where the header
declares them. Arguments omit output pointers and the final optional `detail` pointer; outputs name the
values written through those pointers. Each operation also returns its code. Rust paths are relative to
`ricemath_verify`. See `capi/include/ricemath_verify.h` for the complete C types and pointer requirements.

| C function | Arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_verify_class` | `T x` | `int32_t` class tag 0..8 | `metric::class` |
| `rm_verify_class_match` | `T expected, got` | `int32_t` 0 or 1 | `metric::class_match` |
| `rm_verify_abs_error` | `T expected, got` | `T` | `metric::abs_error` |
| `rm_verify_rel_error` | `T expected, got` | `T` | `metric::rel_error` |
| `rm_verify_ulp_distance` | `T a, b` | `uint64_t`, `int32_t present` | `ulp::ulp_distance` |
| `rm_verify_ulp_size` | `T x` | `T` | `ulp::ulp_size` |
| `rm_verify_parse_f64`, `rm_verify_parse_f32` | UTF-8 `text, len` | `double` or `float` | `field::parse_f64`, `field::parse_f32` |
| `rm_verify_parse_expect` | UTF-8 `text, len` | `RmVerifyExpect` tag, borrowed name, line | `field::parse_expect` |
| `rm_verify_list` | UTF-8 `text, len`, Unicode scalar `separator`, slice buffer and capacity | borrowed `RmVerifyText` slices, written count | `field::list` |
| `rm_verify_write_repr_f64`, `rm_verify_write_repr_f32` | writer, context, `T x` | callback bytes, written count | `field::write_repr_f64`, `field::write_repr_f32` |
| `rm_verify_x_bin` | axis pointer, `bins`, `double x` | `RmVerifyXBin` tag and index | `histogram::x_bin` |
| `rm_verify_error_bin` | `bins`, `uint64_t ulps`, `int32_t present` | bin index | `histogram::error_bin` |
| `rm_verify_ulp_error` | `double oracle`, `T got` | `double` | `fractional::ulp_error` |
| `rm_verify_signed_ulp_error` | `double oracle`, `T got` | `double` | `fractional::signed_ulp_error` |
| `rm_verify_max_ulp_error` | `double *oracle, oracle_len`, `T *got, got_len` | `RmVerifyUlpMaximum` | `fractional::max_ulp_error` |
| `rm_verify_parse_table` | UTF-8 `text, len` | `RmVerifyTable` counts | `table::parse_table` |
| `rm_verify_read_file` | UTF-8 `path, len`, `buffer, capacity` | buffer bytes, `size_t` byte count | `table::read_file` |
| `rm_verify_check` | tolerance pointer, `T expected, got` | `int32_t` 0 or 1 | `tolerance::check` |
| `rm_verify_first_passing` | tolerance array `tiers, len`, `T expected, got` | `RmVerifyTier` | `tolerance::first_passing` |
| `rm_verify_min_abs` | `T expected, got` | `T` | `tolerance::min_abs` |
| `rm_verify_min_rel` | `T expected, got` | `T` | `tolerance::min_rel` |
| `rm_verify_growth_fit` | `T *sizes, sizes_len`, `T *errors, errors_len` | `RmVerifyGrowth` | `score::growth_fit` |
| `rm_verify_write_summary` | writer, context, score pointer | callback bytes, `size_t` byte count | `score::write_summary` |
| `rm_verify_write_markdown` | writer, context, UTF-8 `title, title_len`, score pointer | callback bytes, `size_t` byte count | `report::write_markdown` |
| `rm_verify_l2_norm` | `T *x, len` | `T` | `vector::l2_norm` |
| `rm_verify_l1_norm` | `T *x, len` | `T` | `vector::l1_norm` |
| `rm_verify_rel_l2_error` | `T *expected, expected_len`, `T *got, got_len` | `T` | `vector::rel_l2_error` |
| `rm_verify_rel_max_error` | `T *expected, expected_len`, `T *got, got_len` | `T` | `vector::rel_max_error` |
| `rm_verify_max_abs_error` | `T *expected, expected_len`, `T *got, got_len` | `RmVerifyAbsMaximum` | `vector::max_abs_error` |
| `rm_verify_rel_l1_error` | `T *expected, expected_len`, `T *got, got_len` | `T` | `vector::rel_l1_error` |
| `rm_verify_max_ulp_distance` | `T *expected, expected_len`, `T *got, got_len` | `RmVerifyDistanceMaximum` | `vector::max_ulp_distance` |
| `rm_verify_error_kind` | `int32_t code` | return: low-byte kind | C boundary helper |
| `rm_verify_error_kind_name` | `int32_t code` | return: static `const char *` | C boundary helper |
| `rm_verify_version` | none | return: static `const char *` | `VERSION` |

`parse_f32` already had its C export and is retained. The histogram aliases use the same
core types: double precision coordinates and endpoints, and integer ULP distances.
`present == 0` means no distance; any other value supplies the distance. List buffers hold
borrowed UTF-8 slices; keep input text alive and unchanged while using them. Capacity failures
leave both the slice buffer and count unchanged. No text terminator is added.

`merge_histograms`, `histogram_total`, and `error_quantile` are not exported: the core takes
private const-generic `Histogram<X, Y>` state. There is no public constructor from cell counts,
and a runtime-sized C mirror cannot be converted to that state through the public API.
A fixed-dimension or opaque-handle API requires an owner-selected contract; no histogram
formula or Rust layout assumption is added at the C boundary.

Array inputs are read-only. Text returned by the two string helpers remains library-owned. Writer
callbacks return 0 on success; a failed callback can leave a written prefix. File reads write bytes
without a terminator; insufficient capacity leaves the buffer and output count unchanged.

## Example

The program `capi/examples/example.c` prints the lines below. The gate builds it against the static and the
shared library and compares the output with the block.

<!-- expected output of capi/examples/example.c -->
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
