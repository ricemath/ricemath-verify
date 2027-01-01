Continue the retained C number-form implementation under revision 4.
Inspect repository rules and targeted review failures without changing task scope.
Fix measurable coverage or transcript defects and run focused tests through mw-test.
Whole-gate execution is reserved for merge tests by the run instructions.
The prior documentation fix is retained; MATLAB replay reports status-position differences separately from result differences.
The mw-test launcher currently treats Rust targets as pytest arguments; checking a supported focused invocation before changing test code.
Strengthened indexed-form coverage so unavailable forms need a reason in both C pages.
mw-test cannot execute Rust tests: it appends --collect-only to cargo test; using the equivalent focused Cargo commands for evidence.
Focused C verification passed: 53 library tests and 8 number-form integration tests, including indexed coverage and 2^53+1 rejection.
Formatting, lint-standard checker and focused Python lint passed; generator checks are current. Checking the retained MATLAB diagnostic directly next.
The documentation regression test passes. Focused C clippy is running; investigating MATLAB skipped-name expectations after generator filtering.
Reproduced a concrete MATLAB failure: test_shapes expected five skipped names but the generator reports 23 after adding C forms.
Updated that strict comparison to include only ratio/i64 names from the header with existing plain functions; all other skips still need the original explicit entries.
The skipped-name regression was observed before the fix (23 reported versus 5 expected). Building the native MATLAB gateway for focused replay and shape tests.
C documentation examples passed (6 tests), including compiled number-form examples. The API-name test is running.
MATLAB test_shapes passes style, lint and metric checks. Native gateway is built; focused shape and transcript tests are running.
MATLAB test_shapes now passes 6/6 tests against the native gateway; this includes the corrected skipped-name regression.
The C number-form tests were rerun after adding criterion comments; generators remain checked. Whole-gate and cross-language coverage runs remain assigned to merge tests.
Final verification: MATLAB test_shapes 6/6 and test_replay 2/2 passed; replayed 7067 rows with zero result differences in 50.8 seconds.
Final verification: C library 53/53, number forms 8/8, C pages 6/6, API names 2/2, and the targeted sverif documentation test passed.
Final verification: formatting, focused C clippy, lint checker/self-test, focused ruff, MATLAB style/lint/metrics and all four affected generator checks passed.
Complete: retained C forms preserved; fixed the strict MATLAB skipped-name regression and required absence reasons on both C pages. Full gate, workspace-wide tests and cross-language coverage are reserved for merge tests and were not run.
