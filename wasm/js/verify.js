// JavaScript wrapper of the ricemath-verify WebAssembly module (ES module).
// Only load() with no argument reads the packaged module file (Node) or fetches it (browser).
// Plain calls use the module; generated forms also convert their number arguments.
import { installNumberForms } from './number-types.js';

/** The status codes: the kinds of the C library and the status of a bad call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  FORMAT: 3,
  IO: 4,
  NULL_POINTER: 5,
  PANIC: 6,
  UNKNOWN_ERROR: 7,
  BAD_CALL: 100,
});

/** A failed call: the status, the code name, the detail field and the reason of the module. */
export class VerifyError extends Error {
  /**
   * @param {number} status The full status of the call.
   * @param {string} code The name of the status kind.
   * @param {string} input The detail field: the name of the argument.
   * @param {string} reason The explanation.
   */
  constructor(status, code, input, reason) {
    super(`${code}: ${reason}`);
    this.name = 'VerifyError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// One row per function: member, function name, arguments as `name:kind` (kind num when omitted), result.
const TABLE = [
  ['class', 'class', 'x', 'num'],
  ['classMatch', 'class_match', 'expected,got', 'bool'],
  ['absError', 'abs_error', 'expected,got', 'num'],
  ['relError', 'rel_error', 'expected,got', 'num'],
  ['ulpDistance', 'ulp_distance', 'a,b', 'distance'],
  ['ulpSize', 'ulp_size', 'x', 'num'],
  ['parseF64', 'parse_f64', 'text:text', 'num'],
  ['ulpError', 'ulp_error', 'oracle,got', 'num'],
  ['signedUlpError', 'signed_ulp_error', 'oracle,got', 'num'],
  ['maxUlpError', 'max_ulp_error', 'oracle:nlist,got:list', 'indexed'],
  ['parseTable', 'parse_table', 'text:text', 'table'],
  ['readFile', 'read_file', 'path:text', 'text'],
  ['check', 'check', 'tolerance:tol,expected,got', 'bool'],
  ['firstPassing', 'first_passing', 'expected,got,tiers:tols', 'tier'],
  ['minAbs', 'min_abs', 'expected,got', 'num'],
  ['minRel', 'min_rel', 'expected,got', 'num'],
  ['growthFit', 'growth_fit', 'sizes:nlist,errors:list', 'fit'],
  ['writeSummary', 'write_summary', 'score:score', 'text'],
  ['writeMarkdown', 'write_markdown', 'title:ntext,score:score', 'text'],
  ['l2Norm', 'l2_norm', 'x:list', 'num'],
  ['l1Norm', 'l1_norm', 'x:list', 'num'],
  ['relL2Error', 'rel_l2_error', 'expected:nlist,got:list', 'num'],
  ['relMaxError', 'rel_max_error', 'expected:nlist,got:list', 'num'],
  ['maxAbsError', 'max_abs_error', 'expected:nlist,got:list', 'indexed'],
  ['relL1Error', 'rel_l1_error', 'expected:nlist,got:list', 'num'],
  ['maxUlpDistance', 'max_ulp_distance', 'expected:nlist,got:list', 'maxDistance'],
  ['list', 'list', 'separator:char,text:text', 'items'],
  ['parseExpect', 'parse_expect', 'text:text', 'expect'],
  ['parseF32', 'parse_f32', 'text:text', 'num'],
  ['writeReprF64', 'write_repr_f64', 'x', 'text'],
  ['errorBin', 'error_bin', 'bins,ulps:obits', 'num'],
  ['xBin', 'x_bin', 'axis:axis,bins,x', 'bin'],
  ['writeReprF32', 'write_repr_f32', 'x', 'text'],
  ['mergeHistograms', 'merge_histograms', 'into:hist,from:hist', 'cells'],
  ['histogramTotal', 'histogram_total', 'h:hist', 'big'],
  ['errorQuantile', 'error_quantile', 'num:bits,den:bits,h:hist', 'tier'],
];

const utf8 = new TextEncoder();
const bytesOf = (/** @type {string} */ s) => Array.from(utf8.encode(s));
const big = (/** @type {number|bigint} */ v) => BigInt.asUintN(64, BigInt(v));
const lenList = (/** @type {any[]} */ l) => [l.length, ...l.map(Number)];

const axisSlots = (/** @type {{scale: string, lo: number, hi: number}} */ a) => [
  a.scale === 'log10' ? 1 : 0, a.lo, a.hi];
const tolSlots = (/** @type {{abs?: number, rel?: number, ulps?: number|bigint}} */ t) =>
  t.ulps === undefined ? [0, t.abs, t.rel, 0n] : [1, 0, 0, big(t.ulps)];
const histSlots = (/** @type {{axis: any, samples: {x: number, ulps: bigint|number|null}[]}} */ h) => [
  ...axisSlots(h.axis), h.samples.length,
  ...h.samples.flatMap((s) => [s.x, big(s.ulps ?? 0), s.ulps == null ? 0 : 1])];

// Argument encoders: a JS value into f64 slots (a bigint is a bit pattern).
/** @typedef {(v: any) => any[]} Encoder */
/** @type {Record<string, Encoder>} */
const ENCODE = {
  num: (/** @type {any} */ v) => [Number(v)],
  text: bytesOf,
  ntext: (/** @type {string} */ v) => [bytesOf(v).length, ...bytesOf(v)],
  char: (/** @type {string} */ v) => [v.codePointAt(0)],
  list: (/** @type {any} */ v) => Array.from(v, Number),
  nlist: lenList,
  bits: (/** @type {number|bigint} */ v) => [big(v)],
  obits: (/** @type {number|bigint|null|undefined} */ v) => [big(v ?? 0), v == null ? 0 : 1],
  tol: tolSlots,
  tols: (/** @type {any[]} */ v) => v.flatMap(tolSlots),
  axis: axisSlots,
  hist: histSlots,
  score: (/** @type {any} */ v) => [...v.tiers.flatMap(tolSlots), ...axisSlots(v.axis),
    ...v.cases.flatMap((/** @type {any} */ c) => [c.index, c.input, c.expected, c.got])],
};

const asText = (/** @type {number[]} */ s) =>
  new TextDecoder().decode(Uint8Array.from(s));
const cellsOf = (/** @type {bigint[]} */ b) =>
  Object.freeze([0, 1, 2, 3].map((i) => Object.freeze(b.slice(i * 8, i * 8 + 8))));

// Result decoders: (numbers, bit patterns) into a value or a frozen object.
/** @typedef {(n: number[], b: bigint[]) => any} Decoder */
/** @type {Record<string, Decoder>} */
const DECODE = {
  num: (n) => n[0],
  bool: (n) => n[0] === 1,
  big: (_n, b) => b[0],
  text: (n) => asText(n),
  distance: (n, b) => (n[1] === 1 ? b[0] : null),
  tier: (n) => (n[1] === 1 ? n[0] : null),
  indexed: (n) => Object.freeze({ value: n[0], index: n[1] }),
  maxDistance: (n, b) => Object.freeze({ distance: b[0], index: n[1] }),
  fit: (n) => Object.freeze({ exponent: n[0], intercept: n[1] }),
  table: (n) => Object.freeze({ columns: n[0], headerLines: n[1], records: n[2] }),
  bin: (n) => Object.freeze({ kind: ['bin', 'under', 'over', 'nan'][n[0]], index: n[1] }),
  cells: (_n, b) => cellsOf(b),
  items: (n) => {
    /** @type {string[]} */
    const out = [];
    for (let i = 0; i < n.length; i += n[i] + 1) out.push(asText(n.slice(i + 1, i + 1 + n[i])));
    return Object.freeze(out);
  },
  expect: (n) => {
    const tag = ['Value', 'NoValue', 'InvalidInput', 'Format', 'Io'][n[0]];
    if (tag === 'InvalidInput') return Object.freeze({ tag, name: asText(n.slice(1)) });
    return Object.freeze(tag === 'Format' ? { tag, line: n[1] } : { tag });
  },
};

/** The file name of the module in the npm package, next to this file. */
export const WASM_FILE = 'verify.wasm';

/**
 * Reads the packaged module file: node:fs/promises in Node, fetch in a browser.
 * @returns {Promise<Uint8Array | ArrayBuffer>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const proc = /** @type {any} */ (globalThis).process;
  if (proc?.versions?.node !== undefined && url.protocol === 'file:') {
    // Module names in variables: the type check of the wrapper has no Node types.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module and returns the two precision objects.
 * With no argument, loads the module file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source] The module bytes or a compiled module.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const bytes = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength)
    : source;
  const made = await WebAssembly.instantiate(/** @type {any} */ (bytes), {});
  const instance = made instanceof WebAssembly.Instance ? made : made.instance;
  const x = /** @type {any} */ (instance.exports);
  const cstr = (/** @type {number} */ p) => {
    const mem = new Uint8Array(x.memory.buffer);
    let e = p;
    while (mem[e] !== 0) e += 1;
    return new TextDecoder().decode(mem.subarray(p, e));
  };
  const functionNames = Object.freeze(
    Array.from({ length: x.rm_verify_wasm_function_count() }, (_, i) =>
      cstr(x.rm_verify_wasm_function_name(i))));

  const fail = (/** @type {number} */ status) => {
    const p = x.rm_verify_wasm_error_ptr();
    const text = (/** @type {number} */ at) => cstr(p + at);
    return new VerifyError(status, cstr(x.rm_verify_wasm_status_name(status)), text(48), text(80));
  };

  const make = (/** @type {string} */ entry) => {
    const call = (/** @type {string} */ name, /** @type {(number|bigint)[]} */ args) => {
      const index = functionNames.indexOf(name);
      if (index < 0) throw new VerifyError(STATUS.BAD_CALL, 'bad_call', '', `unknown function ${name}`);
      const at = x.rm_verify_wasm_args(args.length);
      if (at === 0) throw new VerifyError(STATUS.BAD_CALL, 'bad_call', '', 'list too long');
      const view = new DataView(x.memory.buffer);
      args.forEach((v, i) => (typeof v === 'bigint'
        ? view.setBigUint64(at + 8 * i, v, true)
        : view.setFloat64(at + 8 * i, v, true)));
      const status = x[entry](index);
      if (status !== 0) throw fail(status);
      const after = new DataView(x.memory.buffer);
      const start = x.rm_verify_wasm_result_ptr();
      const count = x.rm_verify_wasm_result_len();
      return new Float64Array(after.buffer.slice(start, start + 8 * count));
    };
    /** @type {Record<string, any>} */
    const api = { call };
    for (const [member, name, spec, result] of TABLE) {
      const kinds = spec.split(',').map((a) => a.split(':'));
      api[member] = (/** @type {any[]} */ ...given) => {
        const slots = kinds.flatMap(([, kind], i) => ENCODE[kind ?? 'num'](given[i]));
        const out = call(name, slots);
        const view = new DataView(out.buffer);
        const bits = Array.from(out, (_, i) => view.getBigUint64(8 * i, true));
        return DECODE[result](Array.from(out), bits);
      };
    }
    return api;
  };

  const f64 = make('rm_verify_wasm_call');
  const f32 = make('rm_verify_wasm_call_f32');
  const invalid = (/** @type {string} */ input, /** @type {string} */ reason) =>
    new VerifyError(STATUS.INVALID_INPUT, 'invalid_input', input, reason);
  for (const api of [f64, f32]) installNumberForms(api, f64, f32, invalid);
  return Object.freeze({
    version: cstr(x.rm_verify_wasm_version()),
    exports: x,
    functionNames,
    f64: Object.freeze(f64),
    f32: Object.freeze(f32),
  });
}
