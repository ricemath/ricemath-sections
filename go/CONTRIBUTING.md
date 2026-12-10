# Contributing

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` in this repository.
A change starts there. Then change the Go code to match.

## Test

Run `go test ./...` in this folder.
Run `tools/gate.sh` in the repository root to check everything.

## Format and lint

`tools/gate.sh` runs `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`.
The lint settings are in [.golangci.yml](.golangci.yml).

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root.
The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-sections/issues.
