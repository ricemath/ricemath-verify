# demand-2c7bc99269614d6aae021d3cb18a8aff notes
Review finding: check_lints wants every Cargo.toml to have only `[lints] workspace = true`.
python/pyo3 is excluded from the root workspace, so it had its own [lints.rust]/[lints.clippy].
Plan: make python/pyo3 its own workspace root with `[workspace.lints.*]` (copy of root tables)
and `[lints] workspace = true`. No change to tools/lint. Then run tools/gate.sh.
- lint check now ok; running tools/gate.sh
- 2026-12-07T20:08:50Z launcher: no commit for 61 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:09:53Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:10:56Z launcher: no commit for 61 s; 247 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:11:59Z launcher: no commit for 60 s; 310 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:13:03Z launcher: no commit for 60 s; 374 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:14:06Z launcher: no commit for 61 s; 437 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:15:11Z launcher: no commit for 64 s; 502 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:16:26Z launcher: no commit for 61 s; 577 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:17:28Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:18:35Z launcher: no commit for 66 s; 706 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:19:36Z launcher: no commit for 60 s; 767 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:20:38Z launcher: no commit for 61 s; 829 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:21:38Z launcher: no commit for 60 s; 889 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:22:39Z launcher: no commit for 60 s; 949 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:23:40Z launcher: no commit for 60 s; 1011 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:24:41Z launcher: no commit for 60 s; 1071 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:25:41Z launcher: no commit for 60 s; 1132 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- 2026-12-07T20:26:42Z launcher: no commit for 60 s; 1193 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml.
- ruff: removed shebang (chmod denied), added tests/__init__.py, check() helper; rerun gate
- 2026-12-07T20:29:13Z launcher: no commit for 60 s; 1344 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3.py.
- 2026-12-07T20:30:14Z launcher: no commit for 60 s; 1405 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3.py.
- 2026-12-07T20:31:15Z launcher: no commit for 60 s; 1465 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3.py.
- 2026-12-07T20:32:15Z launcher: no commit for 60 s; 1526 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3.py.
- 2026-12-07T20:33:18Z launcher: no commit for 61 s; 1589 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3.py.
- 2026-12-07T20:34:19Z launcher: no commit for 60 s; 1649 s elapsed. Files changed so far: docs/worker-notes/demand-2c7bc99269614d6aae021d3cb18a8aff.md, python/pyo3/Cargo.toml, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3.py.
- gate rerun: exit 0, last line GATE GREEN; done
