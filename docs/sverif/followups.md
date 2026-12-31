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

## Disposition of every open finding and non-passing statement (2026-12-31)

The task descriptions above are retained as history; this table records the current
repair or the reason the full claim cannot be closed in this repository. A passing
inventory test does not close a citation or accuracy gap. No grade is assigned.

| Finding or statement | Disposition | Proof or reason |
|---|---|---|
| F5 | cannot be closed with the registered sources | d6_5_citation_entries_have_fields still measures 19 entries, 16 without work. Most describe repository definitions or recalled methods; the only registered external work is ieee754-2019. Sixteen arbitrary references to that standard would be false. Register appropriate works from their actual texts before assigning keys; do not read a paid standard or invent a locator. This remains open. |
| F2 | repaired in part; cannot be closed as a whole | The individual remaining statements below distinguish executed tests from unproved universal claims. D3.16 and D5.13 are repaired, and the fresh replay guard now rejects invalid results. |
| D3.1 | cannot be closed by the present matrix | tests/sverif.rs d3_1_float_edge_matrix exercises both types but not every float argument role. cargo-public-api is unavailable; even installing it would only list the API, not prove the missing behavior matrix. No exhaustive coverage claim is made. |
| D3.16 | repaired | tests/sverif.rs d3_16_saturated_histogram_add_merge_and_total reaches u64::MAX in 64 public merge steps and checks add, merge and total after saturation. Existing d2_13_merge_and_saturation independently covers cell and outside counters. |
| D5.9 | cannot be closed by existing per-binding replays | No batch harness sends every fresh independent oracle point through all five surfaces. Native equality alone is not an independent accuracy oracle. wasmtime and wasm-pack are absent, but Node runs the existing wasm ABI; missing tools alone were an incorrect explanation. |
| D5.10 | repaired for C and wasm replay; cannot be closed universally | cargo test --offline --locked -j 2 -p ricemath-verify-capi --test replay; cargo run --offline --locked -j 2 -p ricemath-verify-wasm --example fixture_results, then node wasm/tests/replay.mjs with the built wasm and transcript. Node checks the END row count and every function. The hostless wasm read_file deliberately returns Io, so no-exception equality with native filesystem calls is impossible. All-five independent oracle/row-count accounting is not established. |
| D5.13 | repaired | Corrected dod.md to the existing contract: C callback errors are Io; Go writer errors propagate unchanged; wasm/Python return text without a user writer callback. tests/sverif.rs d5_13_c_callback_failure_gives_io_and_go_passes_the_error_through and Go TestWriterErrorsPropagate and writer/error tests pass. No Go API behavior was changed. |
| D6.5 | cannot be closed with the registered sources | The F5 disposition applies to this statement: the test reports the missing work keys, not a citation-completeness success. |
| D6.7 | cannot be closed by a name inventory | d6_7_c_api_doc_lists_every_exported_function proves the listing. The gate has selected example execution steps, but not extraction/execution of every fenced example in every binding page. Do not infer execution from names being present. |
| D7.4 | repaired for fresh absolute and spacing rows; cannot be closed for every bound | tests/sverif.rs fresh_replay_rejects_nonfinite_and_malformed_results failed on NaN before repair. Absolute errors now compare exactly; ulp_size checks O and the magnitude of signed numpy.spacing bits. Other floats use 4*(eps*abs(o)+MIN_POSITIVE), as specified by spec/metric_rel.yaml and the shared route helper; this is a finite-sample route bound, not a universal 2-eps proof. A whole-repository bound audit is absent. |
| D7.7 | cannot be closed by unretained historical mutation counts | The previous report records targeted caught mutants, but contains no retained machine-readable outcomes for both requested edits. The counts alone are not reproducible evidence. A focused cargo-mutants filter for the exact <= to < edit found zero mutants in this session; the installed tool lists <= to > instead. A zero-mutant run is not proof. Ordinary boundary tests are not a claim that this mutation run occurred. |
| D8.14 | cannot be closed as a universal payload round trip | No common API across all five bindings promises to return arbitrary input NaN payloads unchanged. Text formatting/parsing discards payload information. C/wasm fixture bit replays test supported outputs but do not prove this stronger claim. |

Focused Rust regression: sverif_followups_cover_every_unresolved_statement checks
that every outstanding statement has a disposition and that D5.13 retains the Go
error contract. It fails on the original followups and statement text. The replay
regression also checks accepted finite values so rejection cannot pass vacuously.
Full-gate execution and the next independent assessment belong to the factory.
