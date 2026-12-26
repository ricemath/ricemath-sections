# Bibliography register

Every public function shows where its method comes from and how it works inside. The statement must be
true, so a gap stays visible until it is closed. Check: `python3 -I tools/bibliography.py --check` (in the
gate). Write the generated files: `python3 -I tools/bibliography.py --write`.

Owner decision of 2026-12-25 about sources: see `AGENTS.md`, section 1. A function whose only named source is a
paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of
2026-12-25". At the time of writing, no function of the registered modules is in that case.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year` (`"unknown"` when not known), and when
  they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where
  and when the data were checked, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `module` (the file `src/<module>.rs`), `kind`, `method`
  (`docs/methods/<module>.md#<heading slug>`), `refs` (list of `{work, locator, read, via, role}`), `note`,
  and for `same-as` the key `of`.
  - `read`: `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  - `role`: formula, algorithm, constants, range or see-also.
  - `kind`: published, textbook, derived, definition, algorithm, constants, same-as.
- `docs/methods/<module>.md`: one `## ` section for each function that is not same-as.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.

A function is complete when it is `definition` or `derived` with its section, or another kind with one ref that
has a locator and `read` direct or via, or `same-as` a complete function. A locator is never written unless it
was read: write `missing`.

A module is in scope of the check when `functions.toml` has an entry with its name in `module`. Add the next
module by adding its entries.
