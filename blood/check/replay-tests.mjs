// Given a fresh Rust table, prove representation, fixture coverage and corrupt-table rejection.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { tmpdir } from 'node:os';

const table = resolve(process.argv[2] ?? 'target/blood/table.tsv');
const executable = resolve(process.argv[3] ?? 'target/blood/check');
const rows = readFileSync(table, 'utf8').trimEnd().split('\n');
const counts = new Map();
const inputs = new Set();
const floats = new Set(['ulp_distance', 'ulp_size', 'class', 'class_match', 'abs_error', 'rel_error']);
for (const row of rows) {
  const [name, args, result, extra] = row.split('\t');
  assert.equal(extra, undefined);
  assert.notEqual(result, undefined);
  counts.set(name, (counts.get(name) ?? 0) + 1);
  inputs.add(`${name}\t${args}`);
  const base = name.replace(/_f32$/, '');
  if (floats.has(base)) {
    for (const input of args.split(',')) {
      assert.match(input, name.endsWith('_f32') ? /^[0-9a-f]{8}$/ : /^[0-9a-f]{16}$/);
    }
  }
  if (name === 'list') assert.match(args, /^\d+\|/);
  if (name.startsWith('ulp_distance') && result !== 'none') assert.match(result, /^\d+$/);
  if (['ulp_size', 'ulp_size_f32', 'abs_error', 'abs_error_f32', 'rel_error', 'rel_error_f32', 'parse_f64', 'parse_f32', 'parse_f64_f32'].includes(name) && !result.includes('|')) {
    assert.match(result, name.endsWith('_f32') ? /^[0-9a-f]{8}$/ : /^[0-9a-f]{16}$/);
  }
}
for (const [name, count] of counts) assert.ok(count >= 3, name);
for (const file of ['exact', 'fft', 'solar', 'values']) {
  for (const line of readFileSync(`tests/fixtures/${file}.tsv`, 'utf8').split('\n')) {
    if (line.startsWith('#') || line === '') continue;
    let [name, type, args] = line.split('\t');
    if (floats.has(name)) {
      if (type === 'f32') name += '_f32';
      args = args.replaceAll('0x', '');
    } else if (['parse_f64', 'parse_f32', 'parse_expect', 'list', 'write_repr_f64', 'write_repr_f32'].includes(name)) {
      if (name.startsWith('write_repr')) args = args.replaceAll('0x', '');
      if (name === 'list') args = `${args.charCodeAt(0)}${args.slice(1)}`;
    } else continue;
    assert.ok(inputs.has(`${name}\t${args}`), `${file}: missing ${name} ${args}`);
  }
}
for (const name of ['ulp_distance', 'ulp_distance_f32', 'ulp_size', 'ulp_size_f32', 'class', 'class_f32', 'class_match', 'class_match_f32', 'abs_error', 'abs_error_f32', 'rel_error', 'rel_error_f32', 'parse_f64', 'parse_f32', 'parse_f64_f32', 'parse_expect', 'list', 'write_repr_f64', 'write_repr_f32', 'error']) {
  assert.ok(counts.has(name), name);
}
// All four module APIs must be mapped, with at least three cases for every form.
const moduleNames = ['abs_rel', 'ulps', 'check', 'first_passing', 'min_abs', 'min_rel',
  'ulp_error', 'signed_ulp_error', 'max_ulp_error', 'l1_norm', 'l2_norm',
  'rel_l1_error', 'rel_l2_error', 'rel_max_error', 'max_abs_error', 'max_ulp_distance'];
const batchNames = ['abs_error_batch', 'rel_error_batch', 'ulp_size_batch',
  'ulp_error_batch', 'signed_ulp_error_batch'];
for (const name of [...moduleNames.flatMap(n => [n, `${n}_f32`]), ...batchNames]) {
  assert.ok((counts.get(name) ?? 0) >= 3, `missing module mapping: ${name}`);
}
const tableNames = ['parse_table', 'header_lines', 'header', 'column_count', 'column', 'column_name',
  'record_count', 'records', 'line', 'field', 'get'];
for (const name of tableNames) assert.ok((counts.get(name) ?? 0) >= 3, `missing table mapping: ${name}`);
for (const line of readFileSync('tests/fixtures/exact.tsv', 'utf8').split('\n')) {
  const [name, , args] = line.split('\t');
  if (name === 'parse_table') assert.ok(inputs.has(`${name}\t${args}`), `exact: missing parse_table ${args}`);
}
for (const module of ['tolerance', 'fractional', 'batch', 'vector', 'table']) {
  const source = readFileSync(`blood/verify/${module}.blood`, 'utf8');
  for (const [, name] of source.matchAll(/pub fn (\w+)\(/g)) {
    assert.ok(counts.has(name), `${module}: ported function without table lines: ${name}`);
  }
}
// Score: every ported function has table lines for both precisions, and every fixture score line is present.
const scoreNames = ['growth_fit', 'write_summary', 'write_markdown', 'score_new', 'score_add', 'score_cases', 'score_passed',
  'score_failed', 'score_class_mismatches', 'score_unscored', 'score_max_ulps', 'score_max_abs',
  'score_tiers', 'score_histogram'];
for (const name of scoreNames.flatMap(n => [n, `${n}_f32`])) {
  assert.ok((counts.get(name) ?? 0) >= 3, `missing score mapping: ${name}`);
}
{
  const source = readFileSync('blood/verify/score.blood', 'utf8');
  for (const [, name] of source.matchAll(/pub fn (?:(?:Score|ScoreF32)\.)?(\w+)[(<]/g)) {
    const form = name.endsWith('_f32') ? name : name;
    assert.ok([...counts.keys()].some(key => key === form || key === `score_${name}` || key === `score_${name}_f32`),
      `score: ported function without table lines: ${name}`);
  }
  for (const line of readFileSync('tests/fixtures/exact.tsv', 'utf8').split('\n')) {
    const [name, type, args] = line.split('\t');
    if (name !== 'write_summary') continue;
    const parts = args.replaceAll('0x', '').split('|');
    if (parts[2] === '-') parts[2] = '';
    assert.ok(inputs.has(`write_summary${type === 'f32' ? '_f32' : ''}\t${parts.join('|')}`), `exact: missing write_summary ${args}`);
  }
}
// Report: every fixture write_markdown line is present, and every ported report function has lines in both precisions.
{
  const source = readFileSync('blood/verify/report.blood', 'utf8');
  for (const [, name] of source.matchAll(/pub fn (\w+)[(<]/g)) {
    assert.ok((counts.get(name) ?? 0) >= 3, `report: ported function without table lines: ${name}`);
  }
  for (const line of readFileSync('tests/fixtures/exact.tsv', 'utf8').split('\n')) {
    const [name, type, args] = line.split('\t');
    if (name !== 'write_markdown') continue;
    const [title, ...rest] = args.replaceAll('0x', '').split('|');
    if (rest[2] === '-') rest[2] = '';
    assert.ok(inputs.has(`write_markdown${type === 'f32' ? '_f32' : ''}\t${[title, ...rest].join('|')}`), `exact: missing write_markdown ${args}`);
  }
}
// Fixture input coverage is independent of the Rust example and of Blood's fingerprint.
for (const file of ['tests/fixtures/exact.tsv', 'tests/fixtures/values.tsv',
  'tests/fixtures/fft.tsv', 'tests/fixtures/solar.tsv', 'tests/data/vector_l1.tsv']) {
  for (const line of readFileSync(file, 'utf8').split('\n')) {
    const [name, type, args] = line.split('\t');
    if (!moduleNames.includes(name)) continue;
    const form = name + (type === 'f32' ? '_f32' : '');
    const input = args.replaceAll('0x', '').replaceAll('-', '');
    assert.ok(inputs.has(`${form}\t${input}`), `${file}: missing ${form} ${input}`);
  }
}
for (const file of ['exact', 'values', 'fft', 'solar']) {
  for (const line of readFileSync(`tests/fixtures/${file}.tsv`, 'utf8').split('\n')) {
    const [name, type, args] = line.split('\t');
    if (type !== 'f64' || !batchNames.includes(`${name}_batch`)) continue;
    const [a, b = ''] = args.replaceAll('0x', '').split(',');
    assert.ok(inputs.has(`${name}_batch\t${a}|${b}|c01c000000000000`), `missing batch fixture: ${line}`);
  }
}
// These unit-test edges supplement fixture coverage and catch accidental catalog omissions.
for (const key of ['ulp_size\t0020000000000000', 'ulp_size_f32\t7f7fffff', 'class_f32\t807fffff', 'class_f32\tff800000', 'class\t7ff0000000000001', 'class_match\t7ff0000000000000,7fefffffffffffff', 'abs_error_f32\t3f800000,7f800000']) {
  assert.ok(inputs.has(key), `Rust unit-test edge: ${key}`);
}
// Given fresh logarithm rows, every branch boundary and the fixed exponent sweep must be present.
for (const name of ['log10', 'log2']) {
  const selected = rows.filter(row => row.startsWith(`${name}\t`));
  assert.ok(selected.length >= 2000, `${name}: missing fixed-sequence inputs`);
  for (const row of selected) {
    const [, arg, result] = row.split('\t');
    assert.match(arg, /^[0-9a-f]{16}$/);
    assert.match(result, /^[0-9a-f]{16}$/);
  }
  for (const value of [0n, 1n, 2n, 0x8000000000000000n, 0x7fefffffffffffffn,
    0x7ff8000000000000n, 0x7ff0000000000001n, 0xfff0000000000000n,
    0xfff8000000000123n, 0xfff0000000000001n, 0xbff0000000000000n]) {
    assert.ok(inputs.has(`${name}\t${value.toString(16).padStart(16, '0')}`));
  }
  for (const boundary of [0x0010000000000000n, 0x3ff0000000000000n,
    0x3ff0000100000000n, 0x7ff0000000000000n, 0x8000000000000000n,
    0x0006a09e00000000n, 0x0016a09e00000000n, 0x3fe6a09e00000000n,
    0x3ff6a09e00000000n, 0x4006a09e00000000n, 0x7fe6a09e00000000n]) {
    for (const offset of [-1n, 0n, 1n]) {
      assert.ok(inputs.has(`${name}\t${(boundary + offset).toString(16).padStart(16, '0')}`));
    }
  }
  const exponents = new Set(selected.map(row => Number((BigInt(`0x${row.split('\t')[1]}`) >> 52n) & 2047n)));
  for (let exponent = 0; exponent < 2047; exponent++) assert.ok(exponents.has(exponent));
  // Verify the entire fixed sequence, so duplicated rows cannot satisfy the input minimum.
  for (let index = 0n; index < 4094n; index++) {
    const bits = ((index / 2n) << 52n) | ((index * 0x0009e3779b97f4a7n) & 0x000fffffffffffffn);
    assert.ok(inputs.has(`${name}\t${bits.toString(16).padStart(16, '0')}`));
  }
  for (let exponent = 1n; exponent < 2047n; exponent++) {
    for (const offset of [-1n, 0n, 1n]) {
      const bits = (exponent << 52n) + 0x0006a09e00000000n + offset;
      assert.ok(inputs.has(`${name}\t${bits.toString(16).padStart(16, '0')}`));
    }
  }
}
const directory = mkdtempSync(join(tmpdir(), 'blood-replay-'));
function replay(name, lines, success) {
  const path = join(directory, `${name}.tsv`);
  writeFileSync(path, `${lines.join('\n')}\n`);
  const start = performance.now();
  try {
    const output = execFileSync('bash', ['-c', 'ulimit -v 8388608 && exec nice -n 10 "$1" "$2"', 'blood-replay', executable, path], { encoding: 'utf8', timeout: 10000, stdio: ['ignore', 'pipe', 'pipe'] });
    assert.ok(success, `${name}: accepted corruption`);
    assert.equal(output, `compared ${rows.length} lines\n`);
    process.stdout.write(output);
  } catch (error) {
    if (success || !error.status) throw error;
    const stderr = error.stderr.toString();
    if (name.endsWith('-changed-bit')) {
      assert.match(stderr, new RegExp(`mismatch ${name.split('-')[0]} inputs=3ff0000000000000 expected=0000000000000001 got=0000000000000000`));
    }
    const output = stderr.trimEnd().split('\n').at(-1);
    assert.match(output, /^ERROR: the Blood functions and the table/);
  }
  assert.ok(performance.now() - start < 60000);
  console.log(`PASS ${name}`);
}
// Given the replay build, it uses exactly the private implementation with only its namespace changed.
for (const name of ['log10', 'log2']) {
  const original = readFileSync(`blood/verify/math_${name}.blood`, 'utf8');
  const copied = readFileSync(join(resolve(executable, '..'), `work/check/math_${name}.blood`), 'utf8');
  assert.equal(copied, original.replace(/^namespace ricemath_verify /, 'namespace check '));
}
replay('fresh', rows, true);
replay('removed-line', rows.slice(1), false);
replay('duplicate-line', [...rows, rows[0]], false);
const bit = rows.findIndex(row => row.startsWith('ulp_size\t') && /^[0-9a-f]{16}$/.test(row.split('\t')[2]));
const changed = [...rows];
const [name, args, value] = changed[bit].split('\t');
changed[bit] = `${name}\t${args}\t${(BigInt(`0x${value}`) ^ 1n).toString(16).padStart(16, '0')}`;
replay('changed-bit', changed, false);
replay('unknown-function', ['unknown\t0000000000000000\t0000000000000000', ...rows], false);
replay('missing-function', rows.filter(row => !row.startsWith('class_f32\t')), false);
replay('missing-score-function', rows.filter(row => !row.startsWith('score_max_abs_f32\t')), false);
replay('unknown-score-function', ['score_unknown\t-|linear,0000000000000000,3ff0000000000000|\t-', ...rows], false);
const reason = rows.findIndex(row => row.startsWith('error\t'));
const badReason = [...rows];
badReason[reason] += ' changed reason';
replay('changed-reason', badReason, false);
console.log(`PASS coverage and representation: ${rows.length} rows, ${counts.size} forms`);

// Given a one-bit change to either logarithm result, replay must fail on that row.
for (const name of ['log10', 'log2']) {
  const changed = [...rows];
  const index = rows.findIndex(row => row.startsWith(`${name}\t3ff0000000000000\t`));
  const [fn, arg, result] = changed[index].split('\t');
  changed[index] = `${fn}\t${arg}\t${(BigInt(`0x${result}`) ^ 1n).toString(16).padStart(16, '0')}`;
  replay(`${name}-changed-bit`, changed, false);
  replay(`${name}-missing`, rows.filter(row => !row.startsWith(`${name}\t`)), false);
}
