I inspected the repository rules and confirmed the shared number crate files exist.
The working checkout lacks the dependency and patch entries despite the listed prerequisite.
I will add the number API, exports, dependency wiring, notice output, and CHANGELOG part.
The focused Rust unit tests pass; local Cargo locks now resolve the vendored crate.
I corrected formatting and updated the public re-export regression test with both type names.
Next I run clippy, lint checks, and the full gate.
Clippy, lint baseline, notice consistency, and joined-part checks pass.
The full gate is running; its prerequisite checks and package build have passed so far.
- 2026-12-31T06:16:13Z launcher: no commit for 60 s; 308 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/lint/baseline.d/number-types.txt.
The full Rust test suite now passes through API names, docs, and number boundary coverage.
The gate continues through its longer repository integration tests; I will record its final result.
Full workspace tests and doctests pass, including new exact-number examples and integration coverage.
The gate reached no_std checks; one unrelated existing unused-import warning appeared in a mutant test.
- 2026-12-31T06:18:15Z launcher: no commit for 60 s; 430 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/lint/baseline.d/number-types.txt.
The second gate run passed package, fixture, spec, bibliography, formatting, and clippy checks again.
The run uses a writable XDG cache and is progressing through full test and language steps.
- 2026-12-31T06:19:46Z launcher: no commit for 60 s; 521 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/lint/baseline.d/number-types.txt.
The writable-cache rerun passed Go staticcheck and golangci-lint; Go race tests also pass.
The gate is now checking Go cross builds and remaining project language packages.
- 2026-12-31T06:21:17Z launcher: no commit for 60 s; 612 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/lint/baseline.d/number-types.txt.
The corrected package override passed: all 328 unpacked crate tests passed in the gate.
Lint checks and package metadata checks pass; full Rust and language integration checks continue.
The source-package check now passes after creating a temporary vendor symlink in its unpacked tree.
Maturin built and installed the package; replay loaded the bundled pyo3 module as expected.
I rerun the full gate to verify the final changes end to end.
- 2026-12-31T06:25:22Z launcher: no commit for 60 s; 857 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:26:23Z launcher: no commit for 60 s; 918 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
Final full gate passed Rust, no_std, Go, and Python source-package replay with 15 tests.
Java checks and oracle replay pass; C# build and replay also pass in the current gate run.
- 2026-12-31T06:28:25Z launcher: no commit for 61 s; 1040 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
Gate passed full source-package replay, pyo3 check/tests, Java and C# bindings, C, Fortran, COBOL, and wasm.
Python ctypes suite passed 4704 tests; pyo3 tests passed 14; wheel build and final bindings are running.
- 2026-12-31T06:29:57Z launcher: no commit for 60 s; 1132 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:30:58Z launcher: no commit for 60 s; 1193 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
The gate passed Python, Perl (683 tests), R, MATLAB, Excel, XLL, and Ada proof checks.
Ada AUnit could not create a temp file under the read-only runtime directory; I will rerun with a writable runtime directory.
- 2026-12-31T06:33:00Z launcher: no commit for 60 s; 1315 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:34:01Z launcher: no commit for 60 s; 1376 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:35:02Z launcher: no commit for 60 s; 1437 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:36:03Z launcher: no commit for 60 s; 1497 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:37:03Z launcher: no commit for 60 s; 1558 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:38:05Z launcher: no commit for 61 s; 1620 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:39:06Z launcher: no commit for 60 s; 1680 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
Final gate passed with XDG_RUNTIME_DIR and XDG_CACHE_HOME redirected to writable /tmp paths.
The AUnit suite passed all 20 tests; tools/gate.sh ended with GATE GREEN.
- 2026-12-31T06:41:37Z launcher: no commit for 60 s; 1832 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:42:38Z launcher: no commit for 60 s; 1893 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
- 2026-12-31T06:43:40Z launcher: no commit for 61 s; 1954 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-ac27104ed9ba47fcb7b0ca039f1dc1f4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tests/sverif.rs, tools/gate.sh, tools/lint/baseline.d/number-types.txt.
