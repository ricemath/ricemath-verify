# Contributing to verify for Go

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` in this repository. Start a change there. Then change the Go code to match.

## Test

- Run `go test ./...` in `go/`.
- Run `tools/gate.sh` from the repository root to check everything. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The configuration is `go/.golangci.yml`. The gate also runs `go vet`.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks that they are the same. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-verify/issues.
