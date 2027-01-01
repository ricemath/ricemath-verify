I will continue the existing batch implementation and resolve the retained C documentation and Java coverage findings.
I will read the repository plan and applicable rules, then inspect the batch tests and coverage checks.
I will change only the missing task material and run focused tests through the available test runner.
The full gate is reserved for merge tests by the session instructions.
Focused Rust batch tests (5) and the C API listing regression pass; the C page finding is already resolved. Java coverage is being reproduced before correcting its handling of deferred batch calls.
Reproduced the Java coverage failure. Replaced blanket batch coverage exceptions with explicit sorted language gaps, added pending Java page entries, and made Java coverage reject stale or undocumented gaps while retaining typed checks for implemented calls.
Java header/page coverage now passes for all 76 exports and all 7 language-parity regressions pass. The C batch test needs a compiled shared library for its Python subprocess; building that local prerequisite before rerunning. Kotlin/Swift coverage also needs pending names in its pages.
