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
  const locks = [...lockfiles, 'extra package/Cargo.lock'];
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
  assert.throws(() => checkSetupFetches(calls), /deepEqual|equal|python\/pyo3/);
});

