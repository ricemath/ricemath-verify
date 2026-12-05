import { VerifyError } from "../../wasm/js/verify.js";
import type { Axis, Histogram, ScoreInput, Tolerance } from "../../wasm/js/verify.js";
import { call, engine } from "./engine.ts";

/**
 * Classify a double by its bit pattern.
 * @customfunction CLASS
 * @param x Value in its own units; any double, including NaN and infinities.
 * @returns Unitless class number: 0 NaN, 1 -inf, 2 -normal, 3 -subnormal,
 * 4 -zero, 5 +zero, 6 +subnormal, 7 +normal, 8 +inf.
 */
function classify(x: number): number {
  return call(() => engine().f64.class(x));
}
export { classify as class };

/**
 * Test whether the computed value meets the expected class rules.
 * @customfunction CLASS_MATCH
 * @param expected Expected value in its own units; any double, including NaN and infinities.
 * @param got Computed value in the same units; any double, including NaN and infinities.
 * @returns Unitless TRUE when classes match; signed zeros must match signs.
 */
export function class_match(expected: number, got: number): boolean {
  return call(() => engine().f64.classMatch(expected, got));
}
/**
 * Compute the absolute error rounded once to double precision.
 * @customfunction ABS_ERROR
 * @param expected Expected value in its own units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Nonnegative error in the input units; NUM if the result overflows.
 */
export function abs_error(expected: number, got: number): number {
  return call(() => engine().f64.absError(expected, got));
}
/**
 * Compute the absolute difference divided by the magnitude of the expected value.
 * @customfunction REL_ERROR
 * @param expected Expected value in its own units; finite nonzero double.
 * @param got Computed value in the same units; finite double.
 * @returns Nonnegative unitless relative error; NUM if the result overflows.
 */
export function rel_error(expected: number, got: number): number {
  return call(() => engine().f64.relError(expected, got));
}

// The named parsers canonicalize NaNs in the wrapper array decoder; raw slots retain their bits.
function parsed(text: string, narrow: boolean): number {
  const api = engine().f64;
  const value = narrow ? api.parseF32(text) : api.parseF64(text);
  if (!Number.isNaN(value)) return value;
  const args = Array.from(new TextEncoder().encode(text));
  return api.call(narrow ? "parse_f32" : "parse_f64", args)[0] ?? value;
}
type Integer = number | string;
type Range = Integer[][];
const tags = "Value NoValue InvalidInput Format Io".split(" ");
const kinds = ["bin", "under", "over", "nan"];
function invalid(name: string): never {
  throw new VerifyError(1, "invalid_input", name, "invalid integer or range");
}
function u64(value: Integer, name: string): bigint {
  const valid =
    typeof value === "number" ? Number.isSafeInteger(value) && value >= 0 : /^\d+$/u.test(value);
  if (!valid) invalid(name);
  const result = BigInt(value);
  if (result > 0xffffffffffffffffn) invalid(name);
  return result;
}
function digits(value: bigint | null): Integer {
  if (value === null) return "";
  return value <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(value) : String(value);
}
function axisOf(value: number[][]): Axis {
  const [scale, lo, hi] = value.flat();
  if ((scale !== 0 && scale !== 1) || lo === undefined || hi === undefined) invalid("axis");
  return { scale: scale === 0 ? "linear" : "log10", lo, hi };
}
function hist(value: Range): Histogram {
  return {
    axis: axisOf([(value[0] ?? []).map(Number)]),
    samples: value.slice(1).map(([x, d, present]) => {
      if (present !== 0 && present !== 1) invalid("present");
      return { x: Number(x), ulps: present === 0 ? null : u64(d ?? "", "ulps") };
    }),
  };
}
function binsOf(value: number): number {
  if (!Number.isSafeInteger(value) || value < 0 || value > 0xffffffff) invalid("bins");
  return value;
}
/** Count representable steps between two doubles.
 * @customfunction ULP_DISTANCE
 * @param a Value in input units; any double.
 * @param b Value in the same units; any double.
 * @returns ULP steps as a number or digit text; empty text for no distance.
 */
export function ulp_distance(a: number, b: number): Integer {
  return call(() => digits(engine().f64.ulpDistance(a, b)));
}
/** Measure one ULP at the magnitude of a double.
 * @customfunction ULP_SIZE
 * @param x Value in input units; finite double.
 * @returns ULP size in input units, including at zero and MAX.
 */
export function ulp_size(x: number): number {
  return call(() => engine().f64.ulpSize(x));
}
/** Parse text directly to a double.
 * @customfunction PARSE_F64
 * @param text Number text in core grammar; infinities and NaNs accepted.
 * @returns Parsed value in the units of the text.
 */
export function parse_f64(text: string): number {
  return call(() => parsed(text, false));
}
/** Parse text directly to single precision.
 * @customfunction PARSE_F32
 * @param text Number text in core grammar; infinities and NaNs accepted.
 * @returns Single precision value in the units of the text.
 */
export function parse_f32(text: string): number {
  return call(() => parsed(text, true));
}
/** Decode a fixture expectation token.
 * @customfunction PARSE_EXPECT
 * @param text Exact token: -, NoValue, InvalidInput:name, Format:positive-line or Io.
 * @returns Unitless row [tag, name, line]; tags 0 Value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io.
 */
export function parse_expect(text: string): Integer[][] {
  return call(() => {
    const v = engine().f64.parseExpect(text);
    return [[tags.indexOf(v.tag), "name" in v ? v.name : "", "line" in v ? v.line : ""]];
  });
}
/** Split text into nonempty items.
 * @customfunction LIST
 * @param text Verbatim text; - means an empty list.
 * @param separator Unitless delimiter; comma or semicolon.
 * @returns Verbatim items as a column.
 */
export function list(text: string, separator: string): string[][] {
  return call(() => {
    if (separator !== "," && separator !== ";") invalid("separator");
    return engine()
      .f64.list(separator, text)
      .map((v): string[] => [v]);
  });
}
/** Format shortest double round trip digits in Python repr layout.
 * @customfunction WRITE_REPR_F64
 * @param x Value in input units; any double, including signed zeros, infinities and NaNs.
 * @returns Text in input units.
 */
export function write_repr_f64(x: number): string {
  return call(() => engine().f64.writeReprF64(x));
}
/** Format shortest single precision round trip digits in Python repr layout.
 * @customfunction WRITE_REPR_F32
 * @param x Value in input units, rounded to single precision; all values accepted.
 * @returns Text in input units.
 */
export function write_repr_f32(x: number): string {
  return call(() => engine().f64.writeReprF32(x));
}
/** Measure absolute error in fractional ULPs.
 * @customfunction ULP_ERROR
 * @param oracle Reference in input units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Nonnegative error in ULPs; NUM on overflow.
 */
export function ulp_error(oracle: number, got: number): number {
  return call(() => engine().f64.ulpError(oracle, got));
}
/** Measure signed error in fractional ULPs.
 * @customfunction SIGNED_ULP_ERROR
 * @param oracle Reference in input units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Signed ULPs, positive above the oracle; NUM on overflow.
 */
export function signed_ulp_error(oracle: number, got: number): number {
  return call(() => engine().f64.signedUlpError(oracle, got));
}
/** Find the largest absolute fractional ULP error.
 * @customfunction MAX_ULP_ERROR
 * @param oracle Reference values in input units; nonempty range of finite doubles, row order.
 * @param got Computed values in the same units; finite range of equal length, row order.
 * @returns Row [error in ULPs, first zero-based index].
 */
export function max_ulp_error(oracle: number[][], got: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.maxUlpError(oracle.flat(), got.flat());
    return [[v.value, v.index]];
  });
}
/** Locate an input on a linear or logarithmic axis.
 * @customfunction X_BIN
 * @param axis Row [scale, lo, hi]; 0 linear, 1 log10; finite lo < hi, log lo > 0, linear span finite.
 * @param bins Unitless whole bin count from 1 to 65536.
 * @param x Value in axis units; any double.
 * @returns Unitless row [kind, index]; 0 bin, 1 under, 2 over, 3 nan; index starts at zero.
 */
export function x_bin(axis: number[][], bins: number, x: number): number[][] {
  return call(() => {
    const v = engine().f64.xBin(axisOf(axis), binsOf(bins), x);
    return [[kinds.indexOf(v.kind), v.index]];
  });
}
/** Locate an integer ULP distance in logarithmic error bins.
 * @customfunction ERROR_BIN
 * @param bins Unitless whole bin count from 3 to 66.
 * @param ulps ULP steps from 0 to 2^64-1, digit text above 2^53; empty text means none.
 * @returns Unitless zero-based error bin.
 */
export function error_bin(bins: number, ulps: Integer): number {
  return call(() => engine().f64.errorBin(binsOf(bins), ulps === "" ? null : u64(ulps, "ulps")));
}
/** Merge counts of two histograms with equal axes.
 * @customfunction MERGE_HISTOGRAMS
 * @param into Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; present 0 none, 1 distance.
 * @param from Same layout and axis; finite increasing bounds, log lo > 0; u64 ULPs or digit text.
 * @returns Unitless column of 32 counts in x then error bin order; digit text above 2^53.
 */
export function merge_histograms(into: Range, from: Range): Integer[][] {
  return call(() =>
    engine()
      .f64.mergeHistograms(hist(into), hist(from))
      .flat()
      .map((v): Integer[] => [digits(v)]),
  );
}
/** Total histogram counts with saturation.
 * @customfunction HISTOGRAM_TOTAL
 * @param h Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1.
 * @returns Unitless count including outside inputs, saturated at 2^64-1; digit text above 2^53.
 */
export function histogram_total(h: Range): Integer {
  return call(() => digits(engine().f64.histogramTotal(hist(h))));
}
/** Find the first error bin reaching a quantile rank.
 * @customfunction ERROR_QUANTILE
 * @param h Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1; outside excluded.
 * @param num Unitless u64 quantile numerator, at most den; digit text accepted.
 * @param den Unitless u64 quantile denominator, greater than zero; digit text accepted.
 * @returns Unitless zero-based error bin, or empty text when no inside samples exist.
 */
export function error_quantile(h: Range, num: Integer, den: Integer): Integer {
  return call(() => engine().f64.errorQuantile(u64(num, "num"), u64(den, "den"), hist(h)) ?? "");
}
function tolOf(row: Integer[]): Tolerance {
  const [kind, a, b] = row;
  if (kind === 1) return { ulps: u64(a ?? "", "tolerance") };
  if (kind !== 0) invalid("tolerance");
  return { abs: Number(a), rel: Number(b) };
}
function scoreOf(value: Range): ScoreInput {
  const [a, b, c] = value.slice(0, 3).map(tolOf);
  if (!a || !b || !c) invalid("score");
  return {
    tiers: [a, b, c],
    axis: axisOf([(value[3] ?? []).map(Number)]),
    cases: value.slice(4).map(([index, input, expected, got]) => ({
      index: Number(index),
      input: Number(input),
      expected: Number(expected),
      got: Number(got),
    })),
  };
}
/** Count the columns, header lines and records of a table text.
 * @customfunction PARSE_TABLE
 * @param text Table text in core grammar; unitless lines.
 * @returns Unitless row [columns, header lines, records].
 */
export function parse_table(text: string): number[][] {
  return call(() => {
    const v = engine().f64.parseTable(text);
    return [[v.columns, v.headerLines, v.records]];
  });
}
/** Read a file into text.
 * @customfunction READ_FILE
 * @param path File path as text; no unit.
 * @returns File content as text.
 */
export function read_file(path: string): string {
  return call(() => engine().f64.readFile(path));
}
/** Test whether a result meets a tolerance.
 * @customfunction CHECK
 * @param tolerance Row [kind, a, b]; 0 abs a and rel b, finite and nonnegative; 1 ULPs a, u64 or digit text.
 * @param expected Expected value in its own units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Unitless TRUE when the tolerance is met.
 */
export function check(tolerance: Range, expected: number, got: number): boolean {
  return call(() => engine().f64.check(tolOf(tolerance[0] ?? []), expected, got));
}
/** Find the first tolerance tier that a result meets.
 * @customfunction FIRST_PASSING
 * @param tiers Rows [kind, a, b] as for CHECK, in tier order.
 * @param expected Expected value in its own units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Unitless zero-based tier, or empty text when none passes.
 */
export function first_passing(tiers: Range, expected: number, got: number): Integer {
  return call(() => engine().f64.firstPassing(expected, got, tiers.map(tolOf)) ?? "");
}
/** Find the smallest absolute tolerance that accepts a result.
 * @customfunction MIN_ABS
 * @param expected Expected value in its own units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Nonnegative absolute tolerance in the input units.
 */
export function min_abs(expected: number, got: number): number {
  return call(() => engine().f64.minAbs(expected, got));
}
/** Find the smallest relative tolerance that accepts a result.
 * @customfunction MIN_REL
 * @param expected Expected value in its own units; finite double.
 * @param got Computed value in the same units; finite double.
 * @returns Nonnegative unitless relative tolerance.
 */
export function min_rel(expected: number, got: number): number {
  return call(() => engine().f64.minRel(expected, got));
}
/** Fit the growth of error with size.
 * @customfunction GROWTH_FIT
 * @param sizes Sizes, unitless; finite positive doubles, row order.
 * @param errors Errors in ULPs; finite nonnegative range of equal length, row order.
 * @returns Row [exponent, intercept], unitless.
 */
export function growth_fit(sizes: number[][], errors: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.growthFit(sizes.flat(), errors.flat());
    return [[v.exponent, v.intercept]];
  });
}
/** Write the summary text of a score.
 * @customfunction WRITE_SUMMARY
 * @param w Unitless output marker; the text is returned and not written.
 * @param score Three tolerance rows [kind, a, b], an axis row [scale, lo, hi], then case rows [index, input, expected, got].
 * @returns Summary text.
 */
export function write_summary(w: unknown, score: Range): string {
  void w;
  return call(() => engine().f64.writeSummary(scoreOf(score)));
}
/** Write the markdown report of a score.
 * @customfunction WRITE_MARKDOWN
 * @param w Unitless output marker; the text is returned and not written.
 * @param title Report title as text.
 * @param score Layout as for WRITE_SUMMARY.
 * @returns Markdown text.
 */
export function write_markdown(w: unknown, title: string, score: Range): string {
  void w;
  return call(() => engine().f64.writeMarkdown(title, scoreOf(score)));
}
/** Compute the L2 norm.
 * @customfunction L2_NORM
 * @param x Values in input units; finite range, row order.
 * @returns Norm in the input units; NUM on overflow.
 */
export function l2_norm(x: number[][]): number {
  return call(() => engine().f64.l2Norm(x.flat()));
}
/** Compute the L1 norm.
 * @customfunction L1_NORM
 * @param x Values in input units; finite range, row order.
 * @returns Norm in the input units; NUM on overflow.
 */
export function l1_norm(x: number[][]): number {
  return call(() => engine().f64.l1Norm(x.flat()));
}
/** Compute the relative L2 error.
 * @customfunction REL_L2_ERROR
 * @param expected Expected values in input units; nonempty finite range, row order.
 * @param got Computed values in the same units; range of equal length.
 * @returns Unitless relative error.
 */
export function rel_l2_error(expected: number[][], got: number[][]): number {
  return call(() => engine().f64.relL2Error(expected.flat(), got.flat()));
}
/** Compute the relative maximum error.
 * @customfunction REL_MAX_ERROR
 * @param expected Expected values in input units; nonempty finite range, row order.
 * @param got Computed values in the same units; range of equal length.
 * @returns Unitless relative error.
 */
export function rel_max_error(expected: number[][], got: number[][]): number {
  return call(() => engine().f64.relMaxError(expected.flat(), got.flat()));
}
/** Compute the relative L1 error.
 * @customfunction REL_L1_ERROR
 * @param expected Expected values in input units; nonempty finite range, row order.
 * @param got Computed values in the same units; range of equal length.
 * @returns Unitless relative error.
 */
export function rel_l1_error(expected: number[][], got: number[][]): number {
  return call(() => engine().f64.relL1Error(expected.flat(), got.flat()));
}
/** Find the largest absolute error.
 * @customfunction MAX_ABS_ERROR
 * @param expected Expected values in input units; nonempty finite range, row order.
 * @param got Computed values in the same units; range of equal length.
 * @returns Row [error in input units, first zero-based index].
 */
export function max_abs_error(expected: number[][], got: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.maxAbsError(expected.flat(), got.flat());
    return [[v.value, v.index]];
  });
}
/** Find the largest ULP distance.
 * @customfunction MAX_ULP_DISTANCE
 * @param expected Expected values in input units; nonempty range, row order.
 * @param got Computed values in the same units; range of equal length.
 * @returns Row [distance in ULPs as number or digit text, first zero-based index].
 */
export function max_ulp_distance(expected: number[][], got: number[][]): Integer[][] {
  return call(() => {
    const v = engine().f64.maxUlpDistance(expected.flat(), got.flat());
    return [[digits(v.distance), v.index]];
  });
}
