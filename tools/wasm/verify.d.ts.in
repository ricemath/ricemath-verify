// Hand-written declarations of wasm/js/verify.js.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  FORMAT: 3;
  IO: 4;
  NULL_POINTER: 5;
  PANIC: 6;
  UNKNOWN_ERROR: 7;
  BAD_CALL: 100;
}>;

export class VerifyError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  /** The full status of the call. */
  status: number;
  /** The name of the status kind, such as `invalid_input` or `bad_call`. */
  code: string;
  /** The detail field: the name of the argument. */
  input: string;
  reason: string;
}

export type Source = ArrayBuffer | ArrayBufferView | WebAssembly.Module;
export type Bits = bigint | number;
export type Axis = { scale: 'linear' | 'log10'; lo: number; hi: number };
export type Tolerance = { abs: number; rel: number } | { ulps: Bits };
export type Histogram = { axis: Axis; samples: { x: number; ulps: Bits | null }[] };
export type ScoreInput = {
  tiers: [Tolerance, Tolerance, Tolerance];
  axis: Axis;
  cases: { index: number; input: number; expected: number; got: number }[];
};
export type Indexed = Readonly<{ value: number; index: number }>;
export type MaxDistance = Readonly<{ distance: bigint; index: number }>;
export type Fit = Readonly<{ exponent: number; intercept: number }>;
export type TableShape = Readonly<{ columns: number; headerLines: number; records: number }>;
export type XBin = Readonly<{ kind: 'bin' | 'under' | 'over' | 'nan'; index: number }>;
export type Expect = Readonly<
  | { tag: 'Value' | 'NoValue' | 'Io' }
  | { tag: 'InvalidInput'; name: string }
  | { tag: 'Format'; line: number }
>;
export type Cells = readonly (readonly bigint[])[];

export interface Functions {
  call(name: string, args: readonly (number | bigint)[]): Float64Array;
  class(x: number): number;
  classMatch(expected: number, got: number): boolean;
  absError(expected: number, got: number): number;
  relError(expected: number, got: number): number;
  ulpDistance(a: number, b: number): bigint | null;
  ulpSize(x: number): number;
  parseF64(text: string): number;
  ulpError(oracle: number, got: number): number;
  signedUlpError(oracle: number, got: number): number;
  maxUlpError(oracle: readonly number[], got: readonly number[]): Indexed;
  parseTable(text: string): TableShape;
  readFile(path: string): string;
  check(tolerance: Tolerance, expected: number, got: number): boolean;
  firstPassing(expected: number, got: number, tiers: readonly Tolerance[]): number | null;
  minAbs(expected: number, got: number): number;
  minRel(expected: number, got: number): number;
  growthFit(sizes: readonly number[], errors: readonly number[]): Fit;
  writeSummary(score: ScoreInput): string;
  writeMarkdown(title: string, score: ScoreInput): string;
  l2Norm(x: readonly number[]): number;
  l1Norm(x: readonly number[]): number;
  relL2Error(expected: readonly number[], got: readonly number[]): number;
  relMaxError(expected: readonly number[], got: readonly number[]): number;
  maxAbsError(expected: readonly number[], got: readonly number[]): Indexed;
  relL1Error(expected: readonly number[], got: readonly number[]): number;
  maxUlpDistance(expected: readonly number[], got: readonly number[]): MaxDistance;
  list(separator: string, text: string): readonly string[];
  parseExpect(text: string): Expect;
  parseF32(text: string): number;
  writeReprF64(x: number): string;
  errorBin(bins: number, ulps: Bits | null): number;
  xBin(axis: Axis, bins: number, x: number): XBin;
  writeReprF32(x: number): string;
  mergeHistograms(into: Histogram, from: Histogram): Cells;
  histogramTotal(h: Histogram): bigint;
  errorQuantile(num: Bits, den: Bits, h: Histogram): number | null;
}

export interface Verify {
  /** The version string of the module. */
  version: string;
  /** The raw exports of the module instance. */
  exports: WebAssembly.Exports;
  /** The function names; the index is the function number. */
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}

/** The file name of the module in the npm package, next to verify.js. */
export const WASM_FILE: string;

/** Loads the module; with no argument, loads the module file packaged next to verify.js. */
export function load(source?: Source): Promise<Verify>;
