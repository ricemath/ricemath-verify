Read the repository rules and inspect the existing Go API and fixture rows.
Add five executable examples and tests that keep the guide synchronized.
Write docs/go.md and add the single requested README paragraph.
Run focused Go checks, exercise a documentation mismatch, and run tools/gate.sh.
Inspected the Go API, gate configuration, error types, and example fixture inputs; next write synchronization tests first.
New document tests fail as expected with docs/go.md absent; fixed an import collision with the existing token helper.
- 2026-12-03T02:02:32Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-e6f5b373388d4d9baad4ae700ff9f45d.md, go/docs_test.go, go/example_test.go.
Wrote five examples, the API guide, and the exact README paragraph; running focused race tests and checking synchronization.
Focused race tests and the full gate are running; added 195 Go lines and corrected fixture-file names in the guide.
Focused run exposed Go ignoring Output blocks grouped with docs:end; separated comment groups and added a runnable-example check.
All five examples and both document tests pass with race detection. A changed guide output fails with docs/go.md:227 and output line 1.
First gate reached Go formatting but saw the concurrent example edit; checking final formatting before rerunning.
Confirmed required guide sections, no TODO text, all documented fixture paths, and the exact README paragraph placement; final gate running.
Gate revealed goimports drops the unaliased module import (path ends in go); made the verify import alias explicit in the example and guide.
Both final formatter checks are clean with the explicit import alias; rerunning the gate against the final files.
Final gate passed formatting, then staticcheck could not write its default cache under the sandbox. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
Gate lint found G304 in the new file reader; changed it to the repository fixture reader pattern using os.DirFS and fs.ReadFile, without suppressions.
Final focused race run passes all five examples and both document tests; full gate continues with writable linter caches.
The full gate is still running after the focused pass; waiting for its final result, with no further code changes.
Complete: tools/gate.sh exited 0 and ended GATE GREEN, including zero linter issues, Go race tests and all five cross builds. All requested files and checks are complete.
