# One lint script for the other languages

- `tools/lint.sh` lints the languages other than Rust and Python. With no argument it takes only the languages that the branch changed. The gate runs it with `--all`.
