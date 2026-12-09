// Package test of @ricemath/verify (node --test): build output, npm pack file list, install of the
// tarball, load() with no argument and load(bytes), one value against the recorded fixture results.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const run = (/** @type {string} */ cmd, /** @type {string[]} */ args, /** @type {string} */ cwd) =>
  execFileSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });

/** @type {string} */ let tmp;
/** @type {any} */ let packed;
/** @type {string} */ let installed;

before(async () => {
  run('bash', [join(root, 'wasm/build-npm.sh'), '--quiet'], root);
  tmp = await mkdtemp(join(tmpdir(), 'ricemath-verify-npm-'));
  [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
  const app = join(tmp, 'app');
  await mkdir(app);
  await writeFile(join(app, 'package.json'), '{"name":"app","version":"1.0.0","private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    '--cache', join(tmp, 'cache'), join(tmp, packed.filename)], app);
  installed = join(app, 'node_modules/@ricemath/verify');
});

after(async () => {
  if (tmp) await rm(tmp, { recursive: true, force: true });
});

test('wasm/build-npm.sh puts the module and the licence files into wasm/js', () => {
  for (const f of ['verify.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(existsSync(join(pkgDir, f)), `${f} is missing`);
  }
});

test('package.json: no private key, root Cargo.toml version, files list', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  assert.equal('private' in pkg, false);
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = /^version\s*=\s*"([^"]+)"/mu.exec(cargo);
  assert(version);
  assert.equal(pkg.version, version[1]);
  assert.equal(pkg.name, '@ricemath/verify');
  for (const f of ['verify.wasm', 'verify.js', 'verify.d.ts', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(pkg.files.includes(f), `files list lacks ${f}`);
  }
});

test('package.json repository, homepage, bugs and keywords name the repository in Cargo.toml', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repo = /^repository\s*=\s*"([^"]+)"/mu.exec(cargo);
  assert(repo, 'Cargo.toml has no repository field');
  assert.equal(pkg.repository?.url, `git+${repo[1]}.git`, 'package.json field repository.url differs from Cargo.toml repository');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field repository.directory is not wasm/js');
  assert(String(pkg.homepage).startsWith(repo[1]), 'package.json field homepage does not start with the Cargo.toml repository');
  assert(String(pkg.bugs?.url).startsWith(repo[1]), 'package.json field bugs.url does not start with the Cargo.toml repository');
  assert(Array.isArray(pkg.keywords) && pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'),
    'package.json field keywords lacks webassembly or wasm');
});

test('no file of the packed tarball contains the text ricemath-verify-rust', async () => {
  for (const f of packed.files.map((/** @type {{path: string}} */ f) => f.path)) {
    const text = await readFile(join(installed, f), 'utf8').catch(() => '');
    assert(!text.includes('ricemath-verify-rust'), `file ${f} in the tarball names ricemath-verify-rust`);
  }
});

test('the tarball lists the .wasm file and no file outside the files list', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const allowed = new Set([...pkg.files, 'package.json']);
  const paths = packed.files.map((/** @type {{path: string}} */ f) => f.path).sort();
  assert(paths.includes('verify.wasm'));
  for (const p of paths) assert(allowed.has(p), `unexpected file ${p} in the tarball`);
  console.log(`npm pack file list: ${paths.join(' ')}`);
});

test('load() with no argument and load(bytes) give the recorded fixture result', async () => {
  const { load } = await import(pathToFileURL(join(installed, 'verify.js')).href);
  const fromFile = await load();
  const fromBytes = await load(await readFile(join(installed, 'verify.wasm')));
  let tsvPath = join(root, 'target/wasm/fixture_results.tsv');
  if (!existsSync(tsvPath)) {
    tsvPath = join(tmp, 'fixture_results.tsv');
    await writeFile(tsvPath, run('cargo', ['run', '--quiet', '-p', 'ricemath-verify-wasm',
      '--example', 'fixture_results'], root));
  }
  const index = fromFile.functionNames.indexOf('abs_error');
  assert(index >= 0);
  const rows = (await readFile(tsvPath, 'utf8')).split('\n').map((l) => l.split('\t'));
  const row = rows.find((c) => c[0] === 'R' && c[1] === 'f64' && Number(c[2]) === index && c[6] === '0');
  assert(row, 'no recorded f64 abs_error row with status 0');
  const args = row[4].split(',').map((h) => BigInt(`0x${h}`));
  const hex = (/** @type {Float64Array} */ out) => {
    const v = new DataView(out.buffer, out.byteOffset, out.byteLength);
    return Array.from({ length: out.length },
      (_, i) => v.getBigUint64(8 * i, true).toString(16).padStart(16, '0')).join(',');
  };
  assert.equal(hex(fromFile.f64.call('abs_error', args)), row[5]);
  assert.equal(hex(fromBytes.f64.call('abs_error', args)), row[5]);
  assert.equal(fromBytes.version, fromFile.version);
});
