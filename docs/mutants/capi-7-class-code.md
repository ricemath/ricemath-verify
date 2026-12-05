Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete `Class::PosNormal => 7` | Removing this arm sends `Class::PosNormal` to `_ => RM_VERIFY_UNKNOWN_ERROR`, whose constant value is also 7, so the class output, return code and detail are unchanged. |

The classification tests in `capi/tests/mutants_7_class_code.rs` compare the core
class with the documented numeric C tag independently of `class_code`, for both
precisions and all nine classes, including both sides of the normal/subnormal
boundary and the largest finite values. They also check success codes and clearing
of every detail field. The packed-kind test checks all eight error kinds and their
exact names with and without parameter-position bits. These checks cannot kill
the equivalent deletion above.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The changed loop has no iteration limit and leaves `len` unchanged, so it never stops when truncation lands inside a UTF-8 character. |

The original loop decrements `len` until a UTF-8 boundary, at most the initial
length in iterations, because zero is always a boundary. For example,
`copy_text::<2>("é")` starts at byte 1 and the mutation keeps it there forever.
The existing unit test `tests::copy_text_exact_capacity_and_utf8_boundaries`
already exercises this input. The mutation runner's process timeout bounds the
mutant test run; it does not give the changed loop an internal limit. No production
code is changed by this row.

## Validation

Both full runs with cargo-mutants 27.1.0 tested 92 mutants each: 72 caught,
18 unviable, one missed (the equivalent deletion in the table) and one timeout
(the text-copy mutation above). The second run included the new tests. Both
runs exited 3 for these findings.

All three new tests pass in 0.00 seconds. The full workspace tests pass, and
`tools/gate.sh` exits 0 with final line `GATE GREEN` when run with
`XDG_CACHE_HOME="$PWD/target/task-cache"`; the override gives staticcheck a writable
cache in the sandbox. No gate or repository configuration was changed.
