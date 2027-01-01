# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of two integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or ln 10.
Round an exact number to the float type once only. This rule follows the owner's decision
of 2026-12-24, reproduced in the task packet; it introduces no external source.

The arithmetic rules are:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the one fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, `cbrt` for
  `1/3`, and `pow` with one constant for another fixed `p/q`.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or write one
  constant with 17 significant digits and its exact formula in a comment. A number
  defined by a standard has all its digits. The source rules in AGENTS.md still apply.
- f. Write a power of ten as `1eN` with nonnegative `N`. Divide instead of writing a
  negative power of ten: `x / 1e7`.
- g. A measured, fitted, or chosen number is not exact. Write it as its source prints
  it and mark it `cited`, with a citation to its documentation.

## The gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory cases and
`python3 -I tools/check_exact_numbers.py` for the scope. The gate step
`tools/gate.d/15-exact-numbers.sh` runs both, in that order. The tool uses only the
Python standard library.

The checker reads paths relative to the repository root from `tools/exact_scope.txt`.
Empty lines are ignored; a path that is not a file fails the check. It reads code before
a standalone `#[cfg(test)]` line and ignores comments (including nested block comments),
strings, raw strings, and character literals. Lifetimes remain code. Integer literals,
base-prefixed literals, tuple indices, ranges, and integer method calls are not decimal
literals. Underscores and float suffixes do not change a decimal literal's value.

A decimal passes when its exact decimal value is an integer or has a power of two as its
denominator. The check does not first convert it to a float. Other decimals require one
of these marks at the start of a `//` comment:

- `// cited: <source>` permits the numbers on that line under rule g.
- `// cited-begin: <source>` through `// cited-end` permits a block under rule g.
- `// exact-ok: <reason>` permits a tolerance or an algorithm limit on that line.
  It must never excuse a number in a formula.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants under rule e. The reason gives the formula or the generator.

A reason or source after the colon must contain text. A comment such as
`// note: cited: x` does not count. The checker verifies mark syntax; review must verify
that the source or reason fits the permitted use. It does not prove the algebraic rules
b through f or validate the cited source.

A refused decimal reports its file, line, and original spelling:
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`; the self-test prints
`check_exact_numbers self-test: ok`.

## Initial scope

The initial scope contains **23** tracked, hand-written Rust source files. It includes
all currently passing files among the 28 tracked Rust files outside generated folders.
Files in a folder named `generated`, or whose first comment identifies a tool as their
writer, are excluded. Future tasks that add source files with new functions add their
paths to the scope.

The following existing files remain outside the scope, with **26** refused literals in
total. These counts come from running the checker on the tracked source files. No Rust
source, public name, or result bit is changed by this task.

| Source file | Refused literals |
| --- | ---: |
| `src/fem.rs` | 1 |
| `src/segment.rs` | 16 |
| `src/simd/aarch64.rs` | 1 |
| `src/torsion.rs` | 5 |
| `src/uncertain.rs` | 3 |

A later task can review these literals and their citations. This task does not repair
or mark existing numbers to make more files pass.
