# Worker notes for VERIFY-HISTOGRAMS-C-BINDINGS (demand-a7d5ef0100994a5ba701cb18cad7ae13)

- Plan: inspect current HEAD vs base f4d2360475661557174ad28948a76a6182deacd2 to see what is already implemented for `merge_histograms`, `histogram_total`, and `error_quantile` across C (`capi/`) and all target languages (`csharp/`, `java/`, `python/`, `perl/`, `matlab/`, `r/`, `fortran/`, `cobol/`, `excel-xll/`) plus docs.
- Also fix the review finding (looks like `rustfmt` failure in `capi/` from `tools/gate.sh`).
- Will run focused gate steps and tests for every modified component, commit after each step, and verify all acceptance criteria.
- 2026-12-25T16:53:06Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-a7d5ef0100994a5ba701cb18cad7ae13.md.
- 2026-12-25T16:54:06Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-a7d5ef0100994a5ba701cb18cad7ae13.md.
- Implemented `VERIFY.MERGE_HISTOGRAMS`, `VERIFY.HISTOGRAM_TOTAL`, `VERIFY.ERROR_QUANTILE` in `excel-xll/src/udf_list.h`, `excel-xll/src/xll.c`, added replay & direct tests in `excel-xll/tests/replay.c` and `excel-xll/tests/harness.c`, updated `docs/excel-xll.md`. Running XLL cross-build, clang-tidy, cppcheck, and wine harness.
- Reduced cognitive complexity in `excel-xll/tests/replay.c` (`matches_hist` and `report_diff`).
- Fixed 24-byte buffer overflow in `cobol/copy/ricemath-types.cpy` (`RM-HIST-OUT` OCCURS 32 -> 35) and added full histogram replay (functions 33-35) in `cobol/tests/replay.cob` and `cobol/tests/dispatch.cpy`.
- Updated `cobol/README.md`, `docs/pages/functions.md`, `CHANGELOG.md`. Running XLL and COBOL checks.
- 2026-12-25T16:58:38Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/copy/ricemath-types.cpy, cobol/tests/dispatch.cpy, cobol/tests/replay.cob, docs/excel-xll.md, docs/pages/functions.md, docs/worker-notes/demand-a7d5ef0100994a5ba701cb18cad7ae13.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
