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
  assert.match(ci, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046\n {4}steps:\n/m);
  assert.doesNotMatch(ci, /ricemath-gate:/);
  assert.doesNotMatch(ci, /ricemath-gate@sha256:(?!a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046\n)/);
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
