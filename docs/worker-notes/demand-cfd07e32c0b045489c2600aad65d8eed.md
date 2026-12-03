Plan: add python/tests/test_replay.py only. Replays each R line of the pytest-step transcript through the Python package.
Layouts read from wasm/src/lib.rs (dispatch) and wasm/examples/fixture_results.rs (R line format).
Nine functions have no C export: they are listed by name and their skipped rows are counted (owner answer: 1115).
- Read sources, wrote the test file; next: run it, ruff, gate.
