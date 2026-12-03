Read the repository rules and inspect the existing Go API and fixture rows.
Add five executable examples and tests that keep the guide synchronized.
Write docs/go.md and add the single requested README paragraph.
Run focused Go checks, exercise a documentation mismatch, and run tools/gate.sh.
Inspected the Go API, gate configuration, error types, and example fixture inputs; next write synchronization tests first.
New document tests fail as expected with docs/go.md absent; fixed an import collision with the existing token helper.
- 2026-12-03T02:02:32Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-e6f5b373388d4d9baad4ae700ff9f45d.md, go/docs_test.go, go/example_test.go.
Wrote five examples, the API guide, and the exact README paragraph; running focused race tests and checking synchronization.
Focused race tests and the full gate are running; added 195 Go lines and corrected fixture-file names in the guide.
