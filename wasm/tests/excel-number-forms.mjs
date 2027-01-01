// Exercise the Excel consumers of the wrapper through the Node test runner.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

test('Excel consumers keep their results and package the number-form runtime', { timeout: 59000 }, () => {
  const env = { ...process.env,
    RICEMATH_VERIFY_WASM: 'target/wasm/ricemath_verify_wasm.wasm',
    RICEMATH_VERIFY_RESULTS: 'target/wasm/fixture_results.tsv' };
  delete env.NODE_TEST_CONTEXT;
  const result = spawnSync(process.execPath, ['--experimental-strip-types', '--test', '--test-reporter=tap',
    'excel/tests/replay.test.ts', 'excel/tests/dispatch.test.ts', 'excel/tests/part3.test.ts',
    'excel/tests/addin.test.ts', 'excel/tests/docs.test.ts'], {
    cwd: new URL('../../', import.meta.url),
    env,
    encoding: 'utf8', timeout: 55000, maxBuffer: 4 * 1024 * 1024,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /# tests [1-9][0-9]*/u);
  console.log(result.stdout);
});
