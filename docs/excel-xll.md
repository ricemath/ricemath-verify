# Excel XLL

## Which route

Use the [Office.js add-in](excel.md) on Excel for the web, Mac or Windows where
its required Office APIs exist. Use the XLL on Windows desktop when a local
add-in without a web server is preferred. Native calls can be faster on large
sheets. Both routes use the names `VERIFY.<ID>`:
**load only one route** in a workbook session. Their available functions and
array representations differ; see the tables in each guide.

## Functions

Enter a formula such as `=VERIFY.ABS_ERROR(1,1.25)`. Calculations use double
precision except `PARSE_F32`, which rounds to single precision and returns a
number through Excel's double interface. Values being compared must use the
same units. Relative errors, class tags, indices and counts are unitless;
ULP errors and distances use ULP units. Indices start at zero.

Numeric ranges flatten in row order and accept numeric cells, not text,
booleans, blanks or error cells. Array results are one row, spilling into
adjacent cells in Excel versions with dynamic arrays. Each input range and
output buffer is limited to 1048576 elements. Text arguments accept an Excel
string (converted from UTF-16 to UTF-8) or a numeric range of UTF-8 bytes
(whole numbers 0..255). File and report outputs are numeric UTF-8 byte rows,
not Excel strings; decode those bytes as UTF-8 to obtain the text.

All integer inputs and outputs use Excel doubles. Integers through
9007199254740991 are exact; larger counts or ULP distances may lose precision.
Unlike Office.js, this route does not accept decimal digit text for integer
arguments. ULP tolerance counts must be whole numbers in `[0, 2^64)` that are
representable by a double.

The C column names the operation called by the exported `xll_<name>` procedure;
see the [C API](c-api.md) for its output pointers and error detail.

| Excel name | Arguments with units; result | C function |
| --- | --- | --- |
| `VERIFY.CLASS` | `x` in input units, any double; class tag 0..8. | `rm_verify_class` |
| `VERIFY.CLASS_MATCH` | `expected, got` in the same units, any doubles; 0 or 1. | `rm_verify_class_match` |
| `VERIFY.ABS_ERROR` | Finite `expected, got` in the same units; absolute error in input units. | `rm_verify_abs_error` |
| `VERIFY.REL_ERROR` | Finite nonzero `expected`, finite `got` in the same units; nonnegative relative error. | `rm_verify_rel_error` |
| `VERIFY.ULP_DISTANCE` | `a, b` in the same units, any doubles; ULP steps, or `#NUM!` if absent. | `rm_verify_ulp_distance` |
| `VERIFY.ULP_SIZE` | Finite `x` in input units; ULP spacing in input units. | `rm_verify_ulp_size` |
| `VERIFY.PARSE_F64` | Numeric `text` in core grammar; double in input units. | `rm_verify_parse_f64` |
| `VERIFY.PARSE_F32` | Numeric `text` in core grammar; single rounded value in input units. | `rm_verify_parse_f32` |
| `VERIFY.ULP_ERROR` | Finite `oracle, got` in the same units; absolute fractional ULP error. | `rm_verify_ulp_error` |
| `VERIFY.SIGNED_ULP_ERROR` | Finite `oracle, got` in the same units; signed fractional ULP error. | `rm_verify_signed_ulp_error` |
| `VERIFY.MAX_ULP_ERROR` | Nonempty finite ranges `oracle, got` of equal length in the same units; `[ULP error, first index]`. | `rm_verify_max_ulp_error` |
| `VERIFY.PARSE_TABLE` | TSV `text`; `[column count, header line count, record count]`. | `rm_verify_parse_table` |
| `VERIFY.READ_FILE` | UTF-8 local `path`; row of file bytes, subject to buffer capacity. | `rm_verify_read_file` |
| `VERIFY.CHECK` | One `tolerance` row, `expected, got` in the same units; 0 or 1. | `rm_verify_check` |
| `VERIFY.FIRST_PASSING` | Range of `tiers`, `expected, got` in the same units; `[first tier index, present]`. | `rm_verify_first_passing` |
| `VERIFY.MIN_ABS` | Finite `expected, got` in the same units; smallest absolute tolerance in input units. | `rm_verify_min_abs` |
| `VERIFY.MIN_REL` | Finite nonzero `expected`, finite `got` in the same units; smallest relative tolerance. | `rm_verify_min_rel` |
| `VERIFY.GROWTH_FIT` | Equal-length finite ranges `sizes, errors`, at least two pairs, positive sizes and errors; `[log2 exponent, intercept]`, unitless. | `rm_verify_growth_fit` |
| `VERIFY.WRITE_SUMMARY` | Packed `score` as below; summary as UTF-8 bytes. | `rm_verify_write_summary` |
| `VERIFY.WRITE_MARKDOWN` | UTF-8 `title`, packed `score`; markdown as UTF-8 bytes. | `rm_verify_write_markdown` |
| `VERIFY.L2_NORM` | Finite range `x` in input units; Euclidean norm in input units. | `rm_verify_l2_norm` |
| `VERIFY.REL_L2_ERROR` | Nonempty finite equal-length ranges `expected, got` in the same units; relative Euclidean error. | `rm_verify_rel_l2_error` |
| `VERIFY.REL_MAX_ERROR` | Nonempty finite equal-length ranges `expected, got` in the same units; relative maximum error. | `rm_verify_rel_max_error` |
| `VERIFY.MAX_ABS_ERROR` | Nonempty finite equal-length ranges `expected, got` in the same units; `[absolute error in input units, first index]`. | `rm_verify_max_abs_error` |
| `VERIFY.L1_NORM` | Finite range `x` in input units; sum of magnitudes in input units. | `rm_verify_l1_norm` |
| `VERIFY.REL_L1_ERROR` | Nonempty finite equal-length ranges `expected, got` in the same units; relative L1 error. | `rm_verify_rel_l1_error` |
| `VERIFY.MAX_ULP_DISTANCE` | Nonempty equal-length ranges `expected, got` in the same units; `[ULP steps, first index]`. | `rm_verify_max_ulp_distance` |
| `VERIFY.MERGE_HISTOGRAMS` | Two packed 4x8 histograms `into, from` with equal axes; 35 counts (32 cells row by row, then under, over, nan). | `rm_verify_merge_histograms` |
| `VERIFY.HISTOGRAM_TOTAL` | Packed 4x8 histogram `hist`; total count of all cells plus under, over and nan. | `rm_verify_histogram_total` |
| `VERIFY.ERROR_QUANTILE` | Packed 4x8 histogram `hist`, whole numbers `num, den`; `[first error bin, present]`. | `rm_verify_error_quantile` |

| `VERIFY.VERSION` | No inputs; core version as UTF-8 byte values. | `rm_verify_version` |
| `VERIFY.WRITE_REPR_F64` | Scalar double; shortest round-trip text as UTF-8 byte values. | `rm_verify_write_repr_f64` |
| `VERIFY.PARSE_EXPECT` | UTF-8 text; `[kind, line, name bytes...]`. Kinds: value 0, NoValue 1, InvalidInput 2, Format 3, Io 4. | `rm_verify_parse_expect` |
| `VERIFY.ERROR_BIN` | `bins, distance, present`; distance is decimal digit text or UTF-8 digit bytes, so all uint64 values are exact; returns the zero-based error bin. | `rm_verify_error_bin` |
| `VERIFY.X_BIN` | Axis range `[kind, lo, hi]`, bin count, input; returns `[kind, index]` with bin 0, under 1, over 2, NaN 3. | `rm_verify_x_bin` |

`CLASS` tags are 0 NaN, 1 negative infinity, 2 negative normal, 3 negative
subnormal, 4 negative zero, 5 positive zero, 6 positive subnormal, 7 positive
normal, 8 positive infinity. `CLASS_MATCH` matches NaN against NaN and requires
the same sign for zeros and infinities. Nonzero finite expected values require
a finite computed value. Excel cells cannot represent every IEEE special value;
the harness also exercises these cases directly through the exports.

A tolerance row is `[kind, abs, rel, ulps]`: kind 0 means AbsRel, kind 1 means
Ulps. `abs` uses input units; `rel` is unitless; `ulps` counts ULP steps. AbsRel
bounds must be finite and nonnegative. `CHECK` takes exactly four cells;
`FIRST_PASSING` takes successive groups of four. Its `present` is 0 for no
passing tier and 1 otherwise; ignore the index when absent.

A packed score flattens three tolerance rows (12 cells), then
`[axis kind, lo, hi]`, then zero or more `[index, input, expected, got]` groups.
Axis kind is 0 linear or 1 log10; finite endpoints satisfy `lo < hi`, the
linear span must be finite, and a log10 lower endpoint must be positive.
`input` uses axis units; `expected, got` share the units used by absolute
tolerances. Each case index is a nonnegative whole number. This layout serves
both summary and markdown functions. It is distinct from the Office.js score
matrix. Relative vector errors require a nonzero expected norm; empty norm
inputs yield zero. Growth fitting also requires distinct log2 sizes.

A packed histogram flattens `[axis kind, lo, hi]` (3 cells), then zero or more
`[x, ulps, present]` groups. `present` is 0 for no distance (None) or 1 for a
present ULP distance. When `present` is 1, `ulps` must be a whole number in
`[0, 2^64)` that is representable by a double. `MERGE_HISTOGRAMS` returns 35
counts in one row; `ERROR_QUANTILE` returns `[bin, present]` with `present` 0
for None and 1 for a present bin.

## Errors

| Failure | Excel result |
| --- | --- |
| Core invalid input or no finite result, including overflow | `#NUM!` |
| No ULP distance for a scalar pair | `#NUM!` |
| Range coercion, byte conversion, malformed packed arguments or table format | `#VALUE!` |
| File I/O, capacity or other C API failures | `#VALUE!` unless their core kind is invalid input or no value |

The XLL returns the cell error code only; it does not attach the C error detail
or Office.js hover messages. Unlike the wasm route, `READ_FILE` reads the local
filesystem with the permissions of Excel. It does not fetch a URL.

## Install

The XLL in `excel-xll/` supports **64-bit Excel for Windows only**. It is not
signed and is not published. The add-in is never code-signed. Build it from a
checkout of this repository.

### Build

For the XLL steps the host needs `x86_64-w64-mingw32-gcc` (mingw-w64), the Rust
`x86_64-pc-windows-gnu` target, and wine. Build the static C library
with this command:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-verify-capi
```

It obtains the native link libraries with `cargo rustc --print native-static-libs`
and cross-links `excel-xll/src/xll.c` with `-shared -static-libgcc`, the static
C library and those native libraries. The output is
`target/xll/ricemath_verify.xll`. The emulated TLS runtime is linked into the
XLL so Excel need not supply MinGW runtime DLLs. The build has no signing step
or certificate placeholder.

### Unblock and load

Do these steps by hand on your computer:

1. Copy `ricemath_verify.xll` to a trusted folder under your control. Use the
   64-bit file with 64-bit Excel for Windows.
2. Before adding a downloaded file, right-click that XLL in File Explorer,
   choose **Properties**, tick **Unblock**, then choose **Apply** and **OK**.
   If Unblock is absent, Windows has no download block to clear for that file.
3. In Excel, choose **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, choose **Go**, then **Browse** and select the XLL. Enable
   its checkbox. Close the Office.js route before using these `VERIFY` names.
4. Enter `=VERIFY.ABS_ERROR(1,1.25)` and confirm the result is `0.25`.

The add-in is **not signed** and is **never code-signed**. Windows
SmartScreen or Excel may warn about an unsigned add-in. Unblock clears the
file's download mark; it does not sign the file or override an organization's
Excel add-in policy. Use the organization's approved procedure
if policy prevents loading it.

## The declarations

`excel-xll/src/xll_abi.h` contains our own interface declarations written from
the public reference for the Excel C API. No Microsoft SDK file is in the tree
or fetched by the build. The public documentation's CC-BY-4.0 licence and Learn
terms are recorded in `PROVENANCE.md`; the declarations are own text, not SDK
code, and the project uses its MIT OR Apache-2.0 licence.

The compile-time size checks pin 64-bit pointers, two-byte UTF-16 code units,
32-byte `XLOPER12` and its tag at offset 24. Unused union members stay opaque.
These checks catch layout drift in the supported x64 interface; they do not
claim compatibility with 32-bit Excel or another platform.

## Example

The harness prints three exported UDF results from metric, ULP and vector
modules, then an invalid relative-error call. Numeric values use 12 significant
digits (`%.12g`); braces denote the numeric row passed to `L2_NORM`. This block
is the example output, before the harness's replay and final status lines.

<!-- expected output of the XLL harness example -->
```text
VERIFY.ABS_ERROR(1, 1.25) = 0.25
VERIFY.ULP_SIZE(1) = 2.22044604925e-16
VERIFY.L2_NORM({3, 4}) = 5
VERIFY.REL_ERROR(0, 1) = #NUM!
```

## Technical notes

These notes are for people who maintain the library.

### Build and gate

Run from the repository root, with the gate's host tools installed:

```sh
nice -n 10 tools/gate.sh
```

The gate builds the static C library with the command in the Build section.
The test executable is `target/xll/harness.exe`. Missing XLL compiler, target
or wine produces a `SKIPPED` message for the corresponding optional gate
steps; that is not an XLL test pass. The gate uses a C harness under wine and
does not install an add-in in Excel; it does not measure speed.

### Lint and tests

The XLL gate uses C11, optimization `-O2`, and these gcc warning flags:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck with
`--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11 -D_WIN64`. Exceptions must name the check and reason:
`// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`. The document test is included from
`harness.c`, so its gcc and clang-tidy checks run with the existing gate sources.

The harness checks registration of every UDF, callback failures, direct C
parity, errors and fixture replay through the exported functions. The gate
produces `target/xll/fixture_results.tsv` with the native wasm fixture-results
example and runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_verify.xll target/xll/fixture_results.tsv tests/fixtures
```

The private wine prefix is `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml`, avoiding managed runtime and HTML installation prompts.
No Excel installation is needed for these checks. Successful completion of the
whole gate ends with `GATE GREEN`.

`excel-xll/tests/docs.c` checks exactly one function-table entry per registered
Excel id, rejects unfinished text, and compares the example below line by line,
printing the first differing line with its document line number. To run only
this document check after building, from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_verify.xll --docs docs/excel-xll.md
```

