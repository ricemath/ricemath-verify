SVERIF definitions of done, written from the inputs only, 2026-12-26, base 482ede85b4b2f42f67488306690cdcb933e9516a

## Input limits

- Read: PLAN.md (sections "Scope of release 0.1", "Design points" G1-G13, "Sources and validation routes", "Rows", "Later, not in 0.1", "Not measured or not done in the seed"), PROVENANCE.md, all 18 files of spec/, the `pub use`/`pub mod` lines of src/lib.rs, the function lines of capi/include/ricemath_verify.h, and file-name lists of wasm/, go/, python/.
- The upstream sources (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, Python 3.14.4, IEEE 754-2019) were not opened. No network was tried. The IEEE 754 text is not on the machine and PROVENANCE.md marks it `read: none`. Upstream names come from the spec fields and PLAN.md. SKIPPED: upstream public-function lists of mpmath, numpy and scipy modules. The crate has no single upstream module: it is a scoring core, so D1.9 compares the crate with the PLAN.md scope list and with the spec `functions` fields instead.
- Disclosure: a line-filtered search of the Go sources (`grep '^func [A-Z]'`) also printed the names (not the bodies) of Go test functions, and one search of src/solar.rs and src/steam.rs printed their doc comments. No test body, oracle body or function body was read. The tests were not run.
- Python ctypes functions are built at run time (`factory` in python/pyrmathverify/_functions.py), so their list was not read; D5.4 checks it with a command. The pyo3 and wasm function lists were not read for the same reason.
- No reference value is typed in this file. Every check that needs a value draws it from the oracle (route O) or upstream (route X) at check time.

Check kinds: CMD = a command and its output; ORC = a fresh oracle point not in tests/fixtures/; PROP = a property test over drawn points; READ = a read of the named text.
Classes added: D8 (conservation, closure, round trips and identities).

## D1 Scope complete

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D1.1 | `ulp` has `ulp_distance` and `ulp_size`, generic over `f32` and `f64`, with the signatures of spec/ulp.yaml. | PLAN.md scope table; spec/ulp.yaml `signatures` | CMD: compile a probe calling both with `f32` and `f64` |
| D1.2 | `metric` has `Class`, `class`, `class_match`, `abs_error`, `rel_error` for `f32` and `f64`. `Class` has nine variants. | PLAN.md scope table, G5; spec/metric.yaml, spec/metric_rel.yaml | CMD: probe; READ: count variants of `Class` in the public docs |
| D1.3 | `tolerance` has `Tolerance` (with `AbsRel { abs, rel }` and `Ulps(n)`), `check`, `first_passing`, `min_abs`, `min_rel`. | PLAN.md G6; spec/tolerance.yaml, spec/tolerance_min.yaml | CMD: probe for `f32` and `f64` |
| D1.4 | `histogram` has `Axis` (Linear, Log10), `XBin` (Bin, Under, Over, Nan), `x_bin`, `error_bin`, `Histogram<X, Y>`, `merge_histograms`, `histogram_total`, `error_quantile`. | PLAN.md G8; spec/histogram.yaml, spec/histogram_merge.yaml | CMD: probe |
| D1.5 | `table` has `Table`, `Records`, `Record`, `parse_table`, and `read_file` only with feature `std`. | PLAN.md scope table, G2; spec/table.yaml | CMD: `cargo build --no-default-features` has no `read_file`; default build has it |
| D1.6 | `field` has `parse_f64`, `parse_f32`, `Expect`, `parse_expect`, `List`, `list`, `write_repr_f64`, `write_repr_f32`. | PLAN.md scope table; spec/field.yaml, spec/repr_f32.yaml | CMD: probe |
| D1.7 | `vector` has `l2_norm`, `rel_l2_error`, `rel_max_error`, `max_abs_error`, `l1_norm`, `rel_l1_error`, `max_ulp_distance`, for `f32` and `f64`. | PLAN.md G12; spec/vector.yaml, spec/vector_max.yaml, spec/vector_l1.yaml | CMD: probe |
| D1.8 | `fractional` has `ulp_error`, `signed_ulp_error`, `max_ulp_error`. `score` has `Score`, `write_summary`, `growth_fit`. `report` has `write_markdown`. | PLAN.md scope table, G9, G10, G13; spec/fractional*.yaml, spec/score*.yaml, spec/report.yaml | CMD: probe |
| D1.9 | Every name in the `functions` field of the 18 spec files exists as a public item of the module in the `module` field. | spec/*.yaml `functions`, `module` | CMD: script that extracts both and diffs them (empty diff) |
| D1.10 | Every public item of every module is in a spec file or in the PLAN.md scope table. Any public item in neither is a finding. | PLAN.md scope table; spec/*.yaml | CMD: `cargo doc` item list diffed against the spec lists |
| D1.11 | Finding to check: the scope table does not name `signed_ulp_error`, `max_ulp_error`, `merge_histograms`, `histogram_total`, `error_quantile`, `min_abs`, `min_rel`, `l1_norm`, `rel_l1_error`, `max_ulp_distance`, `growth_fit`, `write_repr_f32`. Spec files name them. Each must be public and documented. A scope table that omits them is a doc finding, not a code finding. | spec/fractional_signed.yaml, histogram_merge.yaml, tolerance_min.yaml, vector_l1.yaml, score_growth.yaml, repr_f32.yaml vs PLAN.md scope table | READ + CMD: probe |
| D1.12 | The root re-exports in src/lib.rs hold every public function of the scope table. Spec-only functions that are not re-exported at the root (D1.11 list) are reachable by their module path. | src/lib.rs `pub use` lines; PLAN.md row ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | CMD: probe with `ricemath_verify::<name>` and with `ricemath_verify::<module>::<name>` |
| D1.13 | `pub mod solar` and `pub mod steam` are in src/lib.rs but in no spec file and not in the scope table. PLAN.md lists solar position and steam tables only under "Later, not in 0.1". Each module must hold no public function, or the function must be named in a spec file. | src/lib.rs `pub mod` lines; PLAN.md "Later, not in 0.1" | CMD: `cargo doc` item list of the two modules |
| D1.14 | The error type `Error` is `#[non_exhaustive]` and has `InvalidInput { name, reason }`, `NoValue`, `Format { line, reason }`, and `Io` (feature `std`). `Float` is sealed and implemented for `f32` and `f64` only. | PLAN.md G1, G2 | CMD: external crate probe: a `match` without wildcard fails to compile; an `impl Float for u8` fails to compile |
| D1.15 | No `todo!`, `unimplemented!`, stub error text or `status: planned` remains in src/, spec/, capi/, wasm/, go/, python/. | task text D1; spec/*.yaml `status` | CMD: `grep -rn 'todo!\|unimplemented!\|status: planned'`; `grep '^status' spec/*.yaml` shows only `implemented` |
| D1.16 | `VERSION` equals the `Cargo.toml` version (0.1.2 on the base; PLAN.md header still says 0.1.0, a doc finding). | PLAN.md header | CMD: `cargo metadata` against `ricemath_verify::VERSION` |
| D1.17 | PLAN.md "Later, not in 0.1" items (JSON fixture format, Rust target runners, growth fits over N, Python harness package, report pages, V2 and V3 reports) are absent from the public API, except `growth_fit` (see D1.11). | PLAN.md "Later, not in 0.1"; spec/score_growth.yaml | READ: public item list; any other match is a finding |

## D2 Formula correct

Tolerance rule for D2: the tolerance the spec states. Where a spec says "compared as exact text" or exact integers, the check is exact. SVERIF-2 draws fresh points with `tools/oracle` (route O) and with numpy, scipy or the Python standard library (route X) at the pinned versions.

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D2.1 | `ulp_distance(a, b)` equals the count of values between `a` and `b` on the ordered line, with `+0` and `-0` one point, for fresh random `f32` and `f64` pairs (near and wide). | spec/ulp.yaml `formula`, G4 | ORC route O; route X: `math.nextafter` or `numpy.nextafter` steps for distances up to 64 |
| D2.2 | `ulp_size(x)` equals `2^(max(e, emin) - p + 1)` and equals `math.ulp(x)` (f64) or `numpy.spacing(x)` (f32) for fresh finite points. | spec/ulp.yaml; G4 | ORC route O and X |
| D2.3 | `class(x)` equals the numpy class tests (zero, subnormal, normal, infinite, NaN, with sign) for fresh bit patterns. | spec/metric.yaml `formula`, G5 | ORC route X |
| D2.4 | `class_match(expected, got)` follows the G5 rule table for fresh pairs: NaN needs NaN; infinity or zero needs the same bits; finite nonzero needs a finite value. | G5; spec/metric.yaml | ORC route O; truth table |
| D2.5 | `abs_error(e, g)` equals `|g - e|` rounded once in the type: the numpy float32 or float64 result, bit for bit. | spec/metric.yaml; G5 | ORC route X (numpy arithmetic) and route S (mpmath at the type precision) |
| D2.6 | `rel_error(e, g)` is within `2 eps` of the exact `|g - e| / |e|`, including the halves path that the formula names for an overflowing difference. | G5; spec/metric_rel.yaml | ORC route O (`Fraction`), error bound `2 eps` of the type |
| D2.7 | `check` with `AbsRel` passes exactly when `(got - expected).abs() <= abs + rel * expected.abs()` in the type, one rounding per operation, as numpy float32 or float64 evaluates it. | G6; spec/tolerance.yaml | ORC route X on cases at, below and above the bound |
| D2.8 | `check` with `Ulps(n)` passes exactly when `ulp_distance <= n`. | G6 | ORC route O; PROP |
| D2.9 | `first_passing(tiers, e, g)` returns the index of the first tier for which `check` is true, and `None` when none is. | G6 | PROP against `check` on drawn tier lists |
| D2.10 | `min_abs(e, g)` equals `|g - e|` in the type. `min_rel(e, g)` is the smallest finite `r >= 0` whose rounded product `r * |e|` is at least `d`; the value before it fails. | spec/tolerance_min.yaml `formula` | ORC route O: step to the previous float and test both sides |
| D2.11 | `x_bin` equals `floor(t * bins)` clamped to `0..=bins-1` with `t = (x - lo) / (hi - lo)` (Linear) or the log10 form (Log10), and returns `Under`, `Over`, `Nan` outside the axis. | G8; spec/histogram.yaml | ORC route O (mpmath 50 digits for log10); route X (numpy) |
| D2.12 | `error_bin(bins, ulps)`: 0 for 0, `min(bit length of d, bins - 2)` for `d > 0`, `bins - 1` for `None`. | G8; spec/histogram.yaml `formula` | ORC route O: exact integer model, all bit lengths |
| D2.13 | `merge_histograms` adds cell by cell and saturates at `u64::MAX`. `histogram_total` is the sum of all cells and saturates. | spec/histogram_merge.yaml | ORC integer model; PROP |
| D2.14 | `error_quantile(h, num, den)` is the first cumulative error bin with count `>= max(1, ceil(num * n / den))`, over cells inside the axis, with exact `u128` arithmetic. | spec/histogram_merge.yaml `formula` | ORC integer model on fresh histograms |
| D2.15 | `parse_f64` and `parse_f32` equal Python `float()` and `numpy.float32(text)` for fresh decimal texts, including ties at the rounding midpoint (ties to even). | G11; spec/field.yaml | ORC route X |
| D2.16 | `write_repr_f64(x)` equals Python `repr(x)` for fresh `f64`. `write_repr_f32(x)` writes the shortest text that parses back to the same `f32`, in fixed notation for `-4 < p <= 16`, else `d.ddde+XX`. | G11; spec/field.yaml, spec/repr_f32.yaml | ORC route X: `repr(float)`; for f32, `str(numpy.float32)` digits |
| D2.17 | `parse_table` splits lines at `\n`, removes one `\r`, treats `#` lines before the column line as the header and later `#` lines as comments, and gives each record the field count of the column line. | G7; spec/table.yaml `formula` | ORC route O: Python model on drawn texts |
| D2.18 | `list(text, sep)` splits at `,` or `;` and treats `-` as the empty list. `parse_expect` decodes `-`, `NoValue`, `Io`, `InvalidInput:<name>`, `Format:<line>`. | G11; spec/field.yaml `formula` | ORC route O: Python model |
| D2.19 | `l2_norm` equals the exact l2 norm within `2 eps` of the type (route O at 50 digits) and equals `numpy.linalg.norm` within the spec tolerance, on fresh vectors at scales `1e-300`, 1 and `1e300` (`1e-36` and `1e36` in `f32`). | G12; spec/vector.yaml | ORC route O and X |
| D2.20 | `rel_l2_error`, `rel_max_error`, `max_abs_error` equal the spec formulas on fresh vectors. `max_abs_error` returns the first index of a tie. | spec/vector.yaml, spec/vector_max.yaml | ORC route O and X |
| D2.21 | `l1_norm` is the index-order sum of `|v_i|`. `rel_l1_error` is `L1(rounded got - expected) / L1(expected)`. `max_ulp_distance` is the largest `ulp_distance` with the first index. | spec/vector_l1.yaml `formula` | ORC route O |
| D2.22 | `ulp_error(oracle, got)` equals `|got - oracle| / u` with `u` the ULP of the type of `got` at `|oracle|`. `signed_ulp_error` has the sign of `got - oracle`. `max_ulp_error` is the largest `ulp_error` with the first index. | G13; spec/fractional*.yaml `formula` | ORC route O (`Fraction`); route X (`math.ulp`, `numpy.spacing`) |
| D2.23 | `growth_fit(sizes, errors)` returns slope and intercept of the least-squares line of `log2(error)` against `log2(size)`, within the spec tolerance of `numpy.polyfit` in degree 1 on fresh data. | spec/score_growth.yaml `formula` | ORC route X |
| D2.24 | `Score` per case keeps: class match, first passing tier, largest ULP distance and largest absolute error with first index, histogram cell. | G9; spec/score.yaml `formula` | ORC route O: Python model on fresh case lists |
| D2.25 | `write_summary` and `write_markdown` write the layout of the module docs; floats are in the Python `repr` form. | G10; spec/score.yaml, spec/report.yaml | READ the layout in the docs, then CMD: diff against a Python writer on a fresh score |

## D3 Edges

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D3.1 | Every function that takes a float, for each of 0, `-0`, negative, `NaN`, `+inf`, `-inf`, the smallest subnormal, the largest subnormal, the smallest normal, `MAX`, in `f32` and `f64`, returns the documented result or the documented error, and never panics. | task text D3; G3 | CMD: table-driven probe over all pub functions |
| D3.2 | `ulp_distance` returns `None` for any NaN, for one infinity, and for infinities of opposite sign; `Some(0)` for equal infinities. | G4 | CMD: probe on all NaN payloads of both types (quiet, signaling, negative) |
| D3.3 | `ulp_distance(-MAX, MAX)` fits in `u64` and equals twice the bit pattern of `MAX`, in `f32` and in `f64`. `ulp_distance(0, -0)` is 0. | G4; spec/ulp.yaml `range_note` | ORC route O |
| D3.4 | `ulp_size` of `+-0` is the smallest subnormal; at the largest subnormal and the smallest normal it equals the smallest subnormal; at `MAX` it is finite; for NaN and infinity it returns `InvalidInput` with name `x`. | G4; spec/ulp.yaml `range_note` | ORC route O, X (`math.ulp`) |
| D3.5 | `abs_error` and `rel_error` return `InvalidInput` named `expected` first, then `got`, for NaN or infinite input, in the order of the signature. | G3; spec/metric.yaml `range_note` | CMD: probe with both arguments bad |
| D3.6 | `rel_error` with expected 0 returns `InvalidInput` named `expected`. `rel_error(MAX, -MAX)` takes the halves path and returns a finite value or `NoValue` as the spec says. | G5; spec/metric_rel.yaml | CMD: probe; compare with route O |
| D3.7 | `abs_error(MAX, -MAX)` returns `NoValue` in `f32` and `f64` (the error is above `MAX`). | spec/metric.yaml `range_note` | CMD: probe |
| D3.8 | `f32` loss: for an `f32` input pair whose difference overflows `f32` but not `f64`, the `f32` function returns `NoValue` and the same `f64` function returns a value. | task text D3 | CMD: probe on `+-3e38` |
| D3.9 | `check` with `abs` or `rel` NaN, infinite or below 0 returns `InvalidInput` named `abs` or `rel` (in that order); an empty `tiers` slice returns `InvalidInput` named `tiers`. | spec/tolerance.yaml `range_note` | CMD: probe |
| D3.10 | `check` with expected 0, `abs = 0`, `rel > 0` returns `InvalidInput` named `expected` (typed rule). With NaN or infinite values the result follows `class_match`. | G6; spec/tolerance.yaml `formula` | CMD: probe |
| D3.11 | A tolerance at the edge of a tier passes at the bound and fails one ULP above it, for `AbsRel` and for `Ulps(n)` with `n = 0`, `1` and `2^63`. | PLAN.md "Hard cases"; spec/tolerance.yaml `range_note` | ORC route O |
| D3.12 | `x_bin` on each axis end: `x = lo` is bin 0; `x = hi` is the last bin (clamped); `x` just below `lo` is `Under`; just above `hi` is `Over`; NaN is `Nan`. | G8; spec/histogram.yaml `range_note` | ORC route O at `nextafter` points |
| D3.13 | Axis and bin limits: Linear with `lo >= hi`, non-finite `lo` or `hi`, or `hi - lo` not finite; Log10 with `lo <= 0`; `bins = 0` or `bins > 65536` all return `InvalidInput`. `error_bin` with `bins < 3` or `bins > 66` returns `InvalidInput`. | spec/histogram.yaml `range_note` | CMD: probe on each bound and each side |
| D3.14 | Log10 axis from `5e-324` to `1e308` bins values without error, and the bin of `5e-324` is 0. | PLAN.md "Hard cases"; spec/histogram.yaml `range_note` | ORC route O (mpmath 50 digits) |
| D3.15 | `merge_histograms` with unequal axes returns `InvalidInput` and leaves `into` unchanged. `error_quantile` rejects `den = 0` first, then `num > den`; it excludes outside counts; it returns `None` for an empty histogram. | spec/histogram_merge.yaml `range_note` | CMD: probe; compare `into` before and after |
| D3.16 | Saturation: merge or total with a cell at `u64::MAX` gives `u64::MAX`, not a wrap. | spec/histogram_merge.yaml `formula` | CMD: probe |
| D3.17 | `parse_f64` and `parse_f32`: signs, `+0`, `-0`, subnormal and overflow edges (overflow gives infinity as core `str::parse` does), `inf`, `infinity`, `nan` in any case, and the empty text, all follow core `str::parse`. The 34 refused texts of the fixtures are refused. | G11; spec/field.yaml `range_note` | ORC route X: Python `float()` agrees on the accepted set |
| D3.18 | `parse_table`: CRLF lines, no final line end, empty text, only header lines, empty or repeated column names, short and long records return the documented result or `Format { line }` with the right line number. | G7; spec/table.yaml `range_note` | CMD: probe; ORC Python model for the line numbers |
| D3.19 | `read_file` on a missing path returns `Io`; on non-UTF-8 content it returns an error and does not panic. | G2; spec/table.yaml | CMD: probe |
| D3.20 | Vector functions: empty input returns `InvalidInput`; a NaN or infinite entry returns `InvalidInput`; unequal lengths return `InvalidInput` (the name the spec gives for the pair); the names are checked in the order `x`, `expected`, `got`. | spec/vector.yaml `range_note` | CMD: probe |
| D3.21 | `rel_l2_error` and `rel_max_error` with all-zero `expected` return `InvalidInput`. | spec/vector.yaml `range_note` | CMD: probe |
| D3.22 | `l2_norm([MAX, MAX])` returns `NoValue` (the norm is above `MAX`); `l2_norm` of `1e300` entries and of subnormal entries is finite and correct (no square overflows or underflows). | G12; PLAN.md "Hard cases" | ORC route O |
| D3.23 | `l1_norm` or `rel_l1_error` with an overflowing sum or quotient returns `NoValue`. Signed zeros in `max_ulp_distance` count as one point. | spec/vector_l1.yaml `range_note` | CMD: probe |
| D3.24 | `ulp_error`, `signed_ulp_error`, `max_ulp_error`: NaN or infinite `oracle` or `got` returns `InvalidInput` named `oracle` then `got`; `|oracle| > T::MAX` returns `InvalidInput oracle`; a result above `f64::MAX` returns `NoValue`; at `oracle = 0` the unit is the smallest subnormal of `T`. | G13; spec/fractional.yaml, spec/fractional_signed.yaml `range_note` | CMD: probe; ORC route O |
| D3.25 | `max_ulp_error` with empty `oracle` returns `InvalidInput oracle`; with `got` of another length returns `InvalidInput got`. | spec/fractional_signed.yaml `range_note` | CMD: probe |
| D3.26 | `growth_fit` checks in this order: `sizes` length >= 2 and finite positive entries, `errors` length equal and finite positive, then sizes not all equal. A non-finite result returns `NoValue`. | spec/score_growth.yaml `range_note` | CMD: probe on each branch |
| D3.27 | `Score` with 0 cases writes a summary and a report without panic. Cases with NaN, infinities, signed zeros, relative-only tiers at expected 0, inputs outside the axis and NaN inputs are counted once each. | spec/score.yaml `range_note` | CMD: probe; D8.4 sum check |
| D3.28 | Writers (`write_repr_f64`, `write_repr_f32`, `write_summary`, `write_markdown`) return the writer error unchanged when the writer fails at any output position. | spec/repr_f32.yaml `range_note`; G10 | CMD: failing writer with a budget from 0 up to the output length |
| D3.29 | Every variant of `Error` can be reached by a public call: `InvalidInput` (D3.5), `NoValue` (D3.7), `Format` (D3.18), `Io` (D3.19). | G2 | CMD: one call per variant, printed with its name |
| D3.30 | Regime switches named by PLAN.md and specs: `rel_error` normal path and halves path meet at the overflow boundary with no jump larger than `2 eps`; `ulp_size` is continuous across the subnormal and normal edge; `write_repr_f64` switches from fixed to exponent notation at `p = 16` and `p = -4`; `error_bin` switches to the clamp at `bins - 2`. | G4, G5, G8, G11 | ORC route O and X at the switch points |
| D3.31 | Same input in `f32` and `f64` where the input is exact in both (for example small integers) and the exact result is exact in both gives the same value (cast) from every function that returns a unit-free float (an error, a ratio or a norm). A function whose result is a size in the unit of the type, such as `ulp_size`, is excluded. Where a spec requires rounding, the result equals the correctly rounded exact value in each type. | task text D3 | PROP |

## D4 Properties

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D4.1 | `ulp_distance` is symmetric and is 0 only for equal bit patterns or two zeros. | spec/ulp.yaml route P | PROP |
| D4.2 | `ulp_distance` grows by exactly 1 per next-up step across `-0`/`+0`, the subnormal edge, a binade edge and `MAX`. | spec/ulp.yaml route P | PROP over each edge |
| D4.3 | Triangle inequality: `ulp_distance(a, c) <= ulp_distance(a, b) + ulp_distance(b, c)` for finite values. | field (metric on an ordered line) | PROP |
| D4.4 | `ulp_size(x)` equals the step from `|x|` to its next value (equal to `nextafter(|x|) - |x|`), except at `MAX`; it is non-decreasing in `|x|`. | spec/ulp.yaml route P | PROP |
| D4.5 | `abs_error` is symmetric in its two arguments and is 0 for equal values (including `0` and `-0`). | G5 | PROP |
| D4.6 | `rel_error` is invariant under a scale by a power of two that does not overflow or underflow. | G5; spec/metric_rel.yaml route P | PROP |
| D4.7 | `abs_error` is invariant under a sign flip of both arguments. | field | PROP |
| D4.8 | `check` with `Ulps(n)` is monotone in `n`: passing at `n` implies passing at `n + 1`. `AbsRel` is monotone in `abs` and in `rel`. | G6 | PROP |
| D4.9 | `min_abs(e, g)` is accepted by `check` with `AbsRel { abs: min_abs, rel: 0 }`; any `abs` below it is rejected. `min_rel(e, g)` is accepted with `AbsRel { abs: 0, rel: min_rel }`; the previous float is rejected. Equal inputs give positive zero. | spec/tolerance_min.yaml | PROP |
| D4.10 | `x_bin` is non-decreasing in `x` inside the axis. `error_bin` is non-decreasing in `ulps`, with `None` last. | G8 | PROP |
| D4.11 | `error_quantile` is non-decreasing in `num / den`; at `num = den` it is the last non-empty cell. | spec/histogram_merge.yaml | PROP |
| D4.12 | `merge_histograms` is commutative and associative when no cell saturates. | spec/histogram_merge.yaml route P | PROP |
| D4.13 | `l2_norm` is homogeneous (`norm(k v) = |k| norm(v)` for a power of two `k`), invariant under permutation within `2 eps`, and `norm(v) >= max |v_i|`. | spec/vector.yaml route P | PROP |
| D4.14 | `l1_norm(v) >= l2_norm(v) >= max |v_i|` within rounding for finite vectors that do not overflow. | field (norm equivalence) | PROP |
| D4.15 | `rel_l2_error(e, e)`, `rel_max_error(e, e)`, `rel_l1_error(e, e)` are 0 for a vector `e` that is not all zero. | spec/vector*.yaml | PROP |
| D4.16 | `ulp_error(x, x)` is 0 for `x` exactly in `T`. `signed_ulp_error` changes sign when `got - oracle` changes sign, and `ulp_error = |signed_ulp_error|`. | spec/fractional*.yaml | PROP |
| D4.17 | `growth_fit` on points `error = c * size^p` returns slope `p` within the spec tolerance; scaling every error by `k` moves only the intercept by `log2(k)`. | spec/score_growth.yaml | ORC route X plus PROP |
| D4.18 | `parse_f64(repr(x)) = x` for every finite `f64`; `parse_f32(repr32(x)) = x` for every finite `f32`. | G11; spec/field.yaml route P | PROP (see D8.1) |

## D5 Bindings agree

Surfaces present on the base: C (capi/), wasm (wasm/), Go pure (go/), Python ctypes (python/pyrmathverify/), pyo3 (python/pyo3/). Per D5 of the task, a binding absent from the base, or a function an open binding row will add, is not a finding.

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D5.1 | C: capi/include/ricemath_verify.h declares, for each function of D1 that the Rust crate makes public, one `rm_verify_<name>` for `f64` and one `rm_verify_<name>_f32` (for example `rm_verify_ulp_distance`, `rm_verify_class`, `rm_verify_abs_error`, `rm_verify_x_bin`, `rm_verify_check`, `rm_verify_write_markdown`, `rm_verify_growth_fit`), plus `rm_verify_error_kind`, `rm_verify_error_kind_name`, `rm_verify_version`. | capi/include/ricemath_verify.h function lines | CMD: `grep -c 'rm_verify_'` and a diff of the name set against D1.9 names |
| D5.2 | C error mapping: every function returns a code with `code & 255` = kind and `code >> 8` = one-based position of the parameter at fault. Kinds are OK 0, INVALID_INPUT 1, NO_VALUE 2, FORMAT 3, IO 4, NULL_POINTER 5, PANIC 6, UNKNOWN_ERROR 7. Each Rust `Error` variant maps to its kind (InvalidInput to 1, NoValue to 2, Format to 3, Io to 4). | header comment and `#define` lines | CMD: C probe that triggers D3.5, D3.7, D3.18, D3.19 and prints the code; `rm_verify_error_kind_name` text for 0 to 7 |
| D5.3 | C: a null required pointer returns `RM_VERIFY_NULL_POINTER` with the parameter position, and a null `detail` is allowed. No export panics across the boundary. | header comment (Detail paragraph) | CMD: C probe with each pointer null in turn |
| D5.4 | Python ctypes: `python/pyrmathverify` exposes each function of D5.1 (the `f64` and `f32` forms), `__init__.pyi` lists the same names, and it raises a typed error for each kind of D5.2. | python/pyrmathverify/*.py, `.pyi` | CMD: `python -I -c` set diff of `dir(pyrmathverify)` and the D5.1 names; one raise per kind |
| D5.5 | pyo3: `python/pyo3` exposes the same function set as D5.4 and maps the same four error kinds to Python exceptions. | python/pyo3/src/lib.rs, errors.rs, functions.rs | CMD: build with the pyo3 build tool if present; set diff of exported names; one raise per kind. If the build tool is absent, record SKIPPED |
| D5.6 | wasm: the module exports the call table (`rm_verify_wasm_call`, `rm_verify_wasm_call_f32`, `rm_verify_wasm_function_count`, `rm_verify_wasm_function_name`, `rm_verify_wasm_status_name`, `rm_verify_wasm_version`); the function names it lists equal the D5.1 set; wasm/js/verify.js exposes `STATUS` with the eight kinds and `VerifyError`; wasm/js/verify.d.ts types every function. | wasm/src/lib.rs `extern "C"` lines; wasm/js/ | CMD: Node script reading `rm_verify_wasm_function_name` for every index; diff against D5.1 |
| D5.7 | Go: package `go/` exposes `UlpDistance`, `NewClass`, `ClassMatch`, `AbsError`, `RelError`, `UlpSize`, `Check`, `FirstPassing`, `MinAbs`, `MinRel`, `NewXBin`, `ErrorBin`, `MergeHistograms`, `HistogramTotal`, `ErrorQuantile`, `ParseF64`, `ParseF32`, `ParseExpect`, `NewList`, `WriteReprF64`, `WriteReprF32`, `UlpError`, `SignedUlpError`, `MaxUlpError`, `GrowthFit`, `NewScore`, `WriteSummary`, `WriteMarkdown`, the vector functions and the table functions; the name list is compared with D1.9. | go/*.go exported `func` lines | CMD: `grep -h '^func [A-Z]' go/*.go` excluding `_test.go`, then set diff against the D1.9 names (camel-cased) |
| D5.8 | Go error mapping: the Go error type distinguishes InvalidInput, NoValue, Format, Io, and carries `name`, `reason` and `line` where the Rust error does. Go has no `unsafe` and no cgo. | go/errors.go; PLAN.md "Go pure" | CMD: `grep -rn 'import "C"\|unsafe' go/` is empty; probe per kind |
| D5.9 | Each binding returns, for fresh route O points (D2.1 to D2.22), the same value as the Rust crate: exact for integers and text, within the route tolerance of the spec for floats. | task text D5; spec `validation` routes | ORC: one batch of points sent to all five bindings and to Rust; diff |
| D5.10 | Each binding replays tests/fixtures/ (exact.tsv, values.tsv) within the route tolerances, using the shared table format, with no row skipped. | task text D5; tests/fixtures/MANIFEST | CMD: each binding's replay command; compare the row count with the TSV record count |
| D5.11 | `f32` entry points narrow the argument exactly: a double that is not exact in `f32` is not accepted by a `_f32` function through a silent round in any binding (the binding takes `float`, not `double`). | header lines with `float` parameters | READ: signatures in all five bindings |
| D5.12 | The version string of each binding equals the Rust crate version, or the binding documents its own version. | capi `rm_verify_version`; wasm `rm_verify_wasm_version`; Go and Python manifests | CMD: print and compare |
| D5.13 | A C callback `RmVerifyWriter` returns 0 for success; callback failure gives the C `Io` kind. Go writer errors propagate unchanged, including short writes. Wasm and Python return writer output as text and expose no caller-supplied writer callback. | capi/include/ricemath_verify.h; go/field.go; binding call signatures | CMD: tests/sverif.rs d5_13_c_callback_failure_gives_io_and_go_passes_the_error_through; go TestWriterErrorsPropagate |

## D6 Docs

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D6.1 | Every public item (function, type, constant, variant) has a doc comment; `cargo doc` with `-D missing_docs` is clean. | task text D6 | CMD: `RUSTDOCFLAGS='-D missing_docs' cargo doc --no-deps` |
| D6.2 | Each public function doc states the unit (or "none"), the valid range, a citation and the f32 rule. | task text D6; spec `range_note`, `citations` | READ: one doc per function; list of gaps |
| D6.3 | The f32 rule (owner decision D45) is stated per function: formulas with published f64 coefficients compute in f64 and round once; general algorithms and types use the caller's number type. For this crate every function is a general algorithm, so each must say it computes in the caller's type, except `ulp_error` family and `growth_fit` where the spec names f64 sums and `libm::log2`, rounded to `T`. | spec/score_growth.yaml `range_note`; spec/fractional.yaml | READ |
| D6.4 | Each public function has one doc example that compiles and runs. | task text D6 | CMD: `cargo test --doc` passes; count of examples >= count of public functions |
| D6.5 | Every spec `citations` entry has `source`, `work`, `locator`, `read`. Entries with `read: none` have locator `missing` (PLAN.md "Not measured"). No doc says a library or a function is "verified" or "correct". | spec/*.yaml `citations`; PLAN.md C12 | CMD: script on the YAML; `grep -rni 'verified' src/ docs/ README.md` lists only measured facts |
| D6.6 | Every error name that the docs list for a function (`InvalidInput x`, ...) matches the name the function returns (D3.5 to D3.26). | spec `range_note` vs behaviour | CMD: probe vs doc text |
| D6.7 | Each binding has docs that list every function and one example that runs (docs/c-api.md, docs/wasm.md, docs/python.md, go/doc.go, go/README.md). | PLAN.md rows C-LIBRARY, WASM, VERIFY-PYTHON | CMD: run each example; compare listed names with D5.1 |
| D6.8 | README and docs do not name a build machine, a development branch or an absolute path. | task text limits | CMD: `grep` for `/home/`, `/root/`, `C:\\` and branch prefixes |
| D6.9 | PLAN.md still calls the C library, wasm, Go and Python later in places (task text D5). Each such sentence is listed as a doc finding, not a code finding. | PLAN.md "Scope cuts", "Later" | READ |

## D7 Tests mean what they say

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D7.1 | Fixture rows come from the generators in tools/oracle (routes O and X) and not from the crate: no tool under tools/oracle imports or calls the crate. | PLAN.md "Fixture rule"; PROVENANCE.md | CMD: `grep -rn 'ricemath' tools/oracle/` shows no call into the crate |
| D7.2 | tests/fixtures/MANIFEST lists every file of tests/fixtures/ with a hash, and the hashes match. | tests/fixtures/MANIFEST | CMD: hash check |
| D7.3 | Every fixture header names its route (O, S, X) and its generator. A fixture row with `x = -` has no independent package, as PLAN.md says (table, tokens, lists, score, report). | PLAN.md "Sources and validation routes" | READ: headers of the TSV files |
| D7.4 | No tolerance in a test or fixture replay is wider than the spec `formula` or `validation` allows: `ulp_distance`, text and integer rows are compared exactly; float rows within the stated bound (for example `2 eps` for `rel_error`). | spec `validation`; G5 | CMD: `grep -rn 'tol\|eps\|abs_diff' tests/` list, each compared with its spec line |
| D7.5 | No test is `#[ignore]` without a reason string, and no `#[allow]` appears in the crate (lint standard v1). | AGENTS.md lint standard; CLAUDE.md | CMD: `grep -rn '#\[ignore\]\|#\[allow' src tests capi wasm python go` |
| D7.6 | Each spec `validation` entry with `test:` names a file that exists, and that file calls the function it covers. | spec/*.yaml `validation` | CMD: script: path exists; the function name is in the file |
| D7.7 | Mutation check (not run in this offline row): flipping `<=` to `<` in `check` for `Ulps`, and shifting a bin edge in `x_bin`, each make at least one test fail. | PLAN.md "Hard cases" | CMD: `cargo-mutants` on `src/tolerance.rs` and `src/histogram.rs`, or SKIPPED if the tool is absent |
| D7.8 | The seed guard tests prove that oracle values pass the replay helpers and broken values fail (tests/replay_guard.rs). | PLAN.md "Not measured or not done in the seed" | CMD: run it and read the pass and fail counts |
| D7.9 | The gate `tools/gate.sh` ends in `GATE GREEN` and runs the tests of every binding present on the base. A binding whose tests are not in the gate is a finding. | task text; tools/gate.sh | READ: gate steps; CMD: run the gate |

## D8 Conservation, closure and round trips

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D8.1 | Round trip: for every finite `f64` drawn at random (bit patterns), `parse_f64` of the text from `write_repr_f64` gives the same bits; the same for `f32` with `write_repr_f32` and `parse_f32`. | G11; spec/field.yaml route P | PROP over 10^5 bit patterns |
| D8.2 | Round trip: `list(join(items, sep), sep)` returns the items, and `-` returns the empty list. | spec/field.yaml | PROP |
| D8.3 | Round trip: a table written as TSV from drawn rows and read by `parse_table` returns the same fields. | G7 | PROP with a Python writer |
| D8.4 | Conservation of counts: for a `Score` of `n` cases, the class-match count, tier counts (including failed and no-verdict) and the histogram total (cells plus Under, Over, Nan) each add up to `n`. | G9; spec/score.yaml route P | PROP over drawn case lists |
| D8.5 | Conservation: `histogram_total(merge(a, b)) = total(a) + total(b)` below saturation. | spec/histogram_merge.yaml | PROP |
| D8.6 | Closure of probability: for any non-empty histogram, `error_quantile(h, den, den)` is the last non-empty error bin, and `error_quantile(h, 0, den)` is the first non-empty error bin (since the target is `max(1, ...)`). | spec/histogram_merge.yaml `formula` | PROP |
| D8.7 | Identity: `ulp_distance(a, b)` equals the count of `next_up` steps from the lower to the upper value, for distances up to 64, and `ulp_distance(a, next_up(a)) = 1`. | PLAN.md route X; spec/ulp.yaml | ORC route X |
| D8.8 | Identity: for finite `a`, `b` with `a != b`, `ulp_distance(a, b) = |ordinal(a) - ordinal(b)|`, with the signed ordinal of the bit pattern (route S) equal to route O in every drawn row. | PLAN.md route S; spec/ulp.yaml `validation` | ORC |
| D8.9 | Identity: `ulp_error(oracle, got)` times `ulp_size(oracle-in-T)` equals `|got - oracle|` within one rounding in `f64`, when `oracle` is exact in `T`. | G13; spec/fractional.yaml | PROP |
| D8.10 | Identity: `ulp_error(x, nextafter(x))` is 1 when `x` is exact in `T` and not `MAX`. | G13 | ORC |
| D8.11 | Identity: for a vector `v`, `max_abs_error(v, w).0 = |v[i] - w[i]|` at the returned index `i` and no other index has a larger difference. | spec/vector_max.yaml | PROP |
| D8.12 | Identity: `max_ulp_distance(v, w) = max_i ulp_distance(v_i, w_i)` with the first index, and equals the largest of the per-index values in `max_ulp_error` when both are exact. | spec/vector_l1.yaml; spec/fractional_signed.yaml | PROP |
| D8.13 | Identity: `class_match(x, x)` is true for every bit pattern, including NaN against NaN; `class_match(0, -0)` is false (the sign of a zero counts). | G5 | CMD: all special classes |
| D8.14 | Binding round trip: a value sent through C, wasm, Go, Python ctypes and pyo3 and returned has the same bits as the Rust result (D5.9), for NaN payloads where the function returns the input. | task text D5 | ORC |
