I will inspect the project plan and the current Rust dependency statements.
I will identify usage of ricemath-core from the local Rust sources.
I will correct current crate claims while preserving release history and other language claims.
I will run focused checks for the changed docs and the project gate steps that cover them.
The source shows ricemath-core supplies the numeric Float supertrait and shared measured uncertainty types; I updated the README and crate docs accordingly.
Focused verification passed: cargo test --offline --locked --doc -j 2 ran 141 doctests; diff whitespace check passed, and Cargo.toml still lists libm plus num_core.
Final review confirms release history and non-Rust package claims were untouched; the whole gate was intentionally not run per the session budget.
