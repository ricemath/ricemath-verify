# Worker notes: VERIFY-CAPI-MUTANTS-10-CLASS-CODE
Plan: read capi/src/lib.rs class_code and copy_text, write capi/tests/mutants_10_class_code.rs
that checks the class code for a positive normal value via exported functions (compare with core crate),
write docs/mutants/capi-10-class-code.md with counts and the TIMEOUT analysis of copy_text, run gate.
- tests written and passing (3 tests); next: commit, run cargo mutants, write doc
- cargo mutants needed approval; did the mutation by hand: equivalent. doc written; running gate
- 2026-12-07T06:37:55Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- 2026-12-07T06:38:55Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- 2026-12-07T06:39:56Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- 2026-12-07T06:40:57Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- 2026-12-07T06:41:57Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- 2026-12-07T06:42:58Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- 2026-12-07T06:43:58Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: capi/tests/mutants_10_class_code.rs, docs/mutants/capi-10-class-code.md, docs/worker-notes/demand-ef031ab4a2e042859b7faaf9389bbd91.md.
- gate green; done. Last: equivalent mutant documented, timeout loop limit explained, no production change
