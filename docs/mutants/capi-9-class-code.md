Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete `Class::PosNormal => 7` | The fallback returns `RM_VERIFY_UNKNOWN_ERROR`, whose value is also 7, so the deletion leaves every class output and operation status unchanged. |

The equivalent mutant cannot be distinguished by a test. The exported class tag
is separate from the operation return code: a positive normal produces tag 7
with success code 0. No production correction is needed.

Given the subnormal/normal boundary and the finite/infinite boundary, when both
C classification exports run, then `normal_boundaries_f64` and
`normal_boundaries_f32` in `capi/tests/mutants_9_class_code.rs` check the core
classification, exact ABI tag, success code and clearing of every detail field.
The cases include the largest subnormal, smallest normal, its next neighbor,
one, largest finite value and infinity.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The mutant has no terminating bound when truncation lands inside a UTF-8 character, since division by one never changes `len`. |

The original loop decreases `len` until a character boundary, taking at most its
initial value in iterations because zero is always a boundary. For example,
`copy_text::<2>("é")` starts at byte 1 and reaches zero in the original; the mutant
stays at byte 1 forever. The existing unit test
`tests::copy_text_exact_capacity_and_utf8_boundaries` exercises this case.
The mutation runner's external timeout stops the test process, not the loop.
Production code is unchanged.

## Validation

With cargo-mutants 27.1.0, the first full scan tested 92 mutants: 72 caught,
18 unviable, one missed (the equivalent arm deletion above) and one timeout
(the text-copy mutation above), exiting 3. The second scan reproduced both
findings, then stopped with `Disk quota exceeded` while overwriting a temporary
mutation source; it did not complete all candidates. Both scans used `-j 2`
and `nice -n 10` to follow the repository's CPU limits.

The two new tests passed in 0.00 seconds. Focused clippy with warnings denied,
formatting, and the gate's workspace tests passed.

`XDG_CACHE_HOME="$PWD/target/task-cache" nice -n 10 tools/gate.sh` exited 0
with final line `GATE GREEN`. No production source or existing test was changed.
