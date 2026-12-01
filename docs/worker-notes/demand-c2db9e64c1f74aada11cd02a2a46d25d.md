Review the existing table-reader change and the function-count finding.
Reduce functions to the budget without changing the public API or behavior.
Run focused Rust tests and the declared project gate; retain the authorized file scope.
The existing reader is complete. Consolidated related fixture properties and CRLF/Unicode properties without dropping assertions; checking both feature modes next.
Focused tests pass: five with std and three without default features. All original assertions remain; gate validation is running.
Complete: removed two standalone test functions while retaining every assertion. Focused std/no_std tests and the full tools/gate.sh pass; final line GATE GREEN. Only tests/table.rs and this required worker note changed.
