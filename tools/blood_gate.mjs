// Offline native-package boundaries and live Blood test accounting.
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const forbiddenMath = new Set(['exp', 'exp2', 'expm1', 'ln', 'log1p', 'log2', 'log10',
  'pow', 'sin', 'cos', 'sin_cos', 'tan', 'asin', 'acos', 'atan', 'atan2', 'sinh', 'cosh',
  'tanh', 'cbrt', 'hypot', 'erf', 'erfc']);

function requireThat(condition, file, reason) {
  if (!condition) throw new Error(`${file}: ${reason}`);
}

// Preserve strings as tokens; comment markers in strings are data. Block comments nest.
function tokens(text) {
  const out = [];
  let i = 0;
  while (i < text.length) {
    if (/\s/.test(text[i])) { i++; continue; }
    if (text.startsWith('//', i)) {
      const end = text.indexOf('\n', i);
      i = end < 0 ? text.length : end;
    } else if (text.startsWith('/*', i)) {
      let depth = 1;
      i += 2;
      while (i < text.length && depth) {
        if (text.startsWith('/*', i)) { depth++; i += 2; }
        else if (text.startsWith('*/', i)) { depth--; i += 2; }
        else i++;
      }
      requireThat(depth === 0, 'Blood source', 'unterminated comment');
    } else if (text[i] === '"') {
      const start = i++;
      while (i < text.length && text[i] !== '"') {
        if (text[i] === '\\') i++;
        i++;
      }
      requireThat(i < text.length, 'Blood source', 'unterminated string');
      out.push(text.slice(start, ++i));
    } else {
      const word = /^[A-Za-z_][A-Za-z_0-9]*/.exec(text.slice(i));
      out.push(word ? word[0] : text[i]);
      i += word ? word[0].length : 1;
    }
  }
  return out;
}

function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap(entry => {
    if (entry.name === '.blood') return [];
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path) : [path];
  });
}

export function checkPackage(root) {
  const read = name => readFileSync(join(root, name), 'utf8');
  const compact = name => tokens(read(name)).join('');
  const exact = (file, expected) => requireThat(compact(file) === tokens(expected).join(''), file, 'unexpected native package declaration');
  const version = /^version\s*=\s*"([^"]+)"/m.exec(read('Cargo.toml'))?.[1];
  requireThat(version, 'Cargo.toml', 'missing package version');
  exact('blood/workspace.blood', 'Workspace { members: ["verify", "check"], toolchain: "0.0.25" }');
  exact('blood/verify/package.blood', `Package { name: "ricemath_verify", version: "${version}", caps: [] }`);
  exact('blood/check/package.blood', 'Package { name: "check", entry: "check.main", deps: [Dep { name: "ricemath_verify" }], caps: [.Env, .Fs, .Stdio] }');
  // Package-private copies let the standalone replay compile without exporting math functions.
  // Compare the complete source so a replay-only arithmetic change cannot hide a library defect.
  for (const name of ['log10', 'log2']) {
    const original = read(`blood/verify/math_${name}.blood`);
    const file = `blood/check/math_${name}.blood`;
    requireThat(original.startsWith('namespace ricemath_verify '), file, 'unexpected private namespace');
    requireThat(read(file) === original.replace(/^namespace ricemath_verify /, 'namespace check '), file, 'private replay copy differs from library source');
  }
  let count = 0;
  for (const path of files(join(root, 'blood'))) {
    requireThat(!/\.(?:c|h|cc|cpp|rs|a|o|so(?:\.\d+)*|dylib|dll|lib)$/i.test(path), path, 'foreign source or library in native package');
    if (!path.endsWith('.blood')) continue;
    const text = readFileSync(path, 'utf8');
    const code = tokens(text);
    requireThat(!code.includes('extern'), path, 'foreign extern declaration');
    if (path.endsWith('/package.blood')) {
      requireThat(!code.includes('ffi'), path, 'foreign ffi entry');
    }
    if (path.startsWith(join(root, 'blood/verify') + '/')) {
      if (!path.endsWith('_tests.blood')) {
        requireThat(!code.some((word, i) => word === 'std' && code[i + 1] === '.' && code[i + 2] === 'sys' && code[i + 3] === '.'), path, 'host capability in library');
      }
      // Qualified standard symbols and imports are rejected, private functions are allowed.
      for (let i = 0; i < code.length; i++) {
        if (code[i] !== 'std') continue;
        let j = i;
        while (code[j + 1] === '.' && /^[A-Za-z_]\w*$/.test(code[j + 2] ?? '')) {
          j += 2;
          requireThat(!forbiddenMath.has(code[j]), path, `forbidden standard math: ${code[j]}`);
        }
      }
    }
    count += code.filter((word, i) => word === 'test' && code[i + 1]?.startsWith('"')).length;
  }
  requireThat(count > 0, 'blood/', 'no native tests');
  const ignored = read('.gitignore').split(/\r?\n/);
  for (const pattern of ['/blood/.blood/', '/blood/*/.blood/']) {
    requireThat(ignored.includes(pattern), '.gitignore', `missing ${pattern}`);
  }
  const report = read('blood/COMPILER-BUGS.md');
  requireThat(report.startsWith('# Blood compiler fault reports\n\nThis file records compiler faults found by this port for Blood developers.\nEach fault includes a standalone reproducer and the observed diagnostics.\n'), 'blood/COMPILER-BUGS.md', 'missing title or purpose');
  requireThat(!report.includes('<!-- user-page -->'), 'blood/COMPILER-BUGS.md', 'compiler report is not a user page');
  for (const part of ['Smallest complete reproducer', 'package.blood', 'Exact commands',
    'blood --version', 'OS version', 'Expected output', 'Actual output', 'Workaround', 'Useful attempts']) {
    requireThat(report.includes(part), 'blood/COMPILER-BUGS.md', `missing ${part}`);
  }
  return count;
}

export function checkSummary(text, expected) {
  const summaries = text.split(/\r?\n/).filter(line => /\bpicked=/.test(line));
  requireThat(summaries.length === 1, 'blood test', 'need exactly one live summary');
  const match = /^(?:ok listed=0 )?picked=(\d+) executed=(\d+) passed=(\d+) failed=0 skipped=0 refused=0$/.exec(summaries[0]);
  requireThat(match && expected > 0 && match.slice(1).every(n => Number(n) === expected), 'blood test', `counts must equal ${expected}, with no failures, skips, refusals or cache`);
}

if (import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [mode, arg] = process.argv.slice(2);
  if (mode === '--summary') {
    checkSummary(readFileSync(0, 'utf8'), Number(arg));
    console.log(`Blood live test counts: ${arg}`);
  } else if (mode === '--prepare') {
    // The entire compiler workspace is disposable, including stores and previous results.
    rmSync('target/blood', { recursive: true, force: true });
    mkdirSync('target/blood', { recursive: true });
    cpSync('blood', 'target/blood/work', { recursive: true, filter: p => !p.split('/').includes('.blood') });
  } else if (mode === '--check') {
    console.log(checkPackage(resolve(arg ?? '.')));
  } else {
    throw new Error('usage: blood_gate.mjs --check [ROOT] | --prepare | --summary COUNT');
  }
}
