Plan: add .github/cross.toml, set CROSS_CONFIG in release-ci.yml emulated job, add test reading both files, fix C char casts in capi/tests, run cargo check aarch64 and gate.
- edited cross.toml, release-ci CROSS_CONFIG line, cast fixes; next: test file capi/tests/ci_cross_config.rs
- cargo check aarch64 exit 0; test file written; running ci_cross_config test and gate
