KEY_TAIL: SVERIF-FIX-R3-1-FIX-D3-31-STATEMENT
TITLE: Correct statement D3.31 so it excludes ULP sizes (finding F4)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (grade B, open after recheck 3). The ignored test d3_31_all_float_results_equal_across_types in tests/sverif.rs fails because ulp_size has a type-dependent unit (f32::EPSILON against f64::EPSILON). Rewrite D3.31 in docs/sverif/dod.md so that it excludes type-dependent quantities and allows the rounding that each spec requires, replace the ignored test by a passing test of the corrected statement, and mark F4 closed with the test id. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D3.31 is read, then it names no quantity whose unit depends on the float type.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then the D3.31 test passes and no test is ignored for F4.
3. Given docs/sverif/report.md, when F4 is read, then it is marked closed with the test id.

KEY_TAIL: SVERIF-FIX-R3-2-CORE-SKIPPED-AUDITS
TITLE: Prove the SKIPPED D1, D3.1, D3.16, D6 and D7 statements with Rust tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade B, open after recheck 3). No test is ignored for F2 on the base. The statements D1.2 to D1.17, D3.1 (exhaustive matrix), D6.2 to D6.7 and D7.1 to D7.9 are still SKIPPED and need a Rust test each, or a SKIPPED reason that names a missing tool. D3.16 and D8.14 stay SKIPPED with the reason that the public API cannot build the case. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D1.2 to D1.17, when `cargo test --offline --test sverif` runs, then one test per statement passes.
2. Given the statements D6.2 to D6.7, when the tests run, then each passes or is SKIPPED with a reason.
3. Given the statements D7.1 to D7.9, when the tests run, then each passes or is SKIPPED with a reason.
4. Given the head, when docs/sverif/report.md is read, then each of these statements is yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-SKIPPED-AUDITS
TITLE: Prove the SKIPPED D5 binding statements with Rust tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade B, open after recheck 3). The statements D5.2, D5.3, D5.8 to D5.13 are still SKIPPED. Each needs a Rust test that reads the binding sources or runs the C library, or a SKIPPED reason that names a missing tool (for example a Go toolchain). Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D5.2 and D5.3, when `cargo test --offline --test sverif` runs, then one test per statement passes.
2. Given the statements D5.8 to D5.13, when the tests run, then each passes or is SKIPPED with a reason that names a missing tool.
3. Given the head, when docs/sverif/report.md is read, then each of these statements is yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-4-SPEC-CITATIONS-WORK-KEY
TITLE: Add the work key to the spec citations (finding F5)
SIZE: s
DEPENDS_ON: none
TEXT: Finding F5 of docs/sverif/report.md. 16 of the 19 citations entries in spec/*.yaml have no `work` key, and D6.5 asks for source, work, locator and read in each. Add the key to each entry from the work the entry already names. Do not change a locator or a read value.
CRITERIA:
1. Given spec/*.yaml, when `cargo test --offline --test sverif d6_5` runs, then every entry has a work key.
2. Given docs/sverif/report.md, when F5 is read, then it is marked closed with the test id.

## Recheck 4 of F2 (D5 binding statements)
- D5.2, D5.3, D5.8, D5.11, D5.12 are now yes; D5.13 is no (Go returns the writer error, not `IoError`). D5.9 and D5.10 stay SKIPPED: wasmtime and wasm-pack are not installed here. Open: probe kind 6 (panic) for D5.3; read the Python ctypes, pyo3 and wasm signatures for D5.11; probe the wasm and Python failing callbacks for D5.13.
