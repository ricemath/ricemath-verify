// Given invalid package copies or test summaries, the offline gate must reject them.
import assert from 'node:assert/strict';
import { mkdtempSync, cpSync, readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { checkNames, checkPackage, checkPage, checkSummary } from '../../tools/blood_gate.mjs';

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
  ...['log10', 'log2'].map(name => [`check/math_${name}.blood`, s => s.replace('input: f64', 'input: f32')]),
  ['verify/package.blood', s => s.replace('caps: []', 'caps: [.Fs]')],
  ['verify/package.blood', s => s.replace('0.1.2', '9.9.9')],
  ['verify/package.blood', s => s.replace('caps:', 'deps: [], caps:')],
  ['verify/package.blood', s => s.replace('caps:', 'test_deps: [], caps:')],
  ['verify/package.blood', s => s.replace('caps:', 'ffi: [], caps:')],
  ['check/package.blood', s => s.replace('caps:', 'ffi: [], caps:')],
  ['workspace.blood', s => s.replace('toolchain: "0.0.25"', '')],
  ...['verify/metric.blood', 'check/main.blood'].flatMap(file => [
    [file, s => s + '\nextern fn foreign()\n'],
    [file, s => s + '\nextern service Foreign {}\n'],
  ]),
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

// Given the private logarithm ports, inspection proves attribution and package visibility.
for (const name of ['log10', 'log2']) {
  test(`private ${name} port retains libm source attribution`, { timeout: 1000 }, () => {
    const text = readFileSync(`blood/verify/math_${name}.blood`, 'utf8');
    const header = text.split(`priv fn ${name}(`)[0];
    assert.ok(header.includes(`origin: FreeBSD /usr/src/lib/msun/src/e_${name}.c`));
    for (const line of [
      'Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.',
      'Developed at SunSoft, a Sun Microsystems, Inc. business.',
      'Permission to use, copy, modify, and distribute this',
      'software is freely granted, provided that this notice',
      'is preserved.',
    ]) assert.ok(header.includes(line));
    assert.ok(text.includes(`priv fn ${name}(input: f64) -> f64`));
    assert.ok(!text.includes('pub fn'));
    assert.ok(!text.includes('Not ported:'));
    assert.ok(readFileSync('PROVENANCE.d/blood-logarithms.libm.md', 'utf8').includes(`src/math/${name}.rs`));
    assert.ok(readFileSync('NOTICE', 'utf8').includes(`math_${name}.blood`));
  });
  test(`${name} exact-bit tests retain special inputs and boundary neighbors`, { timeout: 1000 }, () => {
    const text = readFileSync(`blood/verify/math_${name}_tests.blood`, 'utf8');
    assert.ok(text.includes('@timeout(ms: 1000)'));
    const inputs = new Set([...text.matchAll(/from_bits\(0x([0-9a-f]{16})\)/g)].map(m => BigInt(`0x${m[1]}`)));
    for (const bits of [0n, 1n, 2n, 0x8000000000000000n, 0x8000000000000001n,
      0x7fefffffffffffffn, 0x7ff0000000000000n, 0xfff0000000000000n,
      0x7ff8000000000000n, 0x7ff8000000000123n, 0x7ff0000000000001n,
      0xfff8000000000123n, 0xfff0000000000001n, 0xbff0000000000000n]) assert.ok(inputs.has(bits));
    for (const bits of [0x0010000000000000n, 0x3ff0000000000000n,
      0x3ff0000100000000n, 0x7ff0000000000000n, 0x8000000000000000n,
      0x0006a09e00000000n, 0x0016a09e00000000n, 0x3fe6a09e00000000n,
      0x3ff6a09e00000000n, 0x4006a09e00000000n, 0x7fe6a09e00000000n]) {
      for (const offset of [-1n, 0n, 1n]) assert.ok(inputs.has(bits + offset));
    }
    assert.equal((text.match(/assert\(/g) ?? []).length, inputs.size);
    assert.equal((text.match(/\.to_bits\(\) == 0x[0-9a-f]{16}/g) ?? []).length, inputs.size);
  });
}

// Given the gate commands, all compilation remains Blood-only with bounded offline invocations.
test('Blood gate builds no foreign library and keeps every invocation offline', { timeout: 1000 }, () => {
  const part = readFileSync('tools/gate.d/65-blood.sh', 'utf8');
  assert.doesNotMatch(part, /(?:LD_LIBRARY_PATH|DYLD_LIBRARY_PATH|LIBRARY_PATH|RUSTFLAGS|capi\/|\brustc\b|\b(?:cc|gcc|clang)\b|cargo\s+build)/);
  const calls = part.split('\n').filter(line => /\bblood (?:check|test|lint|build)\b/.test(line));
  assert.equal(calls.length, 5);
  for (const line of calls) {
    assert.ok(line.includes('ulimit -v 8388608'));
    assert.ok(line.includes('BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood'));
  }
  assert.equal((part.match(/--example blood_table/g) ?? []).length, 2);
  assert.match(part, /^cmp target\/blood\/table.tsv target\/blood\/table-again.tsv$/m);
});

// Given a foreign artifact or linker entry in any package, boundary validation rejects it before compilation.
for (const [file, text] of [
  ['verify/foreign.rs', 'pub fn foreign() {}'],
  ['check/foreign.c', 'void foreign(void) {}'],
  ['example/libforeign.a', 'foreign archive'],
  ['example/libforeign.so', 'foreign shared object'],
  ['example/package.blood', 'Package { name: "foreign", ffi: ["foreign"] }'],
  ['bench/package.blood', 'Package { name: "bench", deps: [Dep { name: "ricemath_verify" }], caps: [], ffi: ["foreign"] }'],
  ['bench/libforeign.a', 'foreign archive'],
]) {
  test(`reject foreign linkage input ${file}`, { timeout: 1000 }, () => {
    const dir = mkdtempSync(join(tmpdir(), 'blood-link-'));
    cpSync(join(root, 'blood'), join(dir, 'blood'), { recursive: true, filter: p => !p.split('/').includes('.blood') });
    for (const name of ['Cargo.toml', '.gitignore']) cpSync(join(root, name), join(dir, name));
    const path = join(dir, 'blood', file);
    mkdirSync(join(path, '..'), { recursive: true });
    writeFileSync(path, text);
    assert.throws(() => checkPackage(dir), error => error.message.includes(file));
  });
}

// Given the change-log parts, joining includes this change exactly once even in a fresh checkout.
test('logarithm change-log entry joins exactly once', { timeout: 1000 }, () => {
  const entry = readFileSync('CHANGELOG.d/blood-logarithms-replay.md', 'utf8').trim();
  const joined = spawnSync('python3', ['-I', 'tools/parts.py', '--show', 'CHANGELOG.md'], {
    encoding: 'utf8', timeout: 1000,
  });
  assert.equal(joined.status, 0, joined.stderr);
  assert.equal(joined.stdout.split(entry).length - 1, 1);
});

// Given the four-module port, the public API, timeout bounds and change log remain explicit.
test('four module ports have native tests and no omitted public mappings', { timeout: 1000 }, () => {
  const expected = {
    tolerance: ['abs_rel', 'ulps', 'check', 'first_passing', 'min_abs', 'min_rel'],
    fractional: ['ulp_error', 'signed_ulp_error', 'max_ulp_error'],
    batch: ['abs_error_batch', 'rel_error_batch', 'ulp_size_batch', 'ulp_error_batch', 'signed_ulp_error_batch'],
    vector: ['l1_norm', 'l2_norm', 'rel_l1_error', 'rel_l2_error', 'rel_max_error', 'max_abs_error', 'max_ulp_distance'],
  };
  for (const [module, names] of Object.entries(expected)) {
    const source = readFileSync(`blood/verify/${module}.blood`, 'utf8');
    const tests = readFileSync(`blood/verify/${module}_tests.blood`, 'utf8');
    const forms = module === 'batch' ? names : names.flatMap(n => [n, `${n}_f32`]);
    for (const name of forms) assert.ok(source.includes(`pub fn ${name}(`), `${module}: ${name}`);
    assert.ok(tests.includes('@timeout(ms: 1000)'));
    assert.equal((tests.match(/^test /gm) ?? []).length, (tests.match(/^@timeout\(ms: 1000\)/gm) ?? []).length);
  }
});
test('four-module change-log entry joins exactly once', { timeout: 1000 }, () => {
  const entry = readFileSync('CHANGELOG.d/blood-batch-vector.md', 'utf8').trim();
  assert.ok(entry.startsWith('- '));
  assert.equal(entry.split('\n').length, 1);
  const joined = spawnSync('python3', ['-I', 'tools/parts.py', '--show', 'CHANGELOG.md'], { encoding: 'utf8', timeout: 1000 });
  assert.equal(joined.status, 0, joined.stderr);
  assert.equal(joined.stdout.split(entry).length - 1, 1);
});

// Given the score port, the public API, omissions, timeout bounds and change log remain explicit.
test('score port has native tests, explicit omissions and no foreign calls', { timeout: 1000 }, () => {
  const source = readFileSync('blood/verify/score.blood', 'utf8');
  const tests = readFileSync('blood/verify/score_tests.blood', 'utf8');
  for (const name of ['growth_fit', 'growth_fit_f32', 'Score.new', 'Score.add', 'ScoreF32.new', 'ScoreF32.add',
    'Score.cases', 'Score.passed', 'Score.failed', 'Score.class_mismatches', 'Score.unscored', 'Score.max_ulps',
    'Score.max_abs', 'Score.tiers', 'Score.histogram']) {
    assert.ok(source.includes(`pub fn ${name}(`), `score: ${name}`);
  }
  assert.ok(source.includes('pub fn write_summary<W: Write>('));
  assert.ok(source.includes('pub fn write_summary_f32<W: Write>('));
  assert.ok(source.startsWith('namespace ricemath_verify\n\n// Not ported: growth_fit_ratio:'));
  assert.ok(!/\bextern\b/.test(source + tests));
  assert.equal((tests.match(/^test /gm) ?? []).length, (tests.match(/^@timeout\(ms: 1000\)/gm) ?? []).length);
});
test('report port has native tests, no foreign calls and no omission', { timeout: 1000 }, () => {
  const source = readFileSync('blood/verify/report.blood', 'utf8');
  const tests = readFileSync('blood/verify/report_tests.blood', 'utf8');
  assert.ok(source.includes('pub fn write_markdown<W: Write>('));
  assert.ok(source.includes('pub fn write_markdown_f32<W: Write>('));
  assert.ok(!/\bextern\b/.test(source + tests));
  assert.equal((tests.match(/^test /gm) ?? []).length, (tests.match(/^@timeout\(ms: 1000\)/gm) ?? []).length);
});
test('score change-log entry joins exactly once', { timeout: 1000 }, () => {
  const entry = readFileSync('CHANGELOG.d/blood-score.md', 'utf8').trim();
  assert.ok(entry.startsWith('- '));
  assert.equal(entry.split('\n').length, 1);
  const joined = spawnSync('python3', ['-I', 'tools/parts.py', '--show', 'CHANGELOG.md'], { encoding: 'utf8', timeout: 1000 });
  assert.equal(joined.status, 0, joined.stderr);
  assert.equal(joined.stdout.split(entry).length - 1, 1);
});

// Given a copy of the repository files that the checks read, a change must fail and name the fault.
function copy() {
  const dir = mkdtempSync(join(tmpdir(), 'blood-page-'));
  cpSync(join(root, 'blood'), join(dir, 'blood'), { recursive: true, filter: p => !p.split('/').includes('.blood') });
  cpSync(join(root, 'src'), join(dir, 'src'), { recursive: true });
  return dir;
}
const page = dir => join(dir, 'blood/README.md');
const output = 'ulp distance: 1\nwithin 2 ulps: true\nerror: input got must be finite\n';
test('page and names of the clean tree pass', () => {
  assert.ok(checkNames(root) > 0);
  checkPage(root, output);
});
test('a public function of src/ that is in no list fails and is named', () => {
  const dir = copy();
  writeFileSync(join(dir, 'src/extra.rs'), 'pub fn brand_new_function() {}\n');
  assert.throws(() => checkNames(dir), error => error.message.includes('brand_new_function'));
});
test('a function with a Not ported line that is not on the page fails', () => {
  const dir = copy();
  writeFileSync(page(dir), readFileSync(page(dir), 'utf8').replace('read_file (', 'x ('));
  assert.throws(() => checkNames(dir), error => error.message.includes('read_file'));
});
test('a changed example code or output fails', () => {
  assert.throws(() => checkPage(root, output + 'more\n'), error => error.message.includes('output'));
  const dir = copy();
  writeFileSync(join(dir, 'blood/example/main.blood'), readFileSync(join(dir, 'blood/example/main.blood'), 'utf8') + '\n// x\n');
  assert.throws(() => checkPage(dir, output), error => error.message.includes('code'));
});
test('an extern in the example fails', () => {
  const dir = copy();
  const file = join(dir, 'blood/example/main.blood');
  writeFileSync(file, readFileSync(file, 'utf8') + '\nextern fn foreign()\n');
  for (const name of ['Cargo.toml', '.gitignore']) cpSync(join(root, name), join(dir, name));
  assert.throws(() => checkPackage(dir), error => error.message.includes('example'));
});

// Given the benchmark package, its functions have the Bencher form, fixed inputs and a live result.
test('benchmark package: at most 40 functions of the Bencher form, each returns its result', { timeout: 1000 }, () => {
  const source = readFileSync(join(root, 'blood/bench/main.blood'), 'utf8');
  const names = [...source.matchAll(/^pub fn (bench_\w+)\(mut b: std\.perf\.Bencher\) -> u64 \{$/gm)].map(m => m[1]);
  assert.ok(names.length > 0 && names.length <= 40);
  assert.equal((source.match(/^pub fn /gm) ?? []).length, names.length);
  assert.equal((source.match(/while b\.step\(\) \{/g) ?? []).length, names.length);
  assert.ok(!/\b(?:extern|needs|fails|requires)\b/.test(source.replace(/\/\/.*$/gm, '')));
  const page = readFileSync(join(root, 'blood/PERFORMANCE.md'), 'utf8');
  assert.ok(!page.includes('<!-- user-page -->'));
  for (const name of ['before', 'Coverage', 'Not ported']) assert.ok(page.includes(name), name);
});

// Given the Blood step, it compiles the benchmark package and neither runs nor compares benchmarks.
test('Blood step compiles blood/bench with blood check only', { timeout: 1000 }, () => {
  const part = readFileSync(join(root, 'tools/gate.d/65-blood.sh'), 'utf8');
  assert.doesNotMatch(part, /blood (?:bench|profile)/);
  assert.match(part, /blood check\)/);
  assert.match(readFileSync(join(root, 'blood/workspace.blood'), 'utf8'), /"bench"/);
});
