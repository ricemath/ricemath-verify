I will reproduce the named MATLAB generator failure and inspect the batch export classification.
I will preserve the existing batch API and repair the binding expectations or generator as supported by the tests.
I will run focused tests with mw-test; the full gate is reserved for merge tests by the task instructions.
The generator explicitly skips caller-owned _batch exports; the regression expectation predates these exports. The first mw-test invocation used an unsupported command form; retrying with the named Rust test file.
The mw-test wrapper supports --full to bypass Python-only affected-test collection. Running the original regression through that route before restoring the batch expectation fix.
Reproduced the exact skipped-set failure (1 failed, 1 passed). Added _batch to the header-derived skipped expectation, retaining scalar-counterpart and not-bound assertions; checking MATLAB generation and core batch tests together.
Completed: mw-test --full tests/matlab_generator.rs tests/batch.rs --locked -j 2 passed all 10 tests (MATLAB 2, batch 8, including benchmark page); rustfmt --check and git diff --check passed. Full gate intentionally left to merge tests. Only the regression expectation and this required work note changed.
