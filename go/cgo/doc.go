// Package sectionscgo optionally calls the Rust section calculations through the C library.
// It requires cgo and target/release/libricemath_sections_capi.a, built with cargo build --release -p ricemath-sections-capi.
// Results retain the Rust calculation bits; the pure Go package sections is the default for portable applications.
package sectionscgo
