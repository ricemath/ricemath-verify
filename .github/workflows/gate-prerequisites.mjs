import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { symlinkSync, chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = 'alr c++ cargo cc clang-tidy cppcheck eslint fpm g++ gcc gfortran gnatcheck gnatformat gnatprove go gprbuild gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prettier prove python3 R Rscript ruff rustc rustup staticcheck tsc awk bash cat cmp cobc cp cut diff dirname dotnet env find git gofmt grep head jar java javac javadoc kotlinc ls make maturin mkdir mktemp mv nice php pkg-config podchecker pyright readlink rm sed sh sort swift tar tee touch tr uname wc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate({ missingTool, missingTools = [], missingTarget, rustupFails, module, missingPackage, component, workflow, prefixOnly = true } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    mkdirSync(join(dir, 'tools'));
    for (const pkg of ['@types/node', 'typescript-eslint']) {
      if (pkg !== missingPackage) mkdirSync(join(dir, 'js/node_modules', pkg), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `if [[ "$*" == 'fmt --version' || "$*" == 'clippy --version' ]]; then\n` +
          (component ? `  [[ "$1" != '${component}' ]]\n  exit $?\n` : '  exit 0\n') +
          'fi\necho "unexpected cargo invocation" >&2\nexit 73';
      } else if (tool === 'rustup') {
        body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter(t => t !== missingTarget).join(' ')}`;
      } else if (tool === 'perl' && module?.startsWith('Perl')) {
        body = `[[ "$1" != '-M${module.slice(5)}' ]]`;
      } else if (tool === 'python3' && module?.startsWith('Python ')) {
        body = `[[ "$*" != '-c import ${module.slice(7)}' ]]`;
      } else if (tool === 'Rscript' && module?.startsWith('R ')) {
        body = `[[ "$*" != *"'${module.slice(2)}'"* ]]`;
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
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const pkg of ['@types/node', 'typescript-eslint']) {
  test(`Given no ${pkg}, when the gate runs, then it reports the missing package`, () => {
    const result = runGate({ missingPackage: pkg });
    assertFailure(result, `MISSING TOOL: JavaScript package ${pkg}`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it names the missing target`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `MISSING TOOL: Rust target ${target}`);
  });
}
test('Given failing rustup, when the gate runs, then it reports the target-list failure', () => {
  assertFailure(runGate({ rustupFails: true }), 'MISSING TOOL: Rust targets (rustup target list --installed failed)');
});
for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest', 'Python pip', 'Python venv', 'R testthat', 'R codetools']) {
  test(`Given no ${module}, when the gate runs, then it reports the missing module`, () => {
    assertFailure(runGate({ module }), `MISSING TOOL: ${module.split(' ')[0]} module ${module.split(' ')[1]}`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`Given no ${component}, when the gate runs, then it reports the missing component`, () => {
    assertFailure(runGate({ component }), `MISSING TOOL: Rust component ${component === 'fmt' ? 'rustfmt' : component}`);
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
test('Given several absent tools, when preflight runs, then every missing tool is named', () => {
  const result = runGate({ missingTools: ['cargo', 'perl', 'wine'] });
  assertFailure(result, 'MISSING TOOL: cargo');
  for (const name of ['perl', 'wine']) assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`));
});

test('Given gate scripts, when searched, then no missing-tool skip remains', () => {
  const scripts = readdirSync(join(root, 'tools'), { recursive: true })
    .filter(path => path.endsWith('.sh'))
    .map(path => join('tools', path));
  scripts.push('kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh');
  for (const path of scripts) {
    assert.doesNotMatch(readFileSync(join(root, path), 'utf8'), /SKIPPED/, path);
  }
});

for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`Given no ${tool}, when the ${folder} gate runs, then it exits 1`, () => {
    const dir = mkdtempSync(join(tmpdir(), 'language-prerequisites-'));
    try {
      symlinkSync('/usr/bin/dirname', join(dir, 'dirname'));
      const result = spawnSync('/bin/bash', [join(root, folder, 'gate.sh')], {
        env: { PATH: dir, HOME: dir }, encoding: 'utf8', timeout: 5000,
      });
      assertFailure(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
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

test('Given the CI workflow, when read, then push and pull requests run the gate in the shared image', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.ok(workflow.includes("on:\n  push:\n    branches: [main, 'dev-*', 'release/**']\n    tags: ['**']\n  pull_request:\n"));
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n/m);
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

test('Given the CI workflow, when read, then the gate job uses the shared image by its sha256 digest', () => {
  assert.match(ci, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c\n {4}steps:\n/m);
  assert.doesNotMatch(ci, /ricemath-gate:/);
  assert.doesNotMatch(ci, /ricemath-gate@sha256:(?!5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c\n)/);
});

test('Given the CI workflow, when read, then the checkout is full and marks the workspace safe', () => {
  assert.match(ci, /- uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/);
  assert.match(ci, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
});

test('Given the CI workflow, when read, then the gate job installs no tool and no language', () => {
  assert.doesNotMatch(ci, /rustup|setup-node|setup-go|dtolnay|apt-get|npm install|pip install|go install/);
  assert.doesNotMatch(ci, /--component clippy,rustfmt/);
});

test('Given the CI workflow with a tool install step, when read, then the rule check fails', () => {
  const copy = ci.replace('    steps:\n', '    steps:\n      - run: sudo apt-get install -y clang-tidy\n');
  assert.notEqual(copy, ci);
  assert.throws(() => assert.doesNotMatch(copy, /apt-get/));
});

test('Given the CI workflow with a tag instead of a digest, when read, then the rule check fails', () => {
  const copy = ci.replace(/@sha256:[a-f0-9]{64}/, ':latest');
  assert.notEqual(copy, ci);
  assert.throws(() => assert.doesNotMatch(copy, /ricemath-gate:|ricemath-gate:latest/));
  assert.throws(() => assert.match(copy, /ricemath-gate@sha256:[a-f0-9]{64}/));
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

test('Given repository enforcement, when package test environment is built, then it allows standalone builds', () => {
  const start = gate.indexOf('    env = dict(os.environ, PATH=str(bin_dir), CARGO_TARGET_DIR=str(target))');
  const end = gate.indexOf('    if "CARGO_HOME" not in env:', start);
  assert.ok(start !== -1 && end > start, 'package test environment setup must exist');
  const setup = gate.slice(start, end).split('\n').map(line => line.replace(/^ {4}/, '')).join('\n');
  const result = spawnSync('python3', ['-I', '-c',
    'import os\nbin_dir = "package-bin"\ntarget = "package-target"\n' + setup +
    '\nassert "RICEMATH_REPO_TESTS" not in env\n' +
    'assert env["PATH"] == bin_dir\nassert env["CARGO_TARGET_DIR"] == target\n' +
    'assert os.environ["RICEMATH_REPO_TESTS"] == "1"\n'], {
    env: { ...process.env, RICEMATH_REPO_TESTS: '1' }, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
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
  assert.equal(publish.match(/if: steps\.exists\.outputs\.found == 'false'/g)?.length, 3);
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
        ? `printf '%s\\n' ${locks.map(lock => `'${lock}'`).join(' ')}`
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

function checkSetupFetches(calls, requiredLocks = lockfiles) {
  const installs = calls.filter(call => call[0] !== 'cargo' || call[1] !== 'fetch');
  assert.deepEqual(installs, [], 'gate-setup.sh must install no tool');
  assert.equal(calls.length, requiredLocks.length, 'one cargo fetch per tracked Cargo.lock');
  requiredLocks.forEach((lock, index) => {
    assert.deepEqual(calls[index].slice(0, 4), ['cargo', 'fetch', '--locked', '--manifest-path']);
    assert.equal(join(calls[index][4]), join(dirname(lock), 'Cargo.toml'));
  });
}

test('Given the tracked Cargo.lock files, when setup runs, then each locked manifest is fetched and nothing is installed', () => {
  checkSetupFetches(runSetup());
});

test('Given another repository lockfile, when setup runs, then its manifest is fetched too', () => {
  const locks = [...lockfiles, 'extra/Cargo.lock'];
  checkSetupFetches(runSetup(setup, locks), locks);
});

test('Given gate-setup.sh, when read, then it names no tool installer', () => {
  assert.doesNotMatch(setup, /\b(apt-get|apt|npm|pip3?|go|alr|curl|wget|unzip|rustup|sudo|install)\b/);
  assert.match(setup, /cargo fetch --locked --manifest-path/);
});

test('Given a gate-setup.sh that installs a tool, when checked, then the rule check fails', () => {
  const copy = setup.replace('set -euo pipefail\n', 'set -euo pipefail\nsudo apt-get install -y clang-tidy\n');
  assert.notEqual(copy, setup);
  assert.throws(() => checkSetupFetches(runSetup(copy)));
});

test('Given no pyo3 fetch, when coverage runs, then it names its manifest', () => {
  const calls = runSetup().filter(call => !call.includes('python/pyo3/Cargo.toml'));
  assert.throws(() => checkSetupFetches(calls), /one cargo fetch per tracked Cargo\.lock/);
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
