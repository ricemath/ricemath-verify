Status: draft for the owner. Not posted.

Nothing in this file was posted, sent or submitted. No account was made, and no issue, discussion or pull request was opened. Only the owner posts.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists. The install line has the placeholder `FULL_COMMIT_HASH`; replace it with `TAG-OR-COMMIT` (a tag that `git tag -l` shows, or a full commit that exists).
- The rules of the venue were read again on the day of the post.
- The Blood version of the text is still the tested one (Blood 0.0.25).

## Venues

Read in this run: the compiler `blood 0.0.25 (store vintage #e480e909)` and the repository, on 2027-01-01. Web pages could not be read in this run, so no venue rule and no venue link below is read from a live page.

For each venue the fields are: name, link, what it is, who may post, posting rules, whether an account is needed, the form it asks for, and the date the page was read.

### Blood project README

- **Link:** https://github.com/anomalyco/blood (not read in this run)
- **What it is:** the project page of Blood, named in the task as the start point.
- **Who may post:** not read in this run.
- **Posting rules:** not read in this run.
- **Account needed:** not read in this run.
- **Form asked for (length, title, tags):** not read in this run.
- **Date read:** not read in this run.

### Blood contribution rules

- **Link:** not read in this run (the page is named in the task as a place to look; its address is not given here).
- **What it is:** the rules for contributions to the Blood project.
- **Who may post:** not read in this run.
- **Posting rules:** not read in this run.
- **Account needed:** not read in this run.
- **Form asked for:** not read in this run.
- **Date read:** not read in this run.

### Blood discussions, list of packages, chat or forum

- **Link:** not read in this run.
- **What it is:** places named by the Blood project pages, if any.
- **Who may post:** not read in this run.
- **Posting rules:** not read in this run.
- **Account needed:** not read in this run.
- **Form asked for:** not read in this run.
- **Date read:** not read in this run.

### `blood guide packages` (read in this run)

- **Link:** none. This is the output of the compiler, not a web page.
- **What it is:** the guide of the compiler for packages. It states how a package is added: `.Git { url, tag | branch | rev, path? }`. It names no place for announcements.
- **Who may post:** not stated by this guide.
- **Posting rules:** none stated by this guide.
- **Account needed:** none stated by this guide.
- **Form asked for:** none stated by this guide.
- **Date read:** 2027-01-01.

### General programming-language news

No place for general news of programming languages is named in this file. The task adds one only when a page of the Blood project names it, and no such page was read in this run.

## Short text

ricemath-verify for Blood measures how far your computed numbers are from the right ones, in ULPs, absolute and relative errors. It is native Blood with no C code. 111 functions are ported. Tested with Blood 0.0.25. Blood is pre-alpha.

## One-paragraph text

ricemath-verify for Blood measures how far your computed numbers are from the right numbers. It gives errors in ULPs, absolute errors and relative errors, checks tolerances, sorts errors into histograms, and writes reports. The package is native Blood with `caps: []` and no C code. Each ported function gives the same bits as the Rust library in the tests of the repository. 111 functions are ported; 22 functions of the Rust library are not, and they are named in the README. The package is tested with Blood 0.0.25. Blood is pre-alpha, and this package is young. The licence is MIT or Apache 2.0, at your option. To add it, run `blood pkg add https://github.com/ricemath/ricemath-verify.git --rev FULL_COMMIT_HASH --path blood/verify`, then run `blood pkg lock`. Report a fault of the library in the repository at https://github.com/ricemath/ricemath-verify; compiler faults are listed in `blood/COMPILER-BUGS.md`.

## Long text

Title: ricemath-verify for Blood: measure how far a computed number is from the right one

ricemath-verify is a library that measures how far your computed numbers are from the right numbers. It gives errors in ULPs, absolute errors and relative errors. It checks tolerances, sorts errors into histograms, and writes reports.

The package is written in Blood only. It is a native Blood package with an empty `caps` list, so it needs no access rights. It has no C code and calls no C library and no Rust library.

Each ported function gives the same bits as the Rust library. The tests of the repository check this: the gate prints the Rust results to a table, replays them in Blood, and compares the two outputs bit for bit.

The package has 111 public functions in Blood. Twenty-two functions of the Rust library are not in Blood. The reasons are in the README. One reads a file, which the Blood library does not do; the others are forms of numbers that need shared number types, which do not exist as a Blood package yet.

The package is tested with Blood 0.0.25. Blood is pre-alpha. It changes often and is not for production use. This package is young.

The licence is MIT or Apache 2.0, at your option.

To add the package, run this line, and then `blood pkg lock`:

blood pkg add https://github.com/ricemath/ricemath-verify.git --rev FULL_COMMIT_HASH --path blood/verify

Replace FULL_COMMIT_HASH with the commit or tag of the release before you post.

To report a fault in the library, use the repository at https://github.com/ricemath/ricemath-verify. Faults of the Blood compiler that this port works around are listed in `blood/COMPILER-BUGS.md`.

## Proof of each statement

Each line names the file of the repository at the head that proves the statement.

- Blood is pre-alpha; the package is tested with Blood 0.0.25: `blood/README.md` line 5 and line 23.
- Library does what the README says (ULPs, absolute and relative errors, tolerances, histograms, reports): `blood/README.md` line 8.
- Native Blood, no C library and no Rust library: `blood/README.md` line 9; `tools/blood_gate.mjs` rejects foreign source and libraries in the native package.
- `caps: []`: `blood/verify/package.blood` line 1; `blood/README.md` line 22.
- Version 0.1.2 of the package: `blood/verify/package.blood` line 1 (from `Cargo.toml`).
- Same bits as the Rust library: `tools/gate.d/65-blood.sh` lines 9 and 18 (`cmp` of two table runs; `blood/check/replay-tests.mjs` replays the table).
- 111 public functions in Blood: counted with `grep -h "^pub fn" blood/verify/*.blood` excluding the test files; the same count appears in `blood/PERFORMANCE.md` under Coverage.
- 22 functions not in this language: the line `Not in this language:` in `blood/README.md` line 370 (22 names, counted by the comma-separated list).
- Tested with Blood 0.0.25: `blood/workspace.blood` line 1 (`toolchain: "0.0.25"`); `tools/gate.d/65-blood.sh` runs `blood check` and `blood test`.
- Pre-alpha note: `blood/README.md` line 5.
- Licence MIT or Apache 2.0: `blood/README.md` line 390.
- Install line: `blood/README.md` line 17 (the line is copied without change except the placeholder).
- `blood pkg lock` after the add: `blood/README.md` line 22.
- Report a fault in the repository: `blood/README.md` line 9 and the repository URL at line 17; the issue page is not read in this run.
- Compiler faults listed in `blood/COMPILER-BUGS.md`: `blood/README.md` (section Known faults of the compiler); `tools/blood_gate.mjs` checks that file.
- Not stated in any text: no speed number. `blood/PERFORMANCE.md` has per-function times that differ between computers; no text uses them.
- No tag or release is named: `git tag -l` shows `c-v0.1.2`, `go/v0.1.2`, `py-v0.1.1`, `py-v0.1.2`, `v0.1.0`, `v0.1.1`. None of them is a Blood tag. The install line uses the placeholder `FULL_COMMIT_HASH`.
