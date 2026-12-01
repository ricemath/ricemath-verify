# Read ricemath fixture TSV files

Read a ricemath fixture file (tab-separated values, TSV, with `#` header lines and a column line) into columns and records, and parse the numeric fields into `f32` or `f64`, without allocation.

## Compute the records of a fixture text

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::{Error, parse_f64, parse_table};

let text = "# fixture\nname\tvalue\ncase_a\t0.5\ncase_b\t2\n";
let table = parse_table(text)?;
let mut total = 0.0_f64;
for record in table.records() {
    let field = record.get(&table, "value").ok_or(Error::NoValue {
        reason: "no value column",
    })?;
    total += parse_f64(field)?;
}
println!(
    "columns={} records={} total={total}",
    table.column_count(),
    table.record_count()
);
assert_eq!(
    (table.header_lines(), table.record_count(), total),
    (1, 2, 2.5)
);
assert_eq!(table.column("value"), Some(1));
assert!(matches!(
    parse_table("a\ta\n"),
    Err(Error::Format { line: 1, .. })
));
assert!(parse_f64("not a number").is_err());
Ok(())
```

## Inputs and rules

| Name | Unit | Valid range; outside it |
|---|---|---|
| `text` for `parse_table` | UTF-8 text | Lines end at `\n`; initial `#` lines are the header; the next line names nonempty, unique columns split at tab; every later line is a comment (`#`) or a record with the same number of fields. Otherwise `Format { line, reason }`. |
| `field` for `parse_f64`, `parse_f32` | Text | The grammar of core `str::parse`; otherwise `InvalidInput`. |
| `path` for `read_file` | File path | Feature `std` only; a file that cannot be read or is not UTF-8 gives `Io`. |

## Handle errors

`Format` carries the line number of the first bad line (one past the last line when the column line is missing). `Io` means the file could not be read. `InvalidInput` from `parse_f64` or `parse_f32` means the field is not a number.

## Accuracy on the fixture set

The [validation report](../validation-report.json) lists these functions with fixture rows only. The `worst` value is 0 for all of them.

| Function | Rows | Error rows |
|---|---|---|
| `parse_table` | 20 | 11 |
| `read_file` | 4 | 2 |
| `parse_f64` | 82 | 28 |
| `parse_f32` | 82 | 28 |

## Pitfalls to avoid

`parse_table` checks every line before it returns, so `records()` cannot fail. A field may be empty, but a record line may not be empty. A `Table` borrows the text, so keep the text alive. See [table rules](../../spec/table.yaml) and [field rules](../../spec/field.yaml).

## Related tasks and functions

[Write a markdown accuracy report](write-markdown-accuracy-report.md), or [compute scalar errors](absolute-and-relative-error-of-a-computed-value.md).
