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
// These unit-test edges supplement fixture coverage and catch accidental catalog omissions.
for (const key of ['ulp_size\t0020000000000000', 'ulp_size_f32\t7f7fffff', 'class_f32\t807fffff', 'class_f32\tff800000', 'class\t7ff0000000000001', 'class_match\t7ff0000000000000,7fefffffffffffff', 'abs_error_f32\t3f800000,7f800000']) {
  assert.ok(inputs.has(key), `Rust unit-test edge: ${key}`);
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
    const output = error.stderr.toString().trimEnd().split('\n').at(-1);
    assert.match(output, /^ERROR: the Blood functions and the table/);
  }
  assert.ok(performance.now() - start < 60000);
  console.log(`PASS ${name}`);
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
const reason = rows.findIndex(row => row.startsWith('error\t'));
const badReason = [...rows];
badReason[reason] += ' changed reason';
replay('changed-reason', badReason, false);
console.log(`PASS coverage and representation: ${rows.length} rows, ${counts.size} forms`);
