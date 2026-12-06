Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete `Class::PosNormal => 7` | The fallback arm returns `RM_VERIFY_UNKNOWN_ERROR`, defined as 7, so removing the explicit positive-normal arm leaves the class tag, success return code and error detail unchanged for every input. |

The tests `positive_normals_f64` and `positive_normals_f32` in
`capi/tests/mutants_8_class_code.rs` compare the core classification with the C
output at the smallest positive normal, 1 and the largest finite value, and check
the adjacent subnormal. They check detail clearing, optional null detail and the
exact code, kind, name and detail for a null output. The equivalent deletion
cannot make these tests fail. The class tag 7 is an output value; it is separate
from the operation's return code, which is zero on successful classification.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | Division by one leaves `len` unchanged, so the mutated loop has no limit and cannot terminate when `len` is inside a UTF-8 character. |

The original loop decreases `len` to a character boundary, with zero always a
boundary, so it executes at most its initial `len` times. For example,
`copy_text::<2>("é")` starts at byte 1; the changed loop stays at byte 1 forever.
The existing unit test `tests::copy_text_exact_capacity_and_utf8_boundaries`
exercises that input. An external mutation-test timeout stops the test process,
not the loop. Production code is unchanged.

## Validation

Both complete cargo-mutants 27.1.0 runs tested 92 mutants each: 72 caught,
18 unviable, one missed (the equivalent deletion above) and one timeout
(the unbounded text-copy mutation above). Both exited 3 for these findings.
Both new tests passed in 0.00 seconds, and the workspace tests and focused
clippy checks passed.

`tools/gate.sh` exited 0 with final line `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/task-cache"` for a writable cache in the sandbox.
No production source, existing test, fixture, dependency or gate configuration
was changed.
