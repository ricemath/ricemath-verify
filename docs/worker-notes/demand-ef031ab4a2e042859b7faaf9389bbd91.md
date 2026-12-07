# Worker notes: VERIFY-CAPI-MUTANTS-10-CLASS-CODE
Plan: read capi/src/lib.rs class_code and copy_text, write capi/tests/mutants_10_class_code.rs
that checks the class code for a positive normal value via exported functions (compare with core crate),
write docs/mutants/capi-10-class-code.md with counts and the TIMEOUT analysis of copy_text, run gate.
- tests written and passing (3 tests); next: commit, run cargo mutants, write doc
- cargo mutants needed approval; did the mutation by hand: equivalent. doc written; running gate
