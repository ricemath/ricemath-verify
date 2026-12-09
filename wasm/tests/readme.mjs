// README test of @ricemath/verify (node --test): the first Node example of wasm/js/README.md runs on the
// built package and prints what its `// prints` comments give; section order; links; the old repository name.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync } from 'node:fs';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const SECTIONS = ['# @ricemath/verify', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
const OLD_NAME = ['ricemath-verify', 'rust'].join('-');

/** @param {string} text @returns {string[]} */
function headings(text) {
  let fence = false;
  /** @type {string[]} */ const found = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fence = !fence;
    else if (!fence && /^#{1,2} /.test(line)) found.push(line);
  }
  return found;
}

/** @param {string} text @returns {string[]} */
function problems(text) {
  /** @type {string[]} */ const out = [];
  text.split('\n').forEach((line, i) => {
    if (line.includes(OLD_NAME)) out.push(`line ${i + 1} names ${OLD_NAME}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|\b[a-z][a-z0-9+.-]*:\/\/[^\s)>`]*/g)) {
      const link = m[1] ?? m[0];
      if (!link.startsWith('https://')) out.push(`line ${i + 1} has a link that does not start with https://: ${link}`);
    }
  });
  return out;
}

test('the first Node example runs on the built package and prints the output of its comments', async () => {
  const text = await readFile(join(pkgDir, 'README.md'), 'utf8');
  const start = text.indexOf('## Example (Node)');
  const m = /```js\n([\s\S]*?)```/.exec(text.slice(start));
  assert(m, 'no js block after ## Example (Node)');
  const code = m[1];
  const expected = [...code.matchAll(/\/\/ prints (.*)$/gm)].map((x) => x[1]);
  assert(expected.length >= 2, 'the example has fewer than two `// prints` comments');
  if (!existsSync(join(pkgDir, 'verify.wasm'))) {
    copyFileSync(join(root, 'target/wasm/ricemath_verify_wasm.wasm'), join(pkgDir, 'verify.wasm'));
  }
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-verify-readme-'));
  try {
    const file = join(tmp, 'example.mjs');
    const url = JSON.stringify(pathToFileURL(join(pkgDir, 'verify.js')).href);
    await writeFile(file, code.replace("'@ricemath/verify'", url));
    const out = execFileSync('node', [file], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('the sections are in the order of the row and every link starts with https://', async () => {
  const text = await readFile(join(pkgDir, 'README.md'), 'utf8');
  assert.deepEqual(headings(text), SECTIONS);
  assert.deepEqual(problems(text), []);
});

test('a line that names the old repository name, or a link without https, fails and names the line', () => {
  const bad = problems(`# x\nsee https://github.com/ricemath/${OLD_NAME}\n[a](docs/wasm.md)\n`);
  assert(bad.some((p) => p.startsWith('line 2 names')));
  assert(bad.some((p) => p.startsWith('line 3 has a link')));
});
