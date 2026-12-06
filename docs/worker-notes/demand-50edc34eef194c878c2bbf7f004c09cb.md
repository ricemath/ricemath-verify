Continue the existing Perl FFI implementation and resolve the retained review failures.
Read the repository plan and provenance before inspecting the named Perl and C API files.
Reproduce focused tests and lint, fix only the authorized Perl files, then run the declared gate.
Record verification results and any environment limitations; leave git writes to the launcher.
Focused prove exposed a Test2 call-name collision and unsupported int32 FFI type; renamed the test helper and used Platypus sint32, then reran.
