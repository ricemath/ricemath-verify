Trace the reported batch number-form generator failure against the current checkout.
Keep the existing batch API and benchmark work; repair only the integration needed for focused checks.
Run focused tests through mw-test; leave the full gate to merge tests as instructed.
Confirmed generator looks up absent batch bindings before checking unavailable forms; CodeGraph has no indexed symbols, so used direct reads. Next add a Rust regression and skip rows with no generated forms.
Added the Rust regression for Wasm generation with disabled batch forms. Default mw-test affected selection passed a pytest-only option to Cargo; retrying the explicit test with --full.
Regression failed with the reported abs_error_batch KeyError, then passed after deferring binding lookup until an available form is requested. Core, C and Wasm number-form checks now pass without regenerating output.
Focused Rust tests passed: 8 batch cases and 3 number-form cases, including the new regression. Checking no_std and lint behavior next; full gate remains reserved for merge tests.
Default and no_std focused runs both passed all 11 tests. Targeted Clippy, rustfmt and Ruff checks passed. Building the Wasm artifact to run the existing number-form consumer tests through mw-test.
Complete: existing Wasm number-form suite passed all 48 tests, including missing-form rejection; diff whitespace check passed. Final changes are deferred binding lookup, its failing-then-passing Rust regression, and this required work record. Full gate was not run, per task instructions.
