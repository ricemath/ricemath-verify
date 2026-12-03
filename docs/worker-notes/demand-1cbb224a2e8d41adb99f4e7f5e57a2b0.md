Implement the eight report and vector Go functions with Rust-compatible validation and arithmetic.
Write replay and property tests first, using existing Go helpers and generated fixtures.
Keep implementation changes within the four assigned Go files; retain this required worker record.
Run focused race tests and the declared project gate, then report any remaining gaps.
- 2026-12-03T01:43:26Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-1cbb224a2e8d41adb99f4e7f5e57a2b0.md.
Vector and report tests are written first; the initial compile run checks missing-function failure. CodeGraph has no indexed symbols, so repository source supplies the port contracts.
Implemented the eight functions in the two assigned source files. First focused race run is underway; four Go files total 672 lines after formatting.
Focused race tests pass: 110 exact rows, 240 norm/relative value rows, 90 L1/ULP rows, all report properties and the 36-function coverage map. Next run the full gate and address lint findings.
