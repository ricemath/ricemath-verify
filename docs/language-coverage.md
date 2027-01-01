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
| wasm | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| go | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| ada | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| r | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| java | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| csharp | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| fortran | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| cobol | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| perl | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| matlab | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| excel | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
| excel-xll | *_batch | This binding exposes scalar and whole-array metrics; caller-owned table batch buffers are exposed through C and Python. |
