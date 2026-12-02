Implement the histogram merge, total, and error quantile work packet.
Read the plan and allowed reference code, then write Rust tests before implementation.
Generate independent integer and numpy reference rows without editing existing fixtures.
Validate the focused tests and project gate; preserve the authorized file scope.
Tests now fail on the missing functions; quantiles need exact u128 sums and overflow-safe rank arithmetic.
Generated all 38 O/X rows and implemented the APIs; correcting a test borrow before running the gate.
Focused tests pass; the gate found unused shared helpers, now resolved through the existing error-bin replay entry point.
Clippy passes; quantile rows now cover all four fractions on empty, populated, and outside-only inputs; fixing the last generator line-length lint.
The full default-feature suite and doctests pass; the gate is checking no_std tests and documentation next.
Complete: all 38 generated rows and properties pass; full gate ends GATE GREEN, including no_std and microcontroller builds; only task files and required notes changed.
