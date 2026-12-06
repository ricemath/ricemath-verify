Implement the authorized Perl part 3 bindings in the named Perl files.
Read the plan, C API contract, and existing binding patterns before editing.
Write failing Perl tests, then implement table, tolerance, score, report, and vector wrappers.
Run the focused Perl checks and the project gate; record any environment limitations.
Read the existing dispatcher and C layouts; found the part 2 test fixes the export count at 20. Requested a narrow scope exception while continuing the new tests and bindings.
The new test failed on the unmodified binding as required. Implemented all 32 names; numeric and table calls now pass, with four expected error-message mismatches to correct from the C contract. Writer coverage is next.
All numeric/table checks pass after aligning error text with the core. Added writer round-trip and callback failure checks; checking native Rust output and full lint formatting next.
Native Rust probe confirmed numeric inputs, tables, tolerances, and exact writer text. The 152 part 3 checks pass in about 0.1 seconds CPU. Gate reached Go staticcheck but its default cache is read-only; rerun will use checkout-local caches.
Part 3 remains green, and all old functional checks pass. The sole Perl suite failure is the protected part 2 assertion of 20 exports versus the required 52; no exception response has arrived. Reducing duplication to satisfy the row line budget.
The gate passed Rust and Go lint checks with local caches, then hit disk quota while building Go race tests. Added AbsRel, later-tier, empty-file, and buffer-growth checks. The protected export-count assertion still needs an owner scope decision.
Fixed NUL-padded capacity detection; all 160 part 3 checks pass, including 9000-byte reads. Perl lint, formatting, and POD checks pass. Recorded the protected export-count scope question in NEEDS_OWNER.json; existing part 2 functional checks pass.
Stopped with all authorized bindings and tests written; focused tests and Perl quality checks pass. Full-suite completion needs the owner decision on the protected assertion, and the gate also needs sufficient disk quota for Go race compilation. No git write, push, publication, or protected test edit was performed.
Final check: grouped related POD signatures to keep the four Perl file changes below 400 added lines. All 160 part 3 checks, Perl lint, POD, formatting, and whitespace checks pass; owner question and gate disk-quota limitation remain.
