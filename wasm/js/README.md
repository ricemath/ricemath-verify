# @ricemath/verify

This package calculates how far a computed `f32` or `f64` value is from the expected value: ULP distance, absolute error, relative error, tolerance tiers, norms and error histograms.
The wrapper computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/verify
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, VerifyError } from '@ricemath/verify';

const m = await load(); // loads the packaged verify.wasm
console.log(m.f64.absError(1.5, 1.75)); // prints 0.25
console.log(m.f64.l2Norm([3, 4])); // prints 5
try {
  m.f64.parseF64('2.5x');
} catch (error) {
  if (error instanceof VerifyError) console.log(error.code, error.input); // prints invalid_input text
}
```

## Example (browser)

`load()` with no argument fetches the file `verify.wasm` from the folder of `verify.js`.
When a bundler moves the file, pass the bytes or a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/verify';

const bytes = await (await fetch('/assets/verify.wasm')).arrayBuffer();
const m = await load(bytes); // or: await load(await WebAssembly.compileStreaming(fetch('/assets/verify.wasm')))
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have these members.

| Member | One line |
| --- | --- |
| `call(name, args)` | Calls a function by name with argument slots. |
| `class`, `classMatch` | Give the class of a number, and tell if two classes are equal. |
| `absError`, `relError`, `minAbs`, `minRel` | Absolute and relative error of a result. |
| `ulpDistance`, `ulpSize` | ULP distance of two numbers, and the ULP size at a number. |
| `ulpError`, `signedUlpError`, `maxUlpError`, `maxUlpDistance` | ULP error against an oracle value, for one number or an array. |
| `maxAbsError`, `relL1Error`, `relL2Error`, `relMaxError` | Error of an array against an expected array. |
| `l1Norm`, `l2Norm` | Norms of an array. |
| `check`, `firstPassing` | Check a tolerance, and find the first tolerance tier that passes. |
| `growthFit` | Fit of the error growth against the size. |
| `parseF64`, `parseF32`, `parseExpect`, `parseTable`, `list`, `readFile` | Read text, tables and files. |
| `writeReprF64`, `writeReprF32`, `writeSummary`, `writeMarkdown` | Write numbers and score reports as text. |
| `errorBin`, `xBin`, `mergeHistograms`, `histogramTotal`, `errorQuantile` | Error histograms. |

The file `verify.d.ts` holds the types of all members. `STATUS` and `WASM_FILE` are also exported.

## Errors

A failed call throws `VerifyError`. It has `status` (the full status), `code` (the name of the status kind, such as `invalid_input` or `bad_call`), `input` (the name of the argument) and `reason`.
`STATUS` holds the kinds: `OK` 0 to `UNKNOWN_ERROR` 7, and `BAD_CALL` 100.
An argument list of more than 16,777,216 slots gives `BAD_CALL`.
A panic in the module is a `WebAssembly.RuntimeError`, not a `VerifyError`.

## Numbers and accuracy

Arguments and results are JavaScript numbers. A `u64` value, such as a ULP bound, a distance or a total, is a `bigint`.
The `f32` members round float arguments to `f32` in the module and return JavaScript numbers.
The module gives the same bits as the native Rust build.
Use one instance for each thread.

## Documentation

The functions, the argument rules and the status codes are in https://github.com/ricemath/ricemath-verify/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
