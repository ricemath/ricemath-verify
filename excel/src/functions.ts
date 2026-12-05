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
