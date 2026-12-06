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
