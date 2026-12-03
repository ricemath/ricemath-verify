Port table and tolerance APIs into the four assigned Go files.
Read the Rust implementations and tests to preserve validation order and error details.
Write failing Go tests first, replay generated fixtures, then run the focused race tests and project gate.
Rust source and replay helpers reviewed; the supplied CodeGraph index has no symbols, so direct source reads are required. Use generic table types as requested and preserve Rust numeric rounding.
