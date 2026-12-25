# Methods of src/table.rs

The table format is the fixture layout of this repository and of the crates `special` and `graphinv`
(read: direct, see `spec/table.yaml`). The text is split at `\n`; one final empty piece is dropped;
a `\r` at the end of a line is removed. Lines are counted from 1.

## parse_table

What it does: checks a text and returns a `Table` that borrows it. It copies nothing.

Steps the code does:

1. Leading lines that start with `#` are header lines. The first other line is the column line. If
   there is none, the error is `Format` with line = (number of lines) + 1, reason `missing column line`.
2. The column line is split at tab. An empty name or a name that repeats an earlier one gives
   `Format` on the column line (`empty or repeated column name`). `width` is the number of names.
3. Every later line that does not start with `#` must have exactly `width` tab-separated fields and
   must not be empty; else `Format` on that line (`empty record or wrong field count`). Each such line
   adds 1 to the record count.

## Table accessors

`header_lines` is the number of lines before the column line. `header` gives those lines (without
`\r`). `column_count` is `width`. `column(name)` is the position of the first column with that
name, or `None`. `column_name(i)` is the name at `i`, or `None`. `record_count` is the count of
step 3. `records` starts after the column line and gives each line that does not start with `#`,
with its line number. No accessor can fail; a missing item is `None`.

## Record accessors

`line` returns the line number of the record. `field(i)` returns the `i`-th tab-separated field, or
`None` when `i >= width`. `get(table, name)` is `field(table.column(name)?)`, so a unknown name
gives `None`.

## read_file

What it does (feature `std`): reads a whole file with `std::fs::read_to_string`. A failure becomes
`Io` with the reason `the file is not UTF-8` for the kind `InvalidData` and `the file could not be
read` for every other kind.
