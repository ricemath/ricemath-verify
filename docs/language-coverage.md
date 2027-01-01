# Language coverage

Each language folder of this library has the same functions as the C header. When a language does not have a
function, this page gives the reason, or the function is in the list `tools/language_gaps/LANGUAGE.txt` until it is
written. A check in the gate reads the C header and compares its names with each language folder. It also
compares the names of the header with the names that the compiled C library exports.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

A language with no gaps has no file. Each file lists sorted function names. The checker writes only
changed lists and never adds a gap to an existing folder.

| language | function | reason |
| --- | --- | --- |
| wasm | error_bin_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | error_quantile_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | histogram_total_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | list_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | merge_histograms_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | parse_expect_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | parse_table_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| wasm | read_file_f32 | the shared number-form list marks no real-number form for this text, count or record operation |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
