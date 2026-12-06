Task: clear go lint findings in histogram.go (gocritic), report.go (errcheck), tolerance.go (gocritic).
golangci-lint prints nothing here (exit 3), so sites were chosen by reading.
Edits: report.go checks WriteReprF64 error; tolerance.go Check kind switch -> if/else; histogram.go Add err shadow renamed.
tools/lint/baseline.txt has no go entries (only src/float.rs 1), so nothing to lower.
Next: go test, commit.
