import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = 'alr c++ cargo cc clang-tidy cppcheck eslint fpm g++ gcc gfortran gnatcheck gnatformat gnatprove go gprbuild gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prettier prove python3 R Rscript ruff rustup staticcheck tsc'.split(' ');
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
  assert.equal(skips.length, 10);
  assert.ok(skips.every(line => /SKIPPED: (no (C|JavaScript) files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present|\$XLL_CC is missing|Rust target \$XLL_TARGET is missing|(clang-tidy|cppcheck|wine) is missing)/.test(line)));
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|if rustup target|if command -v cc/);
});

for (const missing of ['compiler', 'target', 'wine']) {
  test(`Given no XLL ${missing}, when its gate steps run, then they skip and finish green`, () => {
    const section = gate.slice(gate.indexOf('XLL_CC='), gate.indexOf('step "Ada:')) + "printf '\\nGATE GREEN\\n'\n";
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
  assert.ok(workflow.includes("on:\n  push:\n    branches: [main, 'dev-*', 'release/**']\n    tags: ['**']\n  pull_request:\n"));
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

function checkReleaseWorkflow(workflow, ci) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.match(workflow, /^permissions:\n {2}contents: read$/m);
  assert.equal(workflow.match(/id-token: write/g)?.length, 1);
  assert.doesNotMatch(workflow, /secrets\./);
  const checkStart = workflow.indexOf('\n  check:');
  const publishStart = workflow.indexOf('\n  publish-crate:');
  assert.ok(checkStart !== -1 && publishStart > checkStart, 'jobs check and publish-crate must exist');
  const check = workflow.slice(checkStart, publishStart);
  const publish = workflow.slice(publishStart);
  assert.doesNotMatch(check, /id-token|environment:/);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /id-token: write/);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup\.sh/);
  const commands = ['cargo fetch --locked', 'cargo test --workspace --locked --release',
    'test "${GITHUB_REF_NAME}" = "v${v}"', 'cargo package --locked'];
  let previous = -1;
  for (const command of commands) {
    const index = check.indexOf(command);
    assert.ok(index > previous, `check runs ${command} in order`);
    previous = index;
  }
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(workflow, /^ {2}LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-verify$/m);
  const step = publish.match(/      - run: cargo publish --locked\n(?:        .*\n?)*/);
  assert.ok(step, 'cargo publish step must exist in publish-crate');
  assert.match(step[0], /if: steps\.exists\.outputs\.found == 'false'/);
  assert.match(step[0], /env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  assert.equal(publish.match(/if: steps\.exists\.outputs\.found == 'false'/g)?.length, 2);
  for (const line of workflow.split('\n').filter(text => /^\s*(- )?uses:/.test(text))) {
    assert.match(line, /@[0-9a-f]{40} # \S+$/, line);
    const action = line.split('uses:')[1].trim().split('@')[0];
    if (ci.includes(`uses: ${action}@`)) assert.ok(ci.includes(line.trim()), `${line} must match ci.yml`);
  }
}

const releaseWorkflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
const releaseCi = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
test('Given the release workflow, when read, then it publishes from a tag with trusted publishing and no secret', () => {
  checkReleaseWorkflow(releaseWorkflow, releaseCi);
});
test('Given a secret token at job level, when the release workflow is checked, then it fails', () => {
  const copy = releaseWorkflow.replace('    environment: crates-io\n',
    '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  assert.notEqual(copy, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(copy, releaseCi));
});
test('Given a secret token in a second step, when the release workflow is checked, then it fails', () => {
  const copy = releaseWorkflow.trimEnd() + '\n      - run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
  assert.throws(() => checkReleaseWorkflow(copy, releaseCi));
});
test('Given id-token moved to the check job and the environment removed, when the release workflow is checked, then it fails', () => {
  const copy = releaseWorkflow.replace('      id-token: write\n', '')
    .replace('    environment: crates-io\n', '')
    .replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  assert.notEqual(copy, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(copy, releaseCi));
});

const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
const ci = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
const repositoryLocks = spawnSync('git', ['ls-files', '-z', '--', 'Cargo.lock', '**/Cargo.lock'], {
  cwd: root, encoding: 'utf8', timeout: 5000,
});
assert.equal(repositoryLocks.status, 0, repositoryLocks.stderr);
const lockfiles = repositoryLocks.stdout.split('\0').filter(Boolean);

function runSetup(source = setup, locks = lockfiles) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    mkdirSync(join(dir, '.github/workflows'), { recursive: true });
    mkdirSync(join(dir, 'bin'));
    writeFileSync(join(dir, '.github/workflows/gate-setup.sh'), source);
    for (const tool of ['sudo', 'apt-get', 'rustup', 'npm', 'python3', 'go', 'cargo', 'git', 'curl', 'alr', 'unzip']) {
      const body = tool === 'sudo' ? 'exec "$@"' : tool === 'git'
        ? `printf '%s\\0' ${locks.map(lock => `'${lock}'`).join(' ')}`
        : `printf '%s\\t' '${tool}' "$@"; printf '\\n'${tool === 'curl' ? '; : > "$3"' : ''}`;
      const path = join(dir, 'bin', tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    const result = spawnSync('/bin/bash', ['.github/workflows/gate-setup.sh'], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
      env: { HOME: dir, PATH: `${join(dir, 'bin')}:/usr/bin:/bin` },
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return result.stdout.trim().split('\n').map(line => line.split('\t').filter(Boolean));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function checkSetup(calls, workflow = ci, requiredLocks = lockfiles) {
  const installs = calls.filter(call => call.includes('install'));
  const apt = installs.filter(call => call[0] === 'apt-get').flat();
  const pip = installs.filter(call => call[0] === 'python3').flat();
  const npm = installs.filter(call => call[0] === 'npm').flat();
  const go = installs.filter(call => call[0] === 'go').flat();
  const require = (ok, name) => assert.ok(ok, `setup must provide ${name}`);
  const aptTools = {
    'c++': 'build-essential', cc: 'build-essential', 'g++': 'build-essential', gcc: 'build-essential',
    'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', nm: 'binutils', mkoctfile: 'octave-dev',
    octave: 'octave', perl: 'perl', podchecker: 'perl', prove: 'perl',
    perlcritic: 'libperl-critic-perl', perltidy: 'perltidy', R: 'r-base', Rscript: 'r-base',
    'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', wine: 'wine', gfortran: 'gfortran', gprbuild: 'gprbuild',
  };
  const pipTools = { ruff: 'ruff', maturin: 'maturin', mh_lint: 'miss_hit', mh_style: 'miss_hit', mh_metric: 'miss_hit' };
  const npmTools = { eslint: 'eslint', prettier: 'prettier', tsc: 'typescript' };
  const goTools = { gofumpt: 'mvdan.cc/gofumpt', goimports: 'golang.org/x/tools/cmd/goimports',
    staticcheck: 'honnef.co/go/tools/cmd/staticcheck', 'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint' };
  const requiredTools = gate.match(/for tool in (.+); do/)[1].split(' ');
  requiredTools.push('maturin', 'podchecker', gate.match(/^XLL_CC=(.+)$/m)[1], 'wine');
  for (const tool of requiredTools) {
    if (aptTools[tool]) require(apt.includes(aptTools[tool]), tool);
    else if (pipTools[tool]) require(pip.some(arg => arg.startsWith(`${pipTools[tool]}==`)), tool);
    else if (npmTools[tool]) require(npm.some(arg => arg.startsWith(`${npmTools[tool]}@`)), tool);
    else if (goTools[tool]) require(go.some(arg => arg.startsWith(`${goTools[tool]}@v`)), tool);
    else if (tool === 'cargo' || tool === 'rustup') require(/rustup toolchain install \d+\.\d+\.\d+/.test(workflow), tool);
    else if (tool === 'node') require(/uses: actions\/setup-node@[a-f0-9]{40}/.test(workflow) && /node-version: '\d+\.\d+\.\d+'/.test(workflow), tool);
    else if (tool === 'go') require(/go-version: '\d+\.\d+\.\d+'/.test(workflow), tool);
    else if (tool === 'python3') require(apt.includes('python3'), tool);
    else if (tool === 'fpm') require(/releases\/download\/v\d+\.\d+\.\d+\/fpm-\d+\.\d+\.\d+-linux/.test(setup), tool);
    else if (tool === 'alr') require(/releases\/download\/v\d+\.\d+\.\d+\/alr-\d+\.\d+\.\d+-bin-x86_64-linux/.test(setup), tool);
    else if (['gnatcheck', 'gnatformat', 'gnatprove'].includes(tool)) require(calls.some(call => call[0] === 'alr' && call.includes('install') && call.includes(tool)), tool);
    else assert.fail(`setup coverage needs a provider for ${tool}`);
  }
  for (const [module, pkg] of [['FFI::Platypus', 'libffi-platypus-perl'], ['Test2::V0', 'libtest2-suite-perl']]) {
    require(apt.includes(pkg), module);
  }
  require(pip.some(arg => arg.startsWith('pytest==')), 'pytest');
  for (const pkg of ['@types/node', 'typescript-eslint']) require(npm.some(arg => arg.startsWith(`${pkg}@`)), pkg);
  for (const pkg of ['python3-pip', 'python3-venv', 'wine64']) require(apt.includes(pkg), pkg);
  for (const call of installs.filter(call => call[0] === 'apt-get')) require(call.includes('--no-install-recommends'), '--no-install-recommends');
  require(calls.some(call => call[0] === 'apt-get' && call[1] === 'update'), 'apt-get update');
  for (const arg of pip.filter(arg => arg.includes('=='))) require(/^[\w-]+==\d+\.\d+\.\d+$/.test(arg), `exact pin for ${arg}`);
  for (const arg of npm.filter(arg => arg.includes('@') && !arg.startsWith('/'))) require(/^(@[\w-]+\/)?[\w-]+@\d+\.\d+\.\d+$/.test(arg), `exact pin for ${arg}`);
  for (const arg of go.filter(arg => arg.includes('@'))) require(/@v\d+\.\d+\.\d+$/.test(arg), `exact pin for ${arg}`);
  for (const target of [...gate.matchAll(/^require_target (.+)$/gm)].map(match => match[1]).concat(gate.match(/^XLL_TARGET=(.+)$/m)[1])) {
    require(calls.some(call => call[0] === 'rustup' && call[1] === 'target' && call[2] === 'add' && call.includes(target)), target);
  }
  for (const component of ['clippy', 'rustfmt']) require(workflow.includes(`--component clippy,rustfmt`), component);
  for (const lock of requiredLocks) {
    const manifest = lock.replace(/Cargo.lock$/, 'Cargo.toml');
    require(calls.some(call => call[0] === 'cargo' && call[1] === 'fetch' && call.includes('--locked') &&
      call[call.indexOf('--manifest-path') + 1] === manifest), manifest);
  }
}

test('Given all gate prerequisites, when setup runs, then every provider and lockfile is covered', () => {
  checkSetup(runSetup());
});
test('Given another repository lockfile, when setup runs, then its manifest is fetched too', () => {
  const locks = [...lockfiles, 'extra package/Cargo.lock'];
  checkSetup(runSetup(setup, locks), ci, locks);
});
for (const [missing, named] of [
  ['maturin', 'maturin'], ['ruff', 'ruff'], ['miss_hit', 'mh_lint'], ['pytest', 'pytest'],
  ['eslint', 'eslint'], ['prettier', 'prettier'], ['typescript', 'tsc'],
  ['typescript-eslint', 'typescript-eslint'], ['@types/node', '@types/node'],
  ['gofumpt', 'gofumpt'], ['goimports', 'goimports'], ['staticcheck', 'staticcheck'], ['golangci-lint', 'golangci-lint'],
  ['clang-tidy', 'clang-tidy'], ['cppcheck', 'cppcheck'], ['octave-dev', 'mkoctfile'], ['binutils', 'nm'],
  ['libffi-platypus-perl', 'FFI::Platypus'], ['libtest2-suite-perl', 'Test2::V0'],
  ['libperl-critic-perl', 'perlcritic'], ['perltidy', 'perltidy'], ['octave', 'octave'], ['r-base', 'R'],
  ['build-essential', 'c++'], ['perl', 'perl'], ['python3', 'python3'],
  ['python3-pip', 'python3-pip'], ['python3-venv', 'python3-venv'],
  ['gfortran', 'gfortran'], ['wine', 'wine'], ['wine64', 'wine64'], ['gcc-mingw-w64-x86-64', 'x86_64-w64-mingw32-gcc'],
]) {
  test(`Given ${missing} removed from setup, when coverage runs, then it fails and names ${named}`, () => {
    const calls = runSetup().map(([command, ...args]) => [command, ...args.filter(arg => arg !== missing && !arg.startsWith(`${missing}==`) &&
      !arg.startsWith(`${missing}@`) && !arg.includes(`/${missing}@`))]);
    assert.throws(() => checkSetup(calls), { message: `setup must provide ${named}` });
  });
}
for (const target of [...targets, 'x86_64-pc-windows-gnu']) {
  test(`Given ${target} removed from setup, when coverage runs, then it names the target`, () => {
    const calls = runSetup().map(call => call.filter(arg => arg !== target));
    assert.throws(() => checkSetup(calls), { message: `setup must provide ${target}` });
  });
}
for (const [pinned, loose] of [['maturin==1.16.0', 'maturin==1'], ['eslint@9.39.5', 'eslint@9'],
  ['mvdan.cc/gofumpt@v0.8.0', 'mvdan.cc/gofumpt@v0.8']]) {
  test(`Given ${loose}, when setup coverage runs, then it rejects the partial version`, () => {
    const calls = runSetup().map(call => call.map(arg => arg === pinned ? loose : arg));
    assert.throws(() => checkSetup(calls), { message: `setup must provide exact pin for ${loose}` });
  });
}
test('Given no pyo3 fetch, when coverage runs, then it names its manifest', () => {
  const calls = runSetup().filter(call => !call.includes('python/pyo3/Cargo.toml'));
  assert.throws(() => checkSetup(calls), /python\/pyo3\/Cargo.toml/);
});

test('Given the release check job, when read, then it runs no gate and needs no gate setup', () => {
  const release = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const check = release.slice(release.indexOf('\n  check:'), release.indexOf('\n  publish-crate:'));
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
});

test('Given release-ci.yml, when read, then each job tests the unpacked package', () => {
  const text = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
  const job = (name, next) => text.slice(text.indexOf(`\n  ${name}:`), next ? text.indexOf(`\n  ${next}:`) : undefined);
  const native = job('native', 'musl');
  const musl = job('musl', 'emulated');
  const emulated = job('emulated');
  for (const part of [native, musl, emulated]) {
    assert.match(part, /cargo package --no-verify --allow-dirty --locked/);
    assert.match(part, /tar -xzf/);
    assert.match(part, /package-test/);
  }
  for (const part of [native, musl]) {
    assert.match(part, /expected exactly one \.crate file/);
  }
  assert.match(native, /cygpath -u/);
  assert.match(native, /cargo test --release\)/);
  assert.match(musl, /CARGO_TARGET_DIR:-target/);
  assert.match(emulated, /cross test --release --target/);
  assert.doesNotMatch(text, /cargo test --release --locked --workspace\n/);
});
