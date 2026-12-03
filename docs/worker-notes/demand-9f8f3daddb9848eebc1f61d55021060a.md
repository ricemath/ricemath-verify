I will reduce the score implementation and tests to the required 400-line budget.
I will preserve the existing behavior and required fixture and property coverage.
I will run the focused Go race tests and the project gate before handing off.
Reduced summary formatting and reused slices predicates; next I will consolidate test helpers and run focused tests.
Focused race tests started. Reused shared writer and histogram helpers; retained every requested Rust test port and replay while removing optional extra tests.
The two Go files now total 394 lines; all requested Rust ports and 131 fixture rows remain. I am running the gate.
Focused race tests passed. The gate hit a read-only staticcheck cache; I will rerun with writable caches under /tmp.
Complete: score files total 391 lines (399 with these notes); all requested Rust ports and fixture replays remain, focused race tests pass, and tools/gate.sh ends GATE GREEN.
