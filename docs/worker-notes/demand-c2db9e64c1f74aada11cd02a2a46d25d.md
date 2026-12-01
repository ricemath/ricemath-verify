Implement the fixture table reader within the three task files.
Start with replay and property tests to prove the missing API fails.
Follow the borrowing format rules, then run focused tests and the project gate.
Read format rules and replay helpers; the CodeGraph index has no symbols, so using direct repository reads. Writing replay and property tests next.
New replay and property tests fail with unresolved parse_table/read_file imports, proving the base failure. Implementing the documented borrowing reader next.
All 24 table/file fixture rows and six tests pass; clippy passes. Used the equivalent String spelling because the fully qualified return type triggers unused_qualifications. Running the full gate next.
Full gate reached GATE GREEN, including host no_std and microcontroller build. Added the spec-required comparison of all three fixture record counts against MANIFEST; rerunning the gate for this final test.
Complete: final gate exits 0 with GATE GREEN; seven table tests pass with std and four without, and the microcontroller build passes. Fixture/spec integrity checks pass; only the three implementation files and this required worker note were authored. No git writes performed.
