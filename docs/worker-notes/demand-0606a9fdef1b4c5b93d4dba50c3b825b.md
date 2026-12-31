This attempt addresses the reported FURB109 finding in tools/capi_forms.py.
Read the repository guidance and preserve the existing generated C number forms.
Replace the constant iteration list with a tuple, then run focused lint and generator checks.
The full gate is reserved for the factory by the session instructions.
Replaced the constant form iteration list with a tuple; refurb and ruff now report no findings.
Final: both generator checks, lint standard checker, cargo fmt, workspace clippy, and 63 focused C library/example/fixture tests passed; full gate remains for the factory.
