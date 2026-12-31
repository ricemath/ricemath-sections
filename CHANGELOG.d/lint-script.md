# One lint script for the other languages

- `tools/lint.sh` lints the languages other than Rust and Python. With no argument it takes only the languages that the branch changed. The gate runs it with `--all`.

- Fix missing formatter failures and use the Ada library project and current Excel lint configuration. Keep MATLAB lint and metrics in the shared script; remove an unrelated, invalid Fortran sequences source from this sections package.

- Retain the strict Excel ESLint gate command, make the shared lint script executable, and guard the script regression tests on Unix.
