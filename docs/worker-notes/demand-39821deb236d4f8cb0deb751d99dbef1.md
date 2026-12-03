Implement VERIFY-LINT-STANDARD-V1 against the existing repository setup.
Read the plan and provenance first, then check lint configuration and enforcement.
Preserve fixture values, computed results, dependencies and the authorized branch.
Run focused lint checks and the full declared gate before handing off.
Existing standard configuration and checker self-test pass (7 baseline exceptions). Add Rust regressions for attribute parsing: quoted diagnostic text must not be treated as an allow or expect directive.
