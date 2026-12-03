I will port the Rust score and growth APIs into the two assigned Go files.
I will write fixture replay and behavioral tests first, preserving Rust validation and operation order.
I will run the focused race tests and the configured project gate.
Only the assigned Go files and this required worker note will change; the launcher handles commits.
Read Rust APIs and fixture replay helpers. Added all requested replay/property tests first; next verify missing-symbol failure.
- 2026-12-03T01:22:15Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-9f8f3daddb9848eebc1f61d55021060a.md, go/score_test.go.
Focused tests failed on missing Score/NewScore/WriteSummary, as required. Implemented the port and defensive copies; next format and run race tests.
