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
