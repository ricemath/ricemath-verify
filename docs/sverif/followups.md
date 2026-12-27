KEY_TAIL: SVERIF-FIX-R4-1-SPEC-CITATIONS-WORK-KEY
TITLE: Add the work key to the spec citations (finding F5)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 of docs/sverif/report.md (grade B, open after recheck 5). The test d6_5_citation_entries_have_fields in tests/sverif.rs counts 16 of 19 citations entries in spec/*.yaml without a work key. Add the key to each entry from the work the entry already names. Do not change a locator or a read value. Files it may change: spec/*.yaml, tests/sverif.rs, docs/sverif/report.md. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given spec/*.yaml, when `cargo test --offline --test sverif d6_5` runs, then every entry has a work key.
2. Given docs/sverif/report.md, when F5 is read, then it is marked closed with the test id.

KEY_TAIL: SVERIF-FIX-R4-2-GO-WRITER-ERROR-D5-13
TITLE: Settle D5.13 for the Go writers (finding F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade B, open after recheck 5). Statement D5.13 is no: Go returns the writer error itself, not IoError, when the writer fails. Decide with the owner whether the code or the statement changes, then make that one change. Files it may change: go/field.go, go/field_test.go, docs/sverif/dod.md, tests/sverif.rs, docs/sverif/report.md. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a Go writer that fails, when WriteReprF64 runs, then the result matches the text of D5.13.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif d5_13` runs, then it passes.
3. Given docs/sverif/report.md, when D5.13 is read, then it is yes with evidence.

KEY_TAIL: SVERIF-FIX-R4-3-REMAINING-SKIPPED
TITLE: Re-check the SKIPPED statements that need tools or private counts (finding F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade B, open after recheck 5). Still SKIPPED: D5.9 and D5.10 (wasmtime and wasm-pack are not installed), D3.1 (no cargo public-api), D3.16 (counts are private), D6.7 (examples are not run), D7.4, D7.7, D8.14. Prove each with a Rust test or keep SKIPPED with a reason that names the missing tool. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given D5.9 and D5.10, when the tools exist, then a test runs the replays; otherwise the report names the missing tool.
2. Given D3.1, D3.16, D6.7, D7.4, D7.7 and D8.14, when the report is read, then each is yes with evidence or SKIPPED with a reason.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
