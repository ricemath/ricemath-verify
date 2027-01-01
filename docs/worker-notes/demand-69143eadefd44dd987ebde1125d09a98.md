Continue the existing batch implementation without changing its plan or scalar semantics.
Inspect repository rules and retained documentation and language coverage failures.
Fix only the missing documentation or coverage declarations, then run focused tests with mw-test.
The whole gate is reserved for merge tests under the session rules.
The existing head already contains the C API batch table and Java pending-call reasons and gap list; focused Rust and Java checks are now running to verify the retained findings.
Both mw-test attempts failed before executing tests: the runner passed pytest's --collect-only option to cargo test. Investigating the runner invocation without running the whole gate or changing project checks.
mw-test --full runs explicit Rust targets correctly. Three C tests passed; Python buffer tests need the release C library, so that build is underway. Language gap validation passes for all 13 languages; targeted refurb checks and Java coverage are next.
