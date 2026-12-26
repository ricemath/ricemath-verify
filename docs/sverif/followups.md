KEY_TAIL: SVERIF-FIX-1-PYTHON-CTYPES-MISSING-FNS
TITLE: Bind x_bin, error_bin, parse_expect, list and the two writers in the Python ctypes package
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (statement D5.4, grade C): python/pyrmathverify does not list x_bin, error_bin, parse_expect, list, write_repr_f64 and write_repr_f32, although capi/include/ricemath_verify.h exports them. This row turns on the ignored test `python_ctypes_lists_every_function` in tests/sverif.rs (remove its `#[ignore]` line). Files it may change: python/pyrmathverify/, python/tests/, tests/sverif.rs, docs/python.md. The docstring in python/pyrmathverify/__init__.py that says "no C exports" must be corrected. Pass when: `tools/gate.sh` exits 0, its last line is `GATE GREEN`, and `cargo test --offline --test sverif -- --ignored` runs no test.
CRITERIA:
1. Given the base, when python/pyrmathverify/__init__.pyi is read, then it has a `def` for each of x_bin, error_bin, parse_expect, list, write_repr_f64 and write_repr_f32.
2. Given a Python call of x_bin and error_bin with the fixture rows of tests/fixtures/, when the call runs, then the result equals the Rust result.
3. Given a failing writer callback, when write_repr_f64 runs from Python, then the Io error is raised.
4. Given the head, when `cargo test --offline --test sverif` runs, then the test `python_ctypes_lists_every_function` passes without `#[ignore]`.

KEY_TAIL: SVERIF-FIX-2-DOC-EXAMPLES-AND-CHECKS
TITLE: Add the missing doc examples and the SKIPPED checks of SVERIF-2
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 and F3 of docs/sverif/report.md (grade B). F3: fewer doc examples than public functions (vector.rs, field.rs, tolerance.rs, histogram.rs, table.rs); add one compiling example for each public function without one. F2: add tests in tests/sverif.rs for the statements marked SKIPPED in the report that a Rust test can prove (D3.4, D3.5, D3.6, D3.8, D3.9, D3.10, D3.11 for AbsRel and Ulps(2^63), D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.23 to D3.26, D4.2, D4.4, D4.6, D4.8 to D4.17, D8.x). Files it may change: src/ doc comments only, tests/sverif.rs. Any test that fails there is a new finding: mark it `#[ignore = "SVERIF F<n>: ..."]` and name it in docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the head, when `cargo test --offline --doc` runs, then every public function of src/ has at least one passing example.
2. Given the SKIPPED statements named in the text, when `cargo test --offline --test sverif` runs, then one test per statement passes or is ignored with a finding reason.
3. Given the head, when src/ is compared with the base, then only doc comment lines changed.
