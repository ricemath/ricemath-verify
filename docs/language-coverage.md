# Language coverage

Each language folder of this library has the same functions as the C header. When a language does not have a
function, this page gives the reason, or the function is in the list `tools/language_gaps.txt` until it is
written. A check in the gate reads the C header and compares its names with each language folder. It also
compares the names of the header with the names that the compiled C library exports.

| language | function | reason |
| --- | --- | --- |
