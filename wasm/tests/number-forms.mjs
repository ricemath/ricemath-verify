// Given the shared inventory, every available form has a callable member or a page reason.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, VerifyError } from '../js/verify.js';

const inventory = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8'))
  .trimEnd().split('\n').slice(1).map(line => line.split('\t'));
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm'));
const camel = name => name.replace(/_([a-z0-9])/gu, (_, c) => c.toUpperCase());

test('inventory forms have members or specific page reasons', () => {
  for (const row of inventory) {
    for (const [column, suffix] of [[3, 'F32'], [5, 'Ratio'], [6, 'I64']]) {
      const name = camel(row[1]) + suffix;
      if (row[column] === '-') assert.equal(name in m.f64, false, name);
      else assert(typeof m.f64[name] === 'function' || page.includes(`\`${name}\`: `), name);
    }
  }
});

test('rounded ratios reject loss of integer precision and invalid parts', () => {
  for (const api of [m.f64, m.f32]) {
    for (const bad of [2n ** 53n + 1n, 2n ** 63n, -(2n ** 63n) - 1n,
      { num: 1n, den: 0n }, { num: 1n, den: 2n ** 64n }]) {
      assert.throws(() => api.absErrorRatio(bad, 0n), VerifyError);
    }
    assert.equal(api.absErrorRatio(2n ** 53n + 2n, 2n ** 53n), 2);
    assert.equal(api.absErrorRatio(1n, { num: 3n, den: 2n }), 0.5);
  }
});

test('f32 suffix rounds inputs and outputs and rejects overflow through the core', () => {
  assert.equal(m.f64.absErrorF32(1, 1 + 2 ** -25), 0);
  assert.throws(() => m.f64.absErrorF32(0, Number.MAX_VALUE), VerifyError);
  assert.equal(m.f64.classF32(Number.MAX_VALUE), m.f32.class(Infinity));
  assert.equal(m.f64.ulpErrorF32(1, 1.5), Math.fround(m.f32.ulpError(1, 1.5)));
});

// The shared examples use a small Rust syntax subset; this decoder is independent of the generator.
function example(row) {
  const source = row[8].replace(/_(?:f64|f32)\b/gu, '').replaceAll('&[', '[');
  if (row[1] === 'x_bin') return [{ scale: 'linear', lo: 0, hi: 8 }, 4, 5];
  if (row[1] === 'check') return [{ abs: 0.25, rel: 0 }, 1, 1.25];
  if (row[1] === 'first_passing') return [1, 1.25, [{ abs: 0.25, rel: 0 }]];
  if (['write_summary', 'write_markdown'].includes(row[1])) {
    const score = {
      tiers: [{ abs: 0.25, rel: 0 }, { abs: 0.5, rel: 0 }, { ulps: 1n }],
      axis: { scale: 'linear', lo: 0, hi: 8 },
      cases: [{ index: 0, input: 1, expected: 1, got: 1.25 }],
    };
    return row[1] === 'write_summary' ? [score] : ['example', score];
  }
  assert(source, `shared example missing for ${row[1]}`);
  return JSON.parse(`[${source}]`);
}

function singleResult(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (value && typeof value === 'object') return Object.fromEntries(
    Object.entries(value).map(([key, part]) => [key, key === 'index' ? part : singleResult(part)]));
  return value;
}

function ratio(value) {
  const [whole, decimal = ''] = String(value).split('.');
  return { num: BigInt(whole + decimal), den: 10n ** BigInt(decimal.length) };
}

for (const row of inventory) {
  const base = camel(row[1]);
  for (const [column, suffix] of [[3, 'F32'], [5, 'Ratio'], [6, 'I64']]) {
    const name = base + suffix;
    if (row[column] === '-' || typeof m.f64[name] !== 'function') continue;
    test(`shared example: ${name}`, () => {
      const args = example(row);
      if (suffix === 'F32') {
        // The inventory examples are exactly representable as f32.
        assert.deepEqual(m.f64[name](...args), singleResult(m.f32[base](...args)));
        assert.deepEqual(m.f32[name](...args), m.f64[name](...args));
      } else if (suffix === 'Ratio') {
        assert.deepEqual(m.f64[name](...args.map(ratio)), m.f64[base](...args));
        assert.deepEqual(m.f32[name](...args.map(ratio)), m.f64[base](...args));
      } else {
        // Scale fractional examples to integers for the integer-only signature.
        const integers = args.map(value => value * 4);
        assert.deepEqual(m.f64[name](...integers.map(BigInt)), m.f64[base](...integers));
      }
    });
  }
}

test('ratios round once at halfway points and near the 64-bit bounds', () => {
  const half = 2n ** 53n;
  assert.equal(m.f64.absErrorRatio({ num: half + 1n, den: half }, 1n), 0);
  assert.equal(m.f64.absErrorRatio({ num: half + 3n, den: half }, 1n), 2 ** -51);
  assert.equal(m.f64.absErrorRatio({ num: -(half + 3n), den: half }, -1n), 2 ** -51);
  assert.equal(m.f64.absErrorRatio({ num: 1n, den: 2n ** 63n }, 0n), 2 ** -63);
  assert.equal(m.f64.absErrorRatio({ num: 2n ** 63n - 1n, den: 2n ** 64n - 1n }, 0n), 0.5);
  // Division of separately rounded components would incorrectly produce 1 here.
  assert.equal(m.f64.absErrorRatio({ num: half + 1n, den: half + 3n }, 1n), 2 ** -52);
  for (const bad of [1, null, { num: 1, den: 2n }])
    assert.throws(() => m.f64.absErrorRatio(bad, 0n), VerifyError);
  assert.equal(m.f64.absErrorRatio({ num: 1n, den: -2n }, 0n), 0.5);
  assert.throws(() => m.f64.absErrorI64({ num: 1n, den: 1n }, 0n), VerifyError);
});
