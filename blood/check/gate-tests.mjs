// Given invalid package copies or test summaries, the offline gate must reject them.
import assert from 'node:assert/strict';
import { mkdtempSync, cpSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { checkPackage, checkSummary } from '../../tools/blood_gate.mjs';

const root = resolve('.');
test('clean native package and exact live summary', () => {
  assert.ok(checkPackage(root) > 0);
  checkSummary('ok listed=0 picked=7 executed=7 passed=7 failed=0 skipped=0 refused=0\n', 7);
});
for (const summary of [
  'picked=6 executed=6 passed=6 failed=0 skipped=0 refused=0',
  'ok listed=1 picked=7 executed=7 passed=7 failed=0 skipped=0 refused=0',
  'picked=7 executed=7 passed=7 failed=0 skipped=0 refused=0\npicked=7 executed=7 passed=7 failed=0 skipped=0 refused=0',
  '', 'picked=0 executed=0 passed=0 failed=0 skipped=0 refused=0',
  'picked=7 executed=0 cached=7', 'picked=7 executed=7 passed=6 failed=1 skipped=0 refused=0',
  'picked=7 executed=7 passed=7 failed=0 skipped=1 refused=0',
  'picked=7 executed=7 passed=7 failed=0 skipped=0 refused=1',
  'picked=7 executed=7 passed=7 failed=0 skipped=0 refused=0 cached=7']) {
  test(`reject malformed or incomplete summary: ${summary}`, () => {
    assert.throws(() => checkSummary(summary, 7));
  });
}
const mutations = [
  ['verify/package.blood', s => s.replace('caps: []', 'caps: [.Fs]')],
  ['verify/package.blood', s => s.replace('0.1.2', '9.9.9')],
  ['verify/package.blood', s => s.replace('caps:', 'deps: [], caps:')],
  ['verify/package.blood', s => s.replace('caps:', 'test_deps: [], caps:')],
  ['verify/package.blood', s => s.replace('caps:', 'ffi: [], caps:')],
  ['check/package.blood', s => s.replace('caps:', 'ffi: [], caps:')],
  ['workspace.blood', s => s.replace('toolchain: "0.0.25"', '')],
  ['verify/metric.blood', s => s + '\nextern fn foreign()\n'],
  ['verify/metric.blood', s => s + '\npriv fn denied() needs { std.sys.Fs } {}\n'],
  ...['exp', 'exp2', 'expm1', 'ln', 'log1p', 'log2', 'log10', 'pow', 'sin', 'cos',
    'sin_cos', 'tan', 'asin', 'acos', 'atan', 'atan2', 'sinh', 'cosh', 'tanh', 'cbrt',
    'hypot', 'erf', 'erfc'].map(name => ['verify/metric.blood', s => s + `\npriv fn denied() { std.f64.${name}(1.0) }\n`]),
];
for (const [i, [file, mutate]] of mutations.entries()) {
  test(`reject native boundary violation ${i}: ${file}`, () => {
    const dir = mkdtempSync(join(tmpdir(), 'blood-package-'));
    cpSync(join(root, 'blood'), join(dir, 'blood'), { recursive: true, filter: p => !p.split('/').includes('.blood') });
    for (const name of ['Cargo.toml', '.gitignore']) cpSync(join(root, name), join(dir, name));
    const path = join(dir, 'blood', file);
    writeFileSync(path, mutate(readFileSync(path, 'utf8')));
    assert.throws(() => checkPackage(dir), error => error.message.includes(file));
  });
}
test('comments and private math implementations are permitted', () => {
  const dir = mkdtempSync(join(tmpdir(), 'blood-private-'));
  cpSync(join(root, 'blood'), join(dir, 'blood'), { recursive: true, filter: p => !p.split('/').includes('.blood') });
  for (const name of ['Cargo.toml', '.gitignore']) cpSync(join(root, name), join(dir, name));
  writeFileSync(join(dir, 'blood/verify/private.blood'), 'namespace ricemath_verify\n/* extern fn x() /* nested */ */\n// std.f64.sin(1.0)\npriv fn sin(x: f64) -> f64 { x }\n');
  assert.ok(checkPackage(dir) > 0);
});

test('missing Blood fails before package checks with no skip or pass', () => {
  const gate = readFileSync('tools/gate.sh', 'utf8');
  const requireTool = gate.split('\n').find(line => line.startsWith('require_tool()'));
  const empty = mkdtempSync(join(tmpdir(), 'blood-path-'));
  const result = spawnSync('/bin/bash', ['--noprofile', '--norc', '-euo', 'pipefail', '-c', `${requireTool}\nstep() { :; }\n. tools/gate.d/65-blood.sh`], {
    env: { PATH: empty }, encoding: 'utf8', timeout: 1000,
  });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /(?:^|\n)MISSING TOOL: blood\n$/);
  assert.doesNotMatch(result.stderr, /skip|pass/i);
  assert.equal(result.stdout, '');
});

test('Blood part runs once after languages and before repository checks', () => {
  const gate = readFileSync('tools/gate.sh', 'utf8');
  const source = '. ./tools/gate.d/65-blood.sh';
  assert.equal(gate.split(source).length - 1, 1);
  assert.ok(gate.indexOf(source) > gate.indexOf('step "Visual Basic package tests"'));
  assert.ok(gate.indexOf(source) < gate.indexOf('for part in tools/gate.d/'));
  assert.ok(gate.includes('[ "$part" != tools/gate.d/65-blood.sh ] || continue'));
  const part = readFileSync('tools/gate.d/65-blood.sh', 'utf8');
  assert.equal((part.match(/^step "Blood/gm) ?? []).length, 1);
  assert.ok(readFileSync('CHANGELOG.d/verify-blood-gate.md', 'utf8').startsWith('- '));
});
