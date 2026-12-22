Plan: copy the three pinned template workflows, set the env block for ricemath-verify, keep the old publish job and the fixture replay step.
ci-template.md is not available offline: ask for it with NEEDS_INPUT.json.
tools/check_wheels_workflow.py checks wheels.yml: it needs the publish job text unchanged.
Workflows written, tests skip without python3. Waiting: ci-template.md fetch (NEEDS_INPUT.json). Next: run gate.
- 2026-12-22T17:30:02Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/sources/ci-template/c-release.yml, docs/sources/ci-template/release-ci.yml, docs/sources/ci-template/wheels.yml, docs/worker-notes/demand-1e224adf9eab4cb6bfff92e9b42e927e.md, tests/lint_standard.rs, tests/matlab_generator.rs, tests/solar_oracle.rs.
