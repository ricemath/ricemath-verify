# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` builds the crate `ricemath-verify-wasm` as a WebAssembly module with a
plain C ABI. It has no import and no `wasm-bindgen`.
## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | The module `wasm/` with the numbered call exports and this document | done |
| 2 | The JavaScript wrapper | done |
| 3 | The gate step with the types check and the fixture replay | done |
| 4 | The document and the example | done |

## Install from npm

```sh
npm install @ricemath/verify
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/verify

## Build from source

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-verify-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm`.
The build uses no `wasm-bindgen` or JavaScript package installation.

## Use from Node

Use Node 22 or later. From the repository root, run:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm
```

The example reads the path from `process.argv[2]`, reads the module bytes with
`node:fs/promises` and passes them to `load` from `wasm/js/verify.js`.
Use the returned `f64` or `f32` object to call members; failed calls throw `VerifyError`
with `status`, `code`, `input` and `reason`. The wrapper API and argument shapes are listed below.

## Rules

- Use one instance per thread. Its argument buffer, result buffer and error detail belong to that instance
  and are replaced by later calls; do not share an instance between concurrent callers.
- The WebAssembly import list is empty (`[]`); `load` instantiates it with `{}`. The wrapper itself has no
  imports or network access. The Node example imports `node:fs/promises` and the local wrapper.
- The `f32` form rounds float arguments to f32 in the module and returns their results in JavaScript
  numbers. Counts, indices and u64 bit slots keep their ABI meaning; the parsing and formatting exceptions
  are listed under Value rules below.
- An argument list may contain at most 16,777,216 f64 slots, including encoded text and slice prefixes.
  A larger list gives `BAD_CALL` (100). U64 values use `bigint` in the wrapper to preserve all bits.
- A panic traps and appears as a `WebAssembly.RuntimeError`; it is not a `VerifyError` status.
- The JavaScript package `@ricemath/verify` is on npm.

## Module ABI

Every argument and result is an f64 slot. The host writes the argument list into the module memory,
calls one numbered function and reads the result list.

Call order:

1. `rm_verify_wasm_args(count)` sizes the argument list and returns its address (0 above 16777216 values).
2. The host writes `count` f64 values at that address.
3. `rm_verify_wasm_call(function)` (f64 form) or `rm_verify_wasm_call_f32(function)` (each float argument is rounded to f32) returns the status.
4. `rm_verify_wasm_result_ptr()` and `rm_verify_wasm_result_len()` give the result list (empty after an error).
5. `rm_verify_wasm_error_ptr()` gives the address of the detail record of the last call.

Other exports: `rm_verify_wasm_function_count`, `rm_verify_wasm_function_name(function)`,
`rm_verify_wasm_status_name(status)` and `rm_verify_wasm_version`. Each name or version is a terminated
UTF-8 string; its address is 0 for an unknown function.

Record layout: the detail record is `RmVerifyErrorDetail` of the C library (`capi/`, see `docs/c-api.md`).

Status codes: 0 is success; a core error gives the C code of the C library; 100 (`bad_call`,
`RM_VERIFY_WASM_BAD_CALL`) is a wrong argument count, an unknown function number or a list above
16777216 values.

Value rules:

- An integer wider than 53 bits (`u64` values such as ULP bounds, distances and totals) travels as its bit pattern in an f64 slot (`f64::from_bits`). A count, an index or a bin number is the plain number.
- Text is a list of byte values, one f64 slot per UTF-8 byte, and it is the rest of the list. A text result has the same form.
- A slice is the rest of the list; where two slices meet, a length prefix gives the length of the first.
- A tolerance is 4 slots: kind (0 `AbsRel`, 1 `Ulps`), abs, rel, ulps bits. An axis is 3 slots: kind (0 linear, 1 log10), lo, hi. A histogram (4 by 8) is an axis, a sample count and per sample x, ULP bits and a present flag. A score is 3 tolerances, an axis and then per case index, input, expected, got.
- `parse_f64` always parses an f64 and `parse_f32` an f32, in both forms. `write_repr_f32` rounds its argument to f32. `read_file` uses the Rust core; on a host with no file system it gives an `Io` error.

Function numbers, arguments and results (T is f64 or f32 by the call):

| No | Name | Arguments | Result |
| --- | --- | --- | --- |
| 0 | class | x | class tag 0..8 |
| 1 | class_match | expected, got | 0 or 1 |
| 2 | abs_error | expected, got | value |
| 3 | rel_error | expected, got | value |
| 4 | ulp_distance | a, b | distance bits, present |
| 5 | ulp_size | x | value |
| 6 | parse_f64 | text | value |
| 7 | ulp_error | oracle (f64), got | value |
| 8 | signed_ulp_error | oracle (f64), got | value |
| 9 | max_ulp_error | n, oracle (n), got | value, index |
| 10 | parse_table | text | columns, header lines, records |
| 11 | read_file | path text | text |
| 12 | check | tolerance, expected, got | 0 or 1 |
| 13 | first_passing | expected, got, tolerances | tier, present |
| 14 | min_abs | expected, got | value |
| 15 | min_rel | expected, got | value |
| 16 | growth_fit | n, sizes (n), errors | exponent, intercept |
| 17 | write_summary | score | text |
| 18 | write_markdown | title length, title, score | text |
| 19 | l2_norm | x | value |
| 20 | l1_norm | x | value |
| 21 | rel_l2_error | n, expected (n), got | value |
| 22 | rel_max_error | n, expected (n), got | value |
| 23 | max_abs_error | n, expected (n), got | value, index |
| 24 | rel_l1_error | n, expected (n), got | value |
| 25 | max_ulp_distance | n, expected (n), got | distance bits, index |
| 26 | list | separator code, text | per item: length, bytes |
| 27 | parse_expect | text | tag 0..4 (2: name bytes follow; 3: line follows) |
| 28 | parse_f32 | text | value |
| 29 | write_repr_f64 | x | text |
| 30 | error_bin | bins, ulps bits, present | bin |
| 31 | x_bin | axis, bins, x | kind (0 bin, 1 under, 2 over, 3 nan), index |
| 32 | write_repr_f32 | x | text |
| 33 | merge_histograms | histogram, histogram | 32 cells as bits |
| 34 | histogram_total | histogram | total bits |
| 35 | error_quantile | num bits, den bits, histogram | bin, present |

Functions 0 to 25 are the export lines of the C library in order. Functions 26 to 35 have no C export
yet; their call uses the Rust core directly.

## JavaScript wrapper

The folder `wasm/js/` holds `verify.js` (ES module for Node 22 and browsers, JSDoc types, no import, no
network), `verify.d.ts` (hand-written declarations) and `package.json` (`@ricemath/verify`, private).
The wrapper computes nothing: every number comes from the module.

Exports of `verify.js`:

- `STATUS`: frozen object with the C kinds (`OK` 0 to `UNKNOWN_ERROR` 7) and `BAD_CALL: 100`.
- `VerifyError extends Error`: `status` (full status), `code` (kind name, such as `invalid_input` or `bad_call`), `input` (the detail field: the argument name) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns exactly `version`, `exports`, `functionNames`, `f64` and `f32`.

A function number is found by its name in `functionNames`; the wrapper has no table of numbers. Each
precision object has `call(name, args)` and one member per function. `call` takes the argument slots (a
`bigint` is a bit pattern) and returns a `Float64Array` copy of the result list; an unknown name throws
status 100 and makes no call. The memory views are made again after each export call, because the memory can
grow. A failed call throws `VerifyError`. A result struct is a frozen object.

Member table (all members are in `f64` and `f32`; the member is made from one table in `verify.js`):

| Member | Function | Arguments | Result |
| --- | --- | --- | --- |
| `class` | class | x | tag 0..8 |
| `classMatch` | class_match | expected, got | boolean |
| `absError` `relError` `minAbs` `minRel` | abs_error, rel_error, min_abs, min_rel | expected, got | number |
| `ulpDistance` | ulp_distance | a, b | `bigint` or `null` |
| `ulpSize` | ulp_size | x | number |
| `parseF64` `parseF32` | parse_f64, parse_f32 | text | number |
| `ulpError` `signedUlpError` | ulp_error, signed_ulp_error | oracle, got | number |
| `maxUlpError` `maxAbsError` | max_ulp_error, max_abs_error | oracle or expected (array), got (array) | `{value, index}` |
| `parseTable` | parse_table | text | `{columns, headerLines, records}` |
| `readFile` | read_file | path | string |
| `check` | check | tolerance, expected, got | boolean |
| `firstPassing` | first_passing | expected, got, tiers | number or `null` |
| `growthFit` | growth_fit | sizes, errors | `{exponent, intercept}` |
| `writeSummary` `writeMarkdown` | write_summary, write_markdown | (title,) score | string |
| `l2Norm` `l1Norm` | l2_norm, l1_norm | x (array) | number |
| `relL2Error` `relMaxError` `relL1Error` | rel_l2_error, rel_max_error, rel_l1_error | expected, got (arrays) | number |
| `maxUlpDistance` | max_ulp_distance | expected, got (arrays) | `{distance, index}` |
| `list` | list | separator, text | array of strings |
| `parseExpect` | parse_expect | text | `{tag, name?, line?}` |
| `writeReprF64` `writeReprF32` | write_repr_f64, write_repr_f32 | x | string |
| `errorBin` | error_bin | bins, ulps or `null` | bin |
| `xBin` | x_bin | axis, bins, x | `{kind, index}` |
| `mergeHistograms` | merge_histograms | into, from | 4 rows of 8 `bigint` cells |
| `histogramTotal` | histogram_total | h | `bigint` |
| `errorQuantile` | error_quantile | num, den, h | bin or `null` |

A tolerance is `{abs, rel}` or `{ulps}`, an axis is `{scale: 'linear' | 'log10', lo, hi}`, a histogram is
`{axis, samples: [{x, ulps}]}` and a score is `{tiers, axis, cases: [{index, input, expected, got}]}`.

```js
import { readFile } from 'node:fs/promises';
import { load, VerifyError } from './wasm/js/verify.js';

const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm'));
console.log(m.version, m.f64.absError(1.5, 1.75), m.f32.relError(1.5, 1.75));
try {
  m.f64.parseF64('x');
} catch (e) {
  if (e instanceof VerifyError) console.log(e.status, e.code, e.input);
}
```

## Tests and proof of equal bits

Given Node and `wasm32-unknown-unknown`, when `tools/gate.sh` runs, then
`wasm/tests/check-types.mjs` checks value exports, declarations, all precision members and the private,
dependency-free package; `wasm/tests/replay.mjs` checks all 8,182 fixture rows across 36 functions.
The native `wasm/examples/fixture_results.rs` validates fixture error tokens and writes `R` records (type, function number, case, argument bits, result bits, status, detail field), then `END <count>`.
FFT rows call `max_abs_error` with oracle output as expected and input as got, including length errors;
this scores those vectors without running a transform. Every float slot uses 16 hex digits, including NaNs.
The four `read_file` paths in exact.tsv expect Io on WebAssembly; native file contents are still emitted.
Replay checks zero imports, END count, function coverage and three named members against numbered calls.
Given a missing Node or target, when the gate runs, then this step prints `SKIPPED:` and continues.
Removed `Functions.class` and exchanged wasm32 `rel_error` arguments each made its script fail;
both deliberate mutations were restored. Each script runs in under one minute.

## Example

The program `wasm/js/example.mjs` calls five members from different core modules and prints one
invalid-input error. Every reported number comes from the module. The gate compares its output with
this block.

<!-- expected output of wasm/js/example.mjs -->
```text
f32.absError = 0.25
f64.ulpDistance = 1
f64.l2Norm = 5
f64.parseF64 = 2.5
f64.errorBin = 2
error: status=257 code=invalid_input input=text reason=invalid f64 text
```

Given Node and the target, when the gate runs the example, then its output equals this block.
Given a changed number in this block, when the example step runs, then the comparison fails.
