import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = 'c++ cargo cc clang-tidy cppcheck eslint g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prettier prove python3 ruff rustup staticcheck tsc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function runGate({ missingTool, missingTarget, rustupFails, module, missingPackage, component, workflow, prefixOnly = workflow !== undefined } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    mkdirSync(join(dir, 'tools'));
    for (const pkg of ['@types/node', 'typescript-eslint']) {
      if (pkg !== missingPackage) mkdirSync(join(dir, 'js/node_modules', pkg), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `if [[ "$*" == 'fmt --version' || "$*" == 'clippy --version' ]]; then\n` +
          (component ? `  [[ "$1" != '${component}' ]]\n  exit $?\n` : '  exit 0\n') +
          'fi\necho "unexpected cargo invocation" >&2\nexit 73';
      } else if (tool === 'rustup') {
        body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter(t => t !== missingTarget).join(' ')}`;
      } else if (tool === 'perl' && module?.startsWith('Perl')) {
        body = `[[ "$1" != '-M${module.slice(5)}' ]]`;
      } else if (tool === 'python3' && module === 'Python pytest') {
        body = 'exit 1';
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    if (workflow !== undefined) {
      mkdirSync(join(dir, '.github/workflows'), { recursive: true });
      writeFileSync(join(dir, '.github/workflows/ci.yml'), workflow);
    }
    // Stop before builds: the same production prefix performs pin validation.
    const prefix = gate.slice(0, gate.indexOf('step "fixtures match'));
    writeFileSync(join(dir, 'tools/gate.sh'), prefixOnly ? prefix : gate);
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: dir,
      env: { HOME: dir, PATH: bin, RICEMATH_JS_TOOLS: join(dir, 'js') },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function assertFailure(result, message) {
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const pkg of ['@types/node', 'typescript-eslint']) {
  test(`Given no ${pkg}, when the gate runs, then it reports the missing package`, () => {
    const result = runGate({ missingPackage: pkg });
    assertFailure(result, `required JavaScript package ${pkg} is missing from `);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails with an installation hint`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when the gate runs, then it reports the target-list failure', () => {
  assertFailure(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest']) {
  test(`Given no ${module}, when the gate runs, then it reports the missing module`, () => {
    assertFailure(runGate({ module }), `required ${module.split(' ')[0]} module ${module.split(' ')[1]} is missing`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`Given no ${component}, when the gate runs, then it reports the missing component`, () => {
    assertFailure(runGate({ component }), `required Rust component ${component === 'fmt' ? 'rustfmt' : component} is missing`);
  });
}
test('Given an unpinned action, when pin validation runs, then it fails', () => {
  assertFailure(runGate({ workflow: '    - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag comment');
});
test('Given a pinned action, when pin validation runs, then it passes', () => {
  const result = runGate({ workflow: `    - uses: actions/checkout@${'a'.repeat(40)} # v4\n` });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const [name, action] of [
  ['short hash', `actions/checkout@${'a'.repeat(39)} # v4`],
  ['long hash', `actions/checkout@${'a'.repeat(41)} # v4`],
  ['non-hex hash', `actions/checkout@${'g'.repeat(40)} # v4`],
  ['missing tag', `actions/checkout@${'a'.repeat(40)}`],
]) {
  test(`Given an action with ${name}, when pin validation runs, then it fails`, () => {
    assertFailure(runGate({ workflow: `    - uses: ${action}\n` }),
      'workflow action must use a full commit hash and tag comment');
  });
}
test('Given a pinned action subpath without a final newline, when checked, then it passes', () => {
  const result = runGate({ workflow: `    uses: owner/repo/path@${'A'.repeat(40)} # v1` });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test('Given no workflow folder, when pin validation runs, then it passes', () => {
  const result = runGate({ prefixOnly: true });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test('Given gate steps, when read, then skips guard repository files and optional XLL tools', () => {
  const skips = gate.split('\n').filter(line => line.includes('SKIPPED'));
  assert.equal(skips.length, 11);
  assert.ok(skips.every(line => /SKIPPED: (no (C|JavaScript) files|setuptools or wheel is not installed|excel\/(tools\/addin\.mjs|manifest\.xml) is not present|\$XLL_CC is missing|Rust target \$XLL_TARGET is missing|(clang-tidy|cppcheck|wine) is missing)/.test(line)));
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|if rustup target|if command -v cc/);
});

for (const missing of ['compiler', 'target', 'wine']) {
  test(`Given no XLL ${missing}, when its gate steps run, then they skip and finish green`, () => {
    const section = gate.slice(gate.indexOf('XLL_CC='));
    const prelude = section.slice(0, section.indexOf('step "XLL:'));
    const script = missing === 'wine'
      ? prelude + section.slice(section.indexOf('step "XLL: UDF harness'))
      : section;
    const result = spawnSync('/bin/bash', ['-eu', '-o', 'pipefail', '-c', `
      step() { :; }
      command() {
        if [[ "$2" == x86_64-w64-mingw32-gcc ]]; then ${missing === 'compiler' ? 'return 1' : 'return 0'}; fi
        if [[ "$2" == wine ]]; then return 1; fi
        builtin command "$@"
      }
      rustup() { printf '%s\\n' ${missing === 'target' ? 'x86_64-unknown-linux-gnu' : 'x86_64-pc-windows-gnu'}; }
      ${script}
    `], { encoding: 'utf8', timeout: 5000 });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    const reason = { compiler: 'x86_64-w64-mingw32-gcc is missing',
      target: 'Rust target x86_64-pc-windows-gnu is missing', wine: 'wine is missing' }[missing];
    assert.equal(result.stdout.split(`SKIPPED: ${reason}`).length - 1, missing === 'wine' ? 1 : 4);
    assert.match(result.stdout, /GATE GREEN\s*$/);
  });
}

function checkReleaseFiles(mutate = () => {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    for (const name of ['CITATION.cff', '.zenodo.json']) {
      writeFileSync(join(dir, name), readFileSync(join(root, name), 'utf8'));
    }
    mutate(dir);
    const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
    assert.notEqual(start, -1, 'release validation step must exist');
    const end = gate.indexOf('\nstep ', start + 1);
    const script = gate.slice(start, end === -1 ? undefined : end);
    return spawnSync('/bin/bash', ['-eu', '-c', 'step() { :; };\n' + script], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('Given real release files, when release validation runs, then empty owner fields pass', () => {
  const result = checkReleaseFiles();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const name of ['CITATION.cff', '.zenodo.json']) {
  test(`Given a filled doi in ${name}, when release validation runs, then it fails`, () => {
    const result = checkReleaseFiles(dir => {
      const path = join(dir, name);
      const original = readFileSync(path, 'utf8');
      writeFileSync(path, name.endsWith('.json')
        ? JSON.stringify({ ...JSON.parse(original), doi: 'filled' })
        : original + '\ndoi: "filled"\n');
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /doi/);
  });
}

test('Given the CI workflow, when read, then push and pull requests run setup, tests and the gate', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(workflow, /rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  const commands = [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const index = workflow.indexOf(command);
    assert.ok(index > previous, `${command} must run in order`);
    previous = index;
  }
  const result = runGate({ workflow });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [label, mutate] of [
  ['publication_date', data => { data.publication_date = 'filled'; }],
  ['creator orcid', data => { data.creators[0].orcid = 'filled'; }],
  ['second creator orcid', data => { data.creators.push({ name: 'Example', orcid: 'filled' }); }],
  ['mismatched title', data => { data.title = 'different'; }],
  ['wrong license', data => { data.license = 'MIT'; }],
  ['missing doi', data => { delete data.doi; }],
  ['missing creators', data => { delete data.creators; }],
  ['invalid creator', data => { data.creators = [null]; }],
]) {
  test(`Given Zenodo metadata with ${label}, when release validation runs, then it fails`, () => {
    const result = checkReleaseFiles(dir => {
      const path = join(dir, '.zenodo.json');
      const data = JSON.parse(readFileSync(path, 'utf8'));
      mutate(data);
      writeFileSync(path, JSON.stringify(data));
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}
for (const field of ['orcid', 'date-released']) {
  test(`Given a filled nested CFF ${field}, when release validation runs, then it fails`, () => {
    const result = checkReleaseFiles(dir => {
      const path = join(dir, 'CITATION.cff');
      writeFileSync(path, readFileSync(path, 'utf8') + `\nauthors-extra:\n  - ${field}: "filled"\n`);
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, new RegExp(field));
  });
}
test('Given explicitly empty CFF owner fields, when release validation runs, then it passes', () => {
  const result = checkReleaseFiles(dir => {
    const path = join(dir, 'CITATION.cff');
    writeFileSync(path, readFileSync(path, 'utf8') + '\norcid: ""\ndoi: ""\ndate-released: ""\n');
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

const packageList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
  cwd: root, encoding: 'utf8', timeout: 30000,
});

function checkPackage({ list = packageList.stdout, exitCode = 0 } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(dir, 'list.txt'), list);
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat '${join(dir, 'list.txt')}'\nexit ${exitCode}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const start = gate.indexOf('step "crates.io package: file list and size"');
    assert.notEqual(start, -1, 'crates.io package step must exist');
    const end = gate.indexOf('\nstep ', start + 1);
    const script = gate.slice(start, end === -1 ? undefined : end);
    return spawnSync('/bin/bash', ['-eu', '-c', 'step() { :; };\n' + script], {
      cwd: dir, encoding: 'utf8', timeout: 5000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when the package step runs, then it passes', () => {
  assert.equal(packageList.status, 0, packageList.stderr);
  const result = checkPackage();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('Given an extra path tools/gate.sh, when the package step runs, then it fails and names it', () => {
  const result = checkPackage({ list: packageList.stdout + 'tools/gate.sh\n' });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /not allowed in the package: tools\/gate\.sh/);
});
test('Given a list without LICENSE-MIT, when the package step runs, then it fails', () => {
  const list = packageList.stdout.split('\n').filter(line => line !== 'LICENSE-MIT').join('\n');
  const result = checkPackage({ list });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /missing from the package: LICENSE-MIT/);
});
test('Given a cargo that exits 1, when the package step runs, then it fails', () => {
  const result = checkPackage({ exitCode: 1 });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

test('Given the release workflow, when read, then it publishes from a tag with trusted publishing only', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\npermissions:/m);
  assert.doesNotMatch(workflow, /pull_request|workflow_dispatch|schedule|branches:/);
  assert.match(workflow, /^permissions:\n {2}contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.match(workflow, /never run/);
  const checkStart = workflow.indexOf('\n  check:');
  const publishStart = workflow.indexOf('\n  publish-crate:');
  assert.ok(checkStart !== -1 && publishStart > checkStart, 'jobs check and publish-crate must exist');
  const check = workflow.slice(checkStart, publishStart);
  const publish = workflow.slice(publishStart);
  assert.equal(workflow.match(/id-token: write/g)?.length, 1);
  assert.match(publish, /id-token: write/);
  assert.match(publish, /needs: check/);
  assert.match(publish, /environment: crates-io/);
  const commands = ['bash .github/workflows/gate-setup.sh', 'nice -n 10 tools/gate.sh',
    'test "${GITHUB_REF_NAME}" = "v${v}"', 'cargo publish --dry-run --locked'];
  let previous = -1;
  for (const command of commands) {
    const index = check.indexOf(command);
    assert.ok(index > previous, `check runs ${command} in order`);
    previous = index;
  }
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/ri\/ce\/ricemath-verify/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6/);
  assert.match(publish, /run: cargo publish --locked/);
  assert.match(publish, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  assert.equal(publish.match(/if: steps\.exists\.outputs\.found == 'false'/g)?.length, 2);
  const ci = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  for (const line of workflow.split('\n').filter(text => /^\s*(- )?uses:/.test(text))) {
    assert.match(line, /@[0-9a-f]{40} # v\S+$/, line);
    if (!line.includes('crates-io-auth-action')) {
      assert.ok(ci.includes(line.trim()), `${line} must match ci.yml`);
    }
  }
});
