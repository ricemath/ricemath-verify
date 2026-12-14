// README test of @ricemath/verify (node --test): every example block of wasm/js/README.md runs on the built
// package and prints what the text block after it shows; section order; each function has its section; links.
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
const SECTIONS = ['# @ricemath/verify, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const FUNCTIONS = ['ulpDistance', 'ulpSize', 'ulpError', 'class', 'classMatch', 'absError', 'relError', 'check',
  'firstPassing', 'l2Norm', 'relL2Error', 'relMaxError', 'maxAbsError', 'xBin', 'errorBin', 'writeSummary',
  'writeMarkdown', 'parseTable', 'readFile', 'parseF64', 'parseF32', 'parseExpect', 'list', 'writeReprF64'];
const FIELDS = ['**In plain words:**', '**Call:**', '**Single precision:**', '**Inputs:**', '**Result:**',
  '**Errors:**', '**Example:**', '**Method:**'];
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
      if (!link.startsWith('https://') && !link.startsWith('#')) {
        out.push(`line ${i + 1} has a link that does not start with https:// or #: ${link}`);
      }
    }
  });
  return out;
}

/** @param {string} text @returns {{ code: string, expected: string }[]} the js blocks that have a text block after them */
function examples(text) {
  return [...text.matchAll(/```js\n((?:(?!```)[\s\S])*)```\n\n(?:Output:\n\n)?```text\n([\s\S]*?)```/g)]
    .map((m) => ({ code: m[1], expected: m[2].trimEnd() }));
}

test('each example block runs on the built package and prints the text block after it', async () => {
  const text = await readFile(join(pkgDir, 'README.md'), 'utf8');
  const found = examples(text);
  assert(found.length >= FUNCTIONS.length + 2, `only ${found.length} examples`);
  if (!existsSync(join(pkgDir, 'verify.wasm'))) {
    copyFileSync(join(root, 'target/wasm/ricemath_verify_wasm.wasm'), join(pkgDir, 'verify.wasm'));
  }
  const url = pathToFileURL(join(pkgDir, 'verify.js')).href;
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-verify-readme-'));
  try {
    for (const [i, { code, expected }] of found.entries()) {
      const file = join(tmp, `example${i}.mjs`);
      const head = code.includes('import ') ? '' : `import { load } from ${JSON.stringify(url)};\nconst m = await load();\n`;
      await writeFile(file, head + code.replace("'@ricemath/verify'", JSON.stringify(url)));
      const out = execFileSync('node', [file], { encoding: 'utf8', cwd: pkgDir });
      assert.equal(out.trimEnd(), expected, `example ${i + 1}:\n${code}`);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('each function has its own section with the fields in order', async () => {
  const text = await readFile(join(pkgDir, 'README.md'), 'utf8');
  for (const name of FUNCTIONS) {
    const start = text.indexOf(`\n### \`${name}\`\n`);
    assert(start >= 0, `no section for ${name}`);
    const end = text.indexOf('\n### ', start + 5);
    const body = text.slice(start, end < 0 ? undefined : end);
    let at = 0;
    for (const field of FIELDS) {
      const next = body.indexOf(`- ${field}`, at);
      assert(next >= at, `${name}: field ${field} is missing or out of order`);
      at = next;
    }
  }
});

test('the sections are in the order of the row and every link is absolute or inside the page', async () => {
  const text = await readFile(join(pkgDir, 'README.md'), 'utf8');
  assert.deepEqual(headings(text).filter((h) => !h.startsWith('## Demo')), SECTIONS);
  assert.deepEqual(problems(text), []);
});

test('a line that names the old repository name, or a link without https, fails and names the line', () => {
  const bad = problems(`# x\nsee https://github.com/ricemath/${OLD_NAME}\n[a](docs/wasm.md)\n[b](#ok)\n`);
  assert.equal(bad.length, 2);
  assert(bad.some((p) => p.startsWith('line 2 names')));
  assert(bad.some((p) => p.startsWith('line 3 has a link')));
});
