# Excel XLL

This add-in calls the C static library from Excel worksheet functions.
See [the language page](../docs/excel-xll.md) for builds, registration, and result layouts.

`VERIFY.VERSION()`, `VERIFY.WRITE_REPR_F64(x)`, `VERIFY.PARSE_EXPECT(text)`,
`VERIFY.ERROR_BIN(bins, distance_text, present)`, and `VERIFY.X_BIN(axis, bins, x)`
expose the core version, text helpers, and standalone histogram bin calculations.
Returned text is an array of UTF-8 byte values. Distances use decimal digit text to preserve uint64 precision.
