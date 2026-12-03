Port table and tolerance APIs into the four assigned Go files.
Read the Rust implementations and tests to preserve validation order and error details.
Write failing Go tests first, replay generated fixtures, then run the focused race tests and project gate.
Rust source and replay helpers reviewed; the supplied CodeGraph index has no symbols, so direct source reads are required. Use generic table types as requested and preserve Rust numeric rounding.
- 2026-12-03T00:53:07Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-6b35df8071db4c17a07c1be4a9bf63c1.md.
