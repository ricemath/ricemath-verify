// Shared argument conversion for generated number forms.
import { NUMBER_FORMS } from './number-forms.js';

/** @typedef {(input: string, reason: string) => Error} Failure */

/** Round a real value or the real fields of an existing binding value.
 * @param {any} value @returns {any}
 */
function single(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {any} */ (value), single);
  if (value && typeof value === 'object') return Object.fromEntries(
    Object.entries(value).map(([key, part]) =>
      [key, ['ulps', 'index'].includes(key) ? part : single(part)]));
  return value;
}

/** Validate a 64-bit component before any conversion.
 * @param {any} value @param {bigint} low @param {bigint} high
 * @param {string} input @param {Failure} fail @returns {bigint}
 */
function component(value, low, high, input, fail) {
  if (typeof value !== 'bigint' || value < low || value > high)
    throw fail(input, 'must be a 64-bit bigint');
  return value;
}

/** Convert a ratio with one rounding, using integer division and ties to even.
 * The nonzero 64-bit parts keep the exponent within the normal binary64 range.
 * @param {bigint} numerator @param {bigint} denominator @returns {number}
 */
function nearest(numerator, denominator) {
  if (numerator === 0n) return 0;
  const sign = numerator < 0n ? -1 : 1;
  const n = numerator < 0n ? -numerator : numerator;
  let exponent = n.toString(2).length - denominator.toString(2).length;
  if (exponent >= 0 ? n < (denominator << BigInt(exponent))
    : (n << BigInt(-exponent)) < denominator) exponent -= 1;
  const shift = 52 - exponent;
  const a = shift >= 0 ? n << BigInt(shift) : n;
  const b = shift >= 0 ? denominator : denominator << BigInt(-shift);
  let q = a / b;
  const twice = (a % b) * 2n;
  if (twice > b || (twice === b && q % 2n === 1n)) q += 1n;
  return sign * Number(q) * 2 ** (exponent - 52);
}

/** Convert an integer exactly, or round a ratio once to binary64.
 * @param {any} value @param {string} input @param {Failure} fail @returns {number}
 */
function rounded(value, input, fail) {
  if (typeof value === 'bigint') {
    const n = component(value, -(2n ** 63n), 2n ** 63n - 1n, input, fail);
    const result = Number(n);
    if (BigInt(result) !== n) throw fail(input, 'integer is not exactly representable as a number');
    return result;
  }
  const n = component(value?.num, -(2n ** 63n), 2n ** 63n - 1n, input, fail);
  const d = component(value?.den, -(2n ** 63n), 2n ** 64n - 1n, input, fail);
  if (d === 0n) throw fail(input, 'denominator must not be zero');
  return d < 0n ? nearest(-n, -d) : nearest(n, d);
}

/** Install only the forms declared by the shared inventory.
 * @param {Record<string, any>} api @param {Record<string, any>} f64
 * @param {Record<string, any>} f32 @param {Failure} fail
 */
export function installNumberForms(api, f64, f32, fail) {
  for (const [name, base, form, spec] of NUMBER_FORMS) {
    const params = spec.split(',').map(p => p.split(':'));
    api[name] = (/** @type {any[]} */ ...args) => {
      if (args.length !== params.length) throw fail('', 'wrong argument count');
      if (form === 'f32') {
        const converted = args.map((v, i) => ['text', 'ntext', 'char', 'bits', 'obits'].includes(params[i][1])
          || params[i][0] === 'bins' ? v : single(v));
        return single(f32[base](...converted));
      }
      const converted = args.map((v, i) => {
        if (form === 'integer' && typeof v !== 'bigint') throw fail(params[i][0], 'must be a bigint');
        return rounded(v, params[i][0], fail);
      });
      return f64[base](...converted);
    };
  }
}
