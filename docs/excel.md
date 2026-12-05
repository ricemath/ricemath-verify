# Excel add-in

## Status

The Office.js add-in in `excel/` is private. Nothing is published to AppSource or npm.
The XLL chain follows this Office.js chain; this add-in is not an XLL.
The Node checks do not need Excel. Sideloading in Excel is an owner check.

## Functions

The namespace is `VERIFY`: enter `=VERIFY.ABS_ERROR(1.5,1.75)` in a cell.
Calculations use double precision (`f64`) only. `PARSE_F32` and `WRITE_REPR_F32`
explicitly round to single precision, then return an Excel number or text through the double API.
Units below are relative to the data: expected and computed values must use the same units.
Ranges flatten in row order; matrix results spill into adjacent cells. Indices start at zero.

Whole `u64` counts and ULP distances span 0 through 18446744073709551615.
Supply digit text above 9007199254740991 (the largest exactly representable JavaScript integer).
Such large results return digit text too. Empty text represents an absent distance, tier or quantile.
For finite ranges, each element must be finite. Domain and overflow failures use the error mapping below.

The Rust column names the core function or method called through the wasm wrapper.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `VERIFY.CLASS` | `x`: Value in its own units; any double, including NaN and infinities. | `class` |
| `VERIFY.CLASS_MATCH` | `expected`: Expected value in its own units; any double, including NaN and infinities.; `got`: Computed value in the same units; any double, including NaN and infinities. | `class_match` |
| `VERIFY.ABS_ERROR` | `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `abs_error` |
| `VERIFY.REL_ERROR` | `expected`: Expected value in its own units; finite nonzero double.; `got`: Computed value in the same units; finite double. | `rel_error` |
| `VERIFY.ULP_DISTANCE` | `a`: Value in input units; any double.; `b`: Value in the same units; any double. | `ulp_distance` |
| `VERIFY.ULP_SIZE` | `x`: Value in input units; finite double. | `ulp_size` |
| `VERIFY.PARSE_F64` | `text`: Number text in core grammar; infinities and NaNs accepted. | `parse_f64` |
| `VERIFY.PARSE_F32` | `text`: Number text in core grammar; infinities and NaNs accepted. | `parse_f32` |
| `VERIFY.PARSE_EXPECT` | `text`: Exact token: -, NoValue, InvalidInput:name, Format:positive-line or Io. | `parse_expect` |
| `VERIFY.LIST` | `text`: Verbatim text; - means an empty list.; `separator`: Unitless delimiter; comma or semicolon. | `list` |
| `VERIFY.WRITE_REPR_F64` | `x`: Value in input units; any double, including signed zeros, infinities and NaNs. | `write_repr_f64` |
| `VERIFY.WRITE_REPR_F32` | `x`: Value in input units, rounded to single precision; all values accepted. | `write_repr_f32` |
| `VERIFY.ULP_ERROR` | `oracle`: Reference in input units; finite double.; `got`: Computed value in the same units; finite double. | `ulp_error` |
| `VERIFY.SIGNED_ULP_ERROR` | `oracle`: Reference in input units; finite double.; `got`: Computed value in the same units; finite double. | `signed_ulp_error` |
| `VERIFY.MAX_ULP_ERROR` | `oracle`: Reference values in input units; nonempty range of finite doubles, row order.; `got`: Computed values in the same units; finite range of equal length, row order. | `max_ulp_error` |
| `VERIFY.X_BIN` | `axis`: Row [scale, lo, hi]; 0 linear, 1 log10; finite lo < hi, log lo > 0, linear span finite.; `bins`: Unitless whole bin count from 1 to 65536.; `x`: Value in axis units; any double. | `x_bin` |
| `VERIFY.ERROR_BIN` | `bins`: Unitless whole bin count from 3 to 66.; `ulps`: ULP steps from 0 to 2^64-1, digit text above 2^53; empty text means none. | `error_bin` |
| `VERIFY.MERGE_HISTOGRAMS` | `into`: Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; present 0 none, 1 distance.; `from`: Same layout and axis; finite increasing bounds, log lo > 0; u64 ULPs or digit text. | `Histogram::merge` |
| `VERIFY.HISTOGRAM_TOTAL` | `h`: Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1. | `Histogram::total` |
| `VERIFY.ERROR_QUANTILE` | `h`: Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1; outside excluded.; `num`: Unitless u64 quantile numerator, at most den; digit text accepted.; `den`: Unitless u64 quantile denominator, greater than zero; digit text accepted. | `Histogram::error_quantile` |
| `VERIFY.PARSE_TABLE` | `text`: Table text in core grammar; unitless lines. | `parse_table` |
| `VERIFY.READ_FILE` | `path`: File path as text; no unit. | `read_file` |
| `VERIFY.CHECK` | `tolerance`: Row [kind, a, b]; 0 abs a and rel b, finite and nonnegative; 1 ULPs a, u64 or digit text.; `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `Tolerance::check` |
| `VERIFY.FIRST_PASSING` | `tiers`: Rows [kind, a, b] as for CHECK, in tier order.; `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `first_passing` |
| `VERIFY.MIN_ABS` | `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `min_abs` |
| `VERIFY.MIN_REL` | `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `min_rel` |
| `VERIFY.GROWTH_FIT` | `sizes`: Sizes, unitless; finite positive doubles, row order.; `errors`: Errors in ULPs; finite nonnegative range of equal length, row order. | `growth_fit` |
| `VERIFY.WRITE_SUMMARY` | `w`: Unitless output marker; the text is returned and not written.; `score`: Three tolerance rows [kind, a, b], an axis row [scale, lo, hi], then case rows [index, input, expected, got]. | `write_summary` |
| `VERIFY.WRITE_MARKDOWN` | `w`: Unitless output marker; the text is returned and not written.; `title`: Report title as text.; `score`: Layout as for WRITE_SUMMARY. | `write_markdown` |
| `VERIFY.L2_NORM` | `x`: Values in input units; finite range, row order. | `l2_norm` |
| `VERIFY.L1_NORM` | `x`: Values in input units; finite range, row order. | `l1_norm` |
| `VERIFY.REL_L2_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `rel_l2_error` |
| `VERIFY.REL_MAX_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `rel_max_error` |
| `VERIFY.REL_L1_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `rel_l1_error` |
| `VERIFY.MAX_ABS_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `max_abs_error` |
| `VERIFY.MAX_ULP_DISTANCE` | `expected`: Expected values in input units; nonempty range, row order.; `got`: Computed values in the same units; range of equal length. | `max_ulp_distance` |

An axis is `[scale, lo, hi]`, with scale 0 linear or 1 log10, finite increasing bounds,
a finite linear span and positive log10 lower bound. `X_BIN` allows 1 through 65536 bins;
`ERROR_BIN` allows 3 through 66. Histogram operations use 4 input bins and 8 error bins.
A histogram range starts with an axis row, then sample rows `[x, ulps, present]`;
present is 0 (no distance) or 1. Histogram totals include outside inputs, while quantiles exclude them.
Merged counts spill as a column of 32 cells, input bin first, then error bin.

A tolerance row is `[0, abs, rel]` with finite nonnegative bounds, or `[1, ulps, 0]`.
`CHECK` consumes one row; `FIRST_PASSING` consumes tier rows in order.
A score range holds exactly three tolerance rows, one axis row, then
`[index, input, expected, got]` rows. Report functions return text; `w` is an ignored output marker
(use `""`). Growth fitting ignores zero errors and needs at least two distinct retained sizes.
Relative vector errors require a nonzero expected norm. Empty norm inputs produce zero;
paired error ranges must be nonempty and have equal length.

`CLASS` returns 0 NaN, 1 negative infinity, 2 negative normal, 3 negative subnormal,
4 negative zero, 5 positive zero, 6 positive subnormal, 7 positive normal, 8 positive infinity.
`CLASS_MATCH` requires matching signs for zeros and infinities and accepts NaN against NaN.
`PARSE_EXPECT` returns `[tag, name, line]`: tags 0 Value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io.
`X_BIN` returns `[kind, index]`: kinds 0 bin, 1 under, 2 over, 3 NaN.
`MAX_ULP_ERROR`, `MAX_ABS_ERROR` and `MAX_ULP_DISTANCE` return `[value, first index]`.
`PARSE_TABLE` returns `[columns, header lines, records]`; `LIST` returns a column of items.

## Errors

| Failure | Excel cell |
| --- | --- |
| `invalid_input`, including invalid integers or ranges | `#NUM!` |
| `no_value`, including a result overflow | `#NUM!` |
| `format`, `io`, `bad_call` and other wrapper errors | `#VALUE!` |

Hover over the error cell to read its message. The message includes the input name when present,
followed by the wrapper message, for example
`expected: invalid_input: must not be 0 for a relative error; use abs_error`.
The runtime creates a `CustomFunctions.Error` with the corresponding Office error code.
It has a `#N/A` factory mapping, but no current function maps a failure to that code.
`READ_FILE` has no host filesystem in wasm and returns `#VALUE!` (Io); it does not fetch a URL.
Unexpected JavaScript errors propagate rather than becoming wrapper errors.

## How it works

The manifest selects namespace `VERIFY` and a long-lived shared runtime page,
`excel/src/functions.html`. That page loads Office.js and the compiled `register.js` module.
On `Office.onReady`, registration fetches the wasm bytes beside the page, calls `load`,
passes the instance to `setEngine`, installs the Office error factory, and associates all 36 ids.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the
`@customfunction` JSDoc in `excel/src/functions.ts`; do not edit the generated file.
The JSON supplies descriptions, parameter names, types and matrix shapes to Excel.
The TypeScript adapters convert cell ranges and integer text to the JavaScript wrapper shapes.
The wrapper in `wasm/js/verify.js` calls `ricemath-verify-wasm` in `wasm/`, which calls the Rust core.
Numerical results come from Rust. The wasm module imports nothing; the runtime page loads Office.js
from its hosted URL. See [WebAssembly module](wasm.md) for the build and ABI.

## Build and sideload

Owner steps (not run by the gate as a sideload procedure):

1. Use Node 22 or later with TypeScript type stripping; install the host tools listed below.
   Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
2. Build the wasm module from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-verify-wasm --target wasm32-unknown-unknown
   ```

3. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   This compiles TypeScript, regenerates metadata, checks the manifest and copies the runtime
   resources. Build wasm first: otherwise the add-in build reports a skipped wasm copy.
4. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a certificate
   trusted by the browser and Excel. Keep the generated directory layout intact.
5. In Excel with CustomFunctionsRuntime and SharedRuntime 1.1 support, choose
   **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/manifest.xml`.
   Allow the runtime to load, then enter the example formulas below.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders, not a deployed service.
The page is `/excel/src/functions.html`, metadata is `/excel/generated/functions.json`,
and the wasm file is `/excel/src/ricemath_verify_wasm.wasm`.
The gate validates the local manifest subset and resource paths; the online
`office-addin-manifest validate target/excel/dist/manifest.xml` is a separate owner check,
not a gate step. No deployment or publication is part of these checks.

## Lint and tests

Owner installation of the shared host tools (outside the repository):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Put `~/.local/share/ricemath-js-tools/node_modules/.bin` on `PATH` for standalone commands.
`RICEMATH_JS_TOOLS` may select a different host prefix. There is no runtime npm dependency.
Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps are:

- Check generated `functions.json` against JSDoc (`functions-json --check`).
- Run strict `tsc --noEmit` for the adapters and tests, including imported example code where used.
- Check lint exceptions, ESLint with typescript-eslint strict rules, and Prettier for `excel/`.
- Check the local manifest (`check-manifest`).
- Run every `excel/tests/*.test.ts` with Node type stripping over the built wasm module and native
  fixture results; no Excel installation is needed.
- Build the add-in into `target/excel/dist`.

A lint exception must be `// eslint-disable-next-line <rule> -- <reason>`.
Every exception names its rule and gives its reason. Keep erasable TypeScript and Prettier formatting.
The gate runs offline and ends with `GATE GREEN` on success; it neither installs packages nor sideloads.
`docs.test.ts` checks the output below line by line, names the first differing document line,
checks that the source block equals the example file, and checks coverage of every generated id.
The other Excel tests check dispatch, errors, metadata, resources and fixture replay.
Each new documentation test runs in under one minute.

## Example

From the repository root, after building wasm:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm
```

The first argument names the module. Five formulas from different core modules produce numbers
printed with 12 significant digits; two more show error cells with their hover messages.
The example uses English Excel formula separators; `{3;4}` is a two-row column constant.
Excel's number format may display fewer digits than this table.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits) | Error message
=VERIFY.ABS_ERROR(1.5,1.75) | 0.250000000000
=VERIFY.ULP_SIZE(1) | 2.22044604925e-16
=VERIFY.L2_NORM({3;4}) | 5.00000000000
=VERIFY.ULP_ERROR(1,1) | 0.00000000000
=VERIFY.MIN_REL(4,5) | 0.250000000000
=VERIFY.REL_ERROR(0,1) | #NUM! | expected: invalid_input: must not be 0 for a relative error; use abs_error
=VERIFY.PARSE_TABLE("") | #VALUE! | format: missing column line
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/verify.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => unknown): void {
  try {
    const value = evaluate();
    const text = typeof value === "number" ? value.toPrecision(12) : String(value);
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    console.log(`${formula} | ${String(error.code)} | ${error.message}`);
  }
}

console.log("Formula | Cell value (12 significant digits) | Error message");
cell("=VERIFY.ABS_ERROR(1.5,1.75)", (): number => f.abs_error(1.5, 1.75));
cell("=VERIFY.ULP_SIZE(1)", (): number => f.ulp_size(1));
cell("=VERIFY.L2_NORM({3;4})", (): number => f.l2_norm([[3], [4]]));
cell("=VERIFY.ULP_ERROR(1,1)", (): number => f.ulp_error(1, 1));
cell("=VERIFY.MIN_REL(4,5)", (): number => f.min_rel(4, 5));
cell("=VERIFY.REL_ERROR(0,1)", (): number => f.rel_error(0, 1));
cell('=VERIFY.PARSE_TABLE("")', (): number[][] => f.parse_table(""));
```
