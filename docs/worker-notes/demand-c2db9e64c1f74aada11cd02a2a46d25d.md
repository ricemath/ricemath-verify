Implement the fixture table reader within the three task files.
Start with replay and property tests to prove the missing API fails.
Follow the borrowing format rules, then run focused tests and the project gate.
Read format rules and replay helpers; the CodeGraph index has no symbols, so using direct repository reads. Writing replay and property tests next.
New replay and property tests fail with unresolved parse_table/read_file imports, proving the base failure. Implementing the documented borrowing reader next.
