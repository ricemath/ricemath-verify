# Bibliography register

This folder says where the method of each public function comes from. The tool is
`tools/bibliography.py`; `--check` is a step of `tools/gate.sh`, and `--write` makes the generated files.

## Files

- `works.toml`: one table for each work, named by first author and year, for example `[brent1973]`.
  Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`,
  and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`.
  `checked` says where the data were checked and the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`.
  `["Type::*"]` covers the methods of a type that have no table of their own (plain accessors).
  Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`, `note`.
  A ref is `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` is the key of the
  work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published (a correlation or standard), textbook, derived (this repository derives it),
  definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into` or
  typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps the code does, the valid range and errors, and the
  derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names of the gap list at the start. A name may leave it; none may join.

## Complete

A function is complete when it is definition or derived with the definition or the full derivation in
its section; or another kind with one ref that has a locator and `read` direct or via; or same-as a
complete function. A fitted coefficient cannot be derived. A work that nobody read has `read: none` and
`locator: "missing"`.

## What `--check` finds

A public function with no entry that is not in the gap list; a complete function in the gap list; a gap
name that is not in `first-gaps.txt`; a name that does not exist in `src/`; a ref that names no work; a
missing `via` or heading; a direct or via ref with no locator; a generated file that differs from what
`--write` gives; a spec citation with `work:` that names no work or says more than the register.

## Generated

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc of each function
(only doc comments in `src/` change), a Sources line for each function in `docs/pages/functions.md`, and
one line of counts in `README.md`.
