Plan: add JSDoc types to wasm/js/sections.js only (typedef for raw wasm exports, param types, @override on name, typed api record). No runtime change.
Note: the `tsc` here is filtered by a wrapper and prints "No errors found", so I cannot see the real TS codes; I annotate every untyped site by reading. No MANIFEST entry for sections.js; baseline.txt has no JS lines, so no change there.
