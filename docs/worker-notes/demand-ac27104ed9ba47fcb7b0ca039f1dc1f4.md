I inspected the repository rules and confirmed the shared number crate files exist.
The working checkout lacks the dependency and patch entries despite the listed prerequisite.
I will add the number API, exports, dependency wiring, notice output, and CHANGELOG part.
The focused Rust unit tests pass; local Cargo locks now resolve the vendored crate.
I corrected formatting and updated the public re-export regression test with both type names.
Next I run clippy, lint checks, and the full gate.
Clippy, lint baseline, notice consistency, and joined-part checks pass.
The full gate is running; its prerequisite checks and package build have passed so far.
