I will inspect the repository rules and existing Blood modules before changing the metric port and replay.
I will keep expected results in a Rust example and verify native Blood behavior with focused checks.
I will stop if a required named tool is missing, as the task requires.
Blood 0.0.25 is present; inspected existing shared, ULP and field code. Metric and full table replay remain to implement.
- 2027-01-01T18:44:43Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: blood/verify/metric.blood, blood/verify/metric_tests.blood, docs/worker-notes/demand-44921c9e73004baeafb9c3866aba73ce.md.
Added failing metric tests before implementation, then implemented f64/f32 metric forms and a Rust example with fixture inputs only. Running source tests and fresh Rust table computation.
- 2027-01-01T18:46:14Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: Cargo.toml, blood/verify/metric.blood, blood/verify/metric_tests.blood, docs/worker-notes/demand-44921c9e73004baeafb9c3866aba73ce.md, examples/blood_table.rs.
Rust example emitted 5308 freshly computed lines for 20 function/error forms. Added native replay with input-only catalog fingerprint and per-function multiplicity checks; resolving Blood compile diagnostics next.
Focused mw-test invocation failed because its configured Rust adapter passes pytest-only --collect-only to cargo. Running the named Rust test targets directly as a fallback. Metric test arithmetic expected bit corrected to the observed f32 rounding; no compiler fault identified.
All 28 focused Rust tests passed. Replay found a real field parity difference: native decimal parsing drops the negative NaN sign. Corrected Blood parsing only and added regression assertions; rerunning the table.
Fresh native replay now matches all 5308 lines; missing, duplicate, changed-bit, unknown-function, missing-function and changed-reason copies all fail correctly. Rust clippy, fixture integrity, page, language-list and number-form checks pass.
Clean Blood execution passed 16/16 with no skips or refusals, and all replay mutations passed. Removing two lint advice findings and adding independent Rust replay input for the native precision regression before final verification.
The declared crate package checks passed: 96 files and 379 tests in the unpacked archive. General basics check reports existing bibliography links missing outside this task scope; collecting the remaining independent checks without altering protected docs.
The final basics rerun passes after bibliography generation completed; no protected file was edited. Explicitly added Rust unit-test edge inputs missing from fixture grids and regression coverage for their presence. Preparing final clean native execution and package check.
