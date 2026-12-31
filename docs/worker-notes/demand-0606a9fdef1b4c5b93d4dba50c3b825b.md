I will inspect the repository rules, number-form index, and existing C generator before changing code.
I will preserve the existing C API and generate added forms from the shared index.
I will check coverage and numeric edge cases using focused tests and lint commands.
The full gate is reserved for the factory by the session instructions.
The existing C generator already emits float forms; I added a failing index coverage test and am generating scalar ratio/integer exports while preserving array and structure ABIs.
Generated nine scalar ratio/integer pairs and examples; added denominator, large-integer, float-overflow, error-detail, and pointer-order checks. Updating language exclusions and running focused checks next.
Compilation exposed redundant Rust qualification in generated wrappers; corrected the renderer. The coverage checker identified unnecessary Python exceptions; removed them. Remaining work is focused tests and final lint cleanup.
