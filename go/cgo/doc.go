// Package sectionscgo optionally calls the Rust section calculations through the C library.
// It requires cgo and target/release/libricemath_sections_capi.a, built with cargo build --release -p ricemath-sections-capi.
//
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does).
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
//
// Results retain the Rust calculation bits; the pure Go package sections is the default for portable applications.
package sectionscgo
