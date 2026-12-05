Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:267`, `class_code` | Delete match arm `Class::PosNormal` | The explicit arm returns `7` and the wildcard returns `RM_VERIFY_UNKNOWN_ERROR`, also `7`, so deleting the arm preserves the result for every input. |

The class tag is an output distinct from the return code: positive-normal tag `7`
still accompanies status `0`, kind `0`, name `ok`, and cleared error details.
No test can distinguish the listed deletion from the original implementation.
`capi/tests/mutants_3_class_code.rs` checks both significand endpoints for every
normal exponent in both precisions against the core `class` result, including
the minimum normal and maximum finite values. It checks the C tag, exact return
code, kind, terminated name, every detail field, and the zero bits of numeric
values. These tests protect the observable contract, not kill the equivalent mutant.

| Timeout location | Mutation | Termination assessment |
| --- | --- | --- |
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The original loop decreases the index toward a UTF-8 boundary, but division by one leaves a non-boundary index unchanged and the mutated loop has no iteration limit. |

For `copy_text::<2>("é")`, the initial index is `1`, inside the character;
`len /= 1` never changes it, so the loop cannot terminate. The existing unit
test `tests::copy_text_exact_capacity_and_utf8_boundaries` covers this input.
The mutation runner's process timeout does not bound the loop itself.
Production code is unchanged; the real loop terminates at zero at the latest.

The initial full run used cargo-mutants 27.1.0 and tested 92 mutants: 72 caught,
18 unviable, one missed (the equivalent deletion above), and one timeout
(the division mutation above), returning exit status 3. The command was
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-verify-capi -f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-3`;
two workers follow the repository CPU limit.

The repeat full run with the new tests used the same command and again tested
92 mutants: 72 caught, 18 unviable, one equivalent missed and one timeout,
returning exit status 3. No additional MISSED or TIMEOUT mutation was reported.

Validation: both new tests passed in 0.00s, workspace tests passed, and
`nice -n 10 env XDG_CACHE_HOME="$PWD/target/gate-cache" tools/gate.sh`
exited 0 with final line `GATE GREEN`. The cache override avoids a read-only
external staticcheck cache; no gate configuration was changed.
