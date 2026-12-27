//! A reader for the tab-separated fixture files of the ricemath crates: header lines, the
//! column line and the records, with no allocation; a file reader with the feature `std`.
//!
//! The tests are in `tests/table.rs`, and the specification is in `spec/table.yaml`.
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

use crate::error::Error;

/// A fully checked table borrowing its UTF-8 input; see [`parse_table`] for format rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table<'a> {
    text: &'a str,
    columns: &'a str,
    column_line: usize,
    width: usize,
    count: usize,
}

/// A borrowing iterator over validated records, skipping header and comment lines.
#[derive(Clone, Debug)]
pub struct Records<'a> {
    lines: core::iter::Enumerate<core::str::SplitTerminator<'a, char>>,
}

/// A record borrowing its fields, with its physical line number (the first line is 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record<'a> {
    line: usize,
    text: &'a str,
}

fn strip_cr(line: &str) -> &str {
    line.strip_suffix('\r').unwrap_or(line)
}

/// Checks every line of any UTF-8 text before returning a borrowing table.
/// Use it to check and open a tab-separated table of cases.
///
/// Lines split at `\n`, with one trailing `\r` removed. Initial `#` lines form the
/// header; the next line names nonempty, unique tab-separated columns. Later `#` lines
/// are comments. Other lines must be nonempty records with exactly that many fields;
/// individual fields may be empty. A final newline does not create an extra record.
///
/// # How it fits
///
/// Then read columns with [`Table::column`] and rows with [`Table::records`]. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
///
/// # Errors
///
/// [`Error::Format`] at the first bad line, or one past the last line if columns are absent.
///
/// # Examples
///
/// ```
/// let table = ricemath_verify::table::parse_table("name\tvalue\ncase\t7\n")?;
/// assert_eq!(table.column("value"), Some(1));
/// assert_eq!(table.records().next().and_then(|r| r.field(1)), Some("7"));
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/table.md#parse_table`.
/// - Source: none; the method section states the definition.
pub fn parse_table(text: &str) -> Result<Table<'_>, Error> {
    let mut lines = text.split_terminator('\n').enumerate();
    let mut column_line = 0;
    let columns = loop {
        let Some((index, raw)) = lines.next() else {
            return Err(Error::Format {
                line: column_line + 1,
                reason: "missing column line",
            });
        };
        column_line = index + 1;
        let line = strip_cr(raw);
        if !line.starts_with('#') {
            break line;
        }
    };
    let mut width = 0;
    for (index, name) in columns.split('\t').enumerate() {
        if name.is_empty() || columns.split('\t').take(index).any(|prior| prior == name) {
            return Err(Error::Format {
                line: column_line,
                reason: "empty or repeated column name",
            });
        }
        width += 1;
    }
    let mut count = 0;
    for (index, raw) in lines {
        let line = strip_cr(raw);
        if line.starts_with('#') {
            continue;
        }
        if line.is_empty() || line.split('\t').count() != width {
            return Err(Error::Format {
                line: index + 1,
                reason: "empty record or wrong field count",
            });
        }
        count += 1;
    }
    Ok(Table {
        text,
        columns,
        column_line,
        width,
        count,
    })
}

impl<'a> Table<'a> {
    /// Counts `#` header lines before the columns; accepts any validated table.
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.header_lines(), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn header_lines(&self) -> usize {
        self.column_line - 1
    }

    /// Borrows the initial `#` lines, removing one trailing `\r` from each.
    /// Use it to read the comment lines at the top of a table.
    ///
    /// # How it fits
    ///
    /// It reads from the table that [`parse_table`] checked. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.header().next(), Some("# note"));
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    pub fn header(&self) -> impl Iterator<Item = &'a str> {
        self.text
            .split_terminator('\n')
            .take(self.header_lines())
            .map(strip_cr)
    }

    /// Counts tab-separated column names in this validated table.
    /// Use it to learn how many columns a table has.
    ///
    /// # How it fits
    ///
    /// Names come from [`Table::column_name`]. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.column_count(), 2);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn column_count(&self) -> usize {
        self.width
    }

    /// Finds the exact column name; any unmatched name returns `None`.
    /// Use it to turn a column name into its index.
    ///
    /// # How it fits
    ///
    /// The index feeds [`Record::field`]; [`Record::get`] does both steps. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.column("value"), Some(1));
    /// assert_eq!(table.column("none"), None);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns.split('\t').position(|column| column == name)
    }

    /// Borrows the column name at a zero-based index, or `None` beyond the columns.
    /// Use it to turn a column index back into its name.
    ///
    /// # How it fits
    ///
    /// It is the reverse of [`Table::column`]. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.column_name(1), Some("value"));
    /// assert_eq!(table.column_name(2), None);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn column_name(&self, index: usize) -> Option<&'a str> {
        self.columns.split('\t').nth(index)
    }

    /// Counts validated records, excluding all `#` comments.
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.record_count(), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn record_count(&self) -> usize {
        self.count
    }

    /// Iterates all records without allocation or errors; input was checked by parsing.
    /// Use it to walk over every row of a table.
    ///
    /// # How it fits
    ///
    /// Each row is read with [`Record::field`] or [`Record::get`]. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.records().count(), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#table-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn records(&self) -> Records<'a> {
        let mut lines = self.text.split_terminator('\n').enumerate();
        lines.nth(self.column_line - 1);
        Records { lines }
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Record<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        for (index, raw) in self.lines.by_ref() {
            let text = strip_cr(raw);
            if !text.starts_with('#') {
                return Some(Record {
                    line: index + 1,
                    text,
                });
            }
        }
        None
    }
}

impl<'a> Record<'a> {
    /// Returns the physical line number, starting at 1 and counting comments.
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.records().next().map(|r| r.line()), Some(3));
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#record-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// Borrows a tab-separated field (possibly empty); out-of-range indices give `None`.
    /// Use it to read one field of a row by index.
    ///
    /// # How it fits
    ///
    /// Find the index with [`Table::column`]. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.records().next().and_then(|r| r.field(0)), Some("case"));
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#record-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn field(&self, index: usize) -> Option<&'a str> {
        self.text.split('\t').nth(index)
    }

    /// Looks up a column in `table` and borrows that field; missing names give `None`.
    /// Use it to read one field of a row by column name.
    ///
    /// # How it fits
    ///
    /// It combines [`Table::column`] and [`Record::field`]. See also [tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values).
    ///
    /// # Examples
    ///
    /// ```
    /// let table = ricemath_verify::table::parse_table("# note\nname\tvalue\ncase\t7\n")?;
    /// assert_eq!(table.records().next().and_then(|r| r.get(&table, "value")), Some("7"));
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/table.md#record-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn get(&self, table: &Table<'a>, name: &str) -> Option<&'a str> {
        self.field(table.column(name)?)
    }
}

/// Reads the whole file at any path into a UTF-8 `String`, without parsing its table.
/// Use it to load a file before parsing it.
///
/// # How it fits
///
/// Pass the text to [`parse_table`]. See also [computer file](https://en.wikipedia.org/wiki/Computer_file).
///
/// # Errors
///
/// [`Error::Io`] with reason `"the file is not UTF-8"` for invalid UTF-8; otherwise
/// `"the file could not be read"` when reading fails, including missing files and folders.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "std")]
/// # {
/// use ricemath_verify::table::read_file;
/// assert!(read_file(std::path::Path::new("no/such/file.tsv")).is_err());
/// # }
/// ```
///
/// # References
///
/// - Method: `docs/methods/table.md#read_file`.
/// - Source: none; the method section states the definition.
#[cfg(feature = "std")]
pub fn read_file(path: &std::path::Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|error| Error::Io {
        reason: if error.kind() == std::io::ErrorKind::InvalidData {
            "the file is not UTF-8"
        } else {
            "the file could not be read"
        },
    })
}
