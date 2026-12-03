This attempt addresses the 400-line budget finding for the four Go table and tolerance files.
I will reuse existing helpers and consolidate tests while preserving fixture replay coverage.
I will run focused Go tests and the declared project gate, without git writes.
The existing implementation totals 744 lines. I am consolidating table representation and preserving all fixture routes; property ports may be trimmed as authorized.
- 2026-12-03T01:01:42Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md, go/table.go, go/table_test.go, go/tolerance.go, go/tolerance_test.go.
- 2026-12-03T01:02:42Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md, go/table.go, go/table_test.go, go/tolerance.go, go/tolerance_test.go.
- 2026-12-03T01:03:42Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md, go/table.go, go/table_test.go, go/tolerance.go, go/tolerance_test.go.
- 2026-12-03T01:04:42Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md, go/table.go, go/table_test.go, go/tolerance.go, go/tolerance_test.go.
- 2026-12-03T01:05:42Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md, go/table.go, go/table_test.go, go/tolerance.go, go/tolerance_test.go.
- 2026-12-03T01:06:42Z launcher: no commit for 60 s; 480 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md, go/table.go, go/table_test.go, go/tolerance.go, go/tolerance_test.go.
Table parsing now stores checked records once; MinAbs reuses AbsError with identical validation. The first rewrite script failed before changing tolerance.go and was corrected.
Focused race tests passed before test consolidation. The four Go files now total 377 lines; all fixture replay counts remain asserted. Rust property-grid ports are omitted under the packet allowance.
Consolidated replay tests pass with the race detector. The gate reached staticcheck but its default cache is read-only; retrying with XDG_CACHE_HOME under /tmp.
