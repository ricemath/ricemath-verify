KEY_TAIL: SVERIF-FIX-R2-1-SKIPPED-STATEMENT-TESTS
TITLE: Prove the SKIPPED statements of SVERIF-2 with Rust tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade B, open after recheck 1). No test is ignored on the base; 35 tests pass. The statements still marked SKIPPED in the table (D1.x, D2.3, D2.4, D2.7 to D2.18, D2.20 to D2.25, D3.1, D3.27 to D3.31, D5.x, D6.x, D7.x) need a Rust test each in tests/sverif.rs, or a SKIPPED reason that names a missing tool. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D2.7 to D2.14, when `cargo test --offline --test sverif` runs, then one test per statement passes.
2. Given the statements D2.15 to D2.25, when `cargo test --offline --test sverif` runs, then one test per statement passes.
3. Given the statements D3.1 and D3.27 to D3.31, when the tests run, then each passes or is ignored with a finding id.
4. Given the head, when docs/sverif/report.md is read, then each of these statements is yes with evidence or SKIPPED with a reason.

Recheck 2: D2.7–D2.25 have one named passing Rust test per statement. D3.27–D3.30 pass; D3.1 has a passing two-type edge matrix but its exhaustive audit remains F2. D3.31 has an ignored reproducer naming F4: ULP sizes have type-dependent units. F2 remains open for the other SKIPPED audits; this row does not claim those checks ran or invent a missing tool. A continuation must cover D1, D5, D6, D7 and the remaining fresh-route requirements before F2 can close. F4 requires a corrected cross-type statement that excludes type-dependent quantities and allows the rounding required by each spec.
