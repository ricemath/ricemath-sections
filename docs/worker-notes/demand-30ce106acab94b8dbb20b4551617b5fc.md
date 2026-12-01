# SECTIONS-WASM-1-CRATE-CALL-EXPORTS-FOR-ALL-FUNCTIONS

Add workspace member `wasm/` with one safe `call` over the 32 public functions (module paths, fixture argument order) and a thread-local C ABI (`f64` and `f32`, no imports). Docs in `docs/wasm.md`. No wasm-bindgen, no new external crate, no edits under `src/`, `tests/`, `tools/` or `capi/`.

- Read `capi/src/lib.rs`, `tests/fixtures.rs` names, and the replay closures so argument order matches the core.
- Next: write `wasm/Cargo.toml`, `wasm/src/lib.rs`, `docs/wasm.md`, and the root/`AGENTS.md` edits, then test.
