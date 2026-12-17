Plan: cobol/ with copybooks over capi header, test programs replaying fixture results (from wasm example fixture_results), README user page, gate step, check_pages entry.
Why: owner request; acceptance = every callable function tested, rejection -> status, GATE GREEN.
Note: scope lists docs/pages; fixtures/tools untouched except gate.sh and check_pages.py.
- tested: cobc 3.2 passes COMP-1 BY VALUE wrongly (promoted to double); fix: float bits in low half of a COMP-2. Callbacks work. Next: copybooks + replay.cob.
- 2026-12-17T14:41:53Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-31ba99307b6f48839dce29ae1fcaa7fa.md.
- replay.cob + dispatch.cpy written; compiling and fixing.
- replay 8144/8144 ok; README generated; gate step added; running gate.
- gate prerequisite test (.github, out of scope) rejects cobc in the early list; check moved to the COBOL step. CI setup lacks GnuCOBOL.
- 2026-12-17T14:47:05Z launcher: no commit for 61 s; 462 s elapsed. Files changed so far: README.md, cobol/README.md, cobol/copy/ricemath-float.cpy, cobol/copy/ricemath-status.cpy, cobol/copy/ricemath-types.cpy, cobol/examples/example.cob, cobol/tests/checks.cob, cobol/tests/dispatch.cpy, cobol/tests/replay.cob, cobol/tests/run.sh, cobol/tests/support.c, docs/c-api.md.
- 2026-12-17T14:48:05Z launcher: no commit for 60 s; 522 s elapsed. Files changed so far: README.md, cobol/README.md, cobol/copy/ricemath-float.cpy, cobol/copy/ricemath-status.cpy, cobol/copy/ricemath-types.cpy, cobol/examples/example.cob, cobol/tests/checks.cob, cobol/tests/dispatch.cpy, cobol/tests/replay.cob, cobol/tests/run.sh, cobol/tests/support.c, docs/c-api.md.
- 2026-12-17T14:49:05Z launcher: no commit for 60 s; 583 s elapsed. Files changed so far: README.md, cobol/README.md, cobol/copy/ricemath-float.cpy, cobol/copy/ricemath-status.cpy, cobol/copy/ricemath-types.cpy, cobol/examples/example.cob, cobol/tests/checks.cob, cobol/tests/dispatch.cpy, cobol/tests/replay.cob, cobol/tests/run.sh, cobol/tests/support.c, docs/c-api.md.
