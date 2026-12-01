//! A reader for the tab-separated fixture files of the ricemath crates: header lines, the
//! column line and the records, with no allocation; a file reader with the feature `std`.
//!
//! Status: planned. Row `FIXTURE-TABLE-READER` writes this module and its test file
//! `tests/table.rs`, and sets `status: implemented` in `spec/table.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep the signatures exactly; design point G7 of `PLAN.md`):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub struct Table<'a> { /* private: the text, the column line and its number, counts */ }
//! pub fn parse_table(text: &str) -> Result<Table<'_>, Error>
//! impl<'a> Table<'a> {
//!     pub const fn header_lines(&self) -> usize          // '#' lines before the column line
//!     pub fn header(&self) -> impl Iterator<Item = &'a str> // those lines, '\r' removed
//!     pub fn column_count(&self) -> usize
//!     pub fn column(&self, name: &str) -> Option<usize>  // index of a column name
//!     pub fn column_name(&self, index: usize) -> Option<&'a str>
//!     pub const fn record_count(&self) -> usize
//!     pub fn records(&self) -> Records<'a>
//! }
//! #[derive(Clone, Debug)]
//! pub struct Records<'a> { /* private */ }   // impl Iterator<Item = Record<'a>>
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub struct Record<'a> { /* private: line number, text */ }
//! impl<'a> Record<'a> {
//!     pub const fn line(&self) -> usize                  // 1 = the first line of the text
//!     pub fn field(&self, index: usize) -> Option<&'a str>
//!     pub fn get(&self, table: &Table<'a>, name: &str) -> Option<&'a str>
//! }
//! #[cfg(feature = "std")]
//! pub fn read_file(path: &std::path::Path) -> Result<std::string::String, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/table.yaml` | `parse_table`, `read_file` | `exact.tsv parse_table`, `exact.tsv read_file` |
//!
//! Format rules of `parse_table` (the errors are `Error::Format { line, reason }`):
//!
//! ```text
//! 1. Lines end at '\n'. A final '\n' does not start a new line. One '\r' at the end of a
//!    line is removed. The first line is line 1. The empty text has no lines.
//! 2. Header lines start with '#'. The column line is the first line that does not start
//!    with '#'; no such line: Format { line: number of lines + 1 }.
//! 3. Columns: the column line split at '\t'. An empty name or a name that is twice in the
//!    line: Format { line: the column line }.
//! 4. Every later line that starts with '#' is a comment: skip it. Every other later line
//!    is a record: an empty line, or a line with another number of fields (split at '\t')
//!    than the column line, is Format { line: that line }. A field may be empty.
//! 5. parse_table checks every line before it returns, so records() cannot fail.
//! ```
//!
//! The test closure writes the result of a value row as
//! `columns=<c>;header=<h>;records=<r>;lines=<first>,<last>;first=<f1>|<f2>|...` (the line
//! numbers of the first and the last record and the fields of the first record; `lines=-` and
//! `first=-` when there is no record).
//!
//! `read_file` (feature `std` only; it allocates the `String`): the whole file as UTF-8 text.
//! A file that cannot be read (missing, a folder) is `Error::Io { reason: "the file could
//! not be read" }`; a file that is not UTF-8 is `Error::Io { reason: "the file is not UTF-8"
//! }`. The fixture argument is a path relative to the repository root; the test closure
//! writes `bytes=<n>;lines=<number of '\n'>`. Gate the tests of `read_file` with
//! `#[cfg(feature = "std")]` (the gate also runs `cargo test --no-default-features`).
