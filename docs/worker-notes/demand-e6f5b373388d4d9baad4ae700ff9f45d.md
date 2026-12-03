This attempt addresses the reported 451-line change against the 400-line budget.
I will retain the documentation, five examples, and document checks while reducing duplication.
I will run the focused Go tests and the declared project gate, without changing library code.
Removed redundant Go AST example checks; Go itself executes every Output block. Condensed guide prose without dropping required sections.
Focused race tests pass; an altered output is rejected at its document line. Gate needs writable lint caches; rerunning with temporary cache paths.
Complete: 397 added lines including README and these notes; five examples, two document tests, mutation check, and the full gate pass (GATE GREEN).
