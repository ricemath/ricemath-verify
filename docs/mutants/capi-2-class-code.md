Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:267`, `class_code` | Delete match arm `Class::PosNormal` | The removed arm returns `7`, and the wildcard arm returns `RM_VERIFY_UNKNOWN_ERROR`, whose value is also `7`, so every input retains the same result. |

The class tag and error kind occupy separate outputs: tag `7` is a successful
positive-normal classification, not an error return. Both exported class functions
return success and clear caller-owned details for this class. No test can distinguish
the listed deletion from the original code.

`capi/tests/mutants_2_class_code.rs` checks all nine class tags against core
`class` results in both precisions, including signed zeros, the smallest and
largest subnormals, minimum normal values, maximum finite values, and infinities.
It also checks exact success codes, kind names, cleared details, and null-output
parameter positions. These tests protect the observable contract; they do not
claim to kill the equivalent deletion.

| Timeout location | Mutation | Termination assessment |
| --- | --- | --- |
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The original index decreases to the UTF-8 boundary at zero, but division by one leaves a non-boundary index unchanged and the mutated loop has no iteration limit. |

For example, `copy_text::<2>("é")` starts with `len = 1`, inside a UTF-8
character, so the mutation loops forever. The existing unit test
`tests::copy_text_exact_capacity_and_utf8_boundaries` already covers this case.
The mutation runner's timeout limits the test process, not the loop itself.
Production code is unchanged.

Both full runs with cargo-mutants 27.1.0 tested 92 mutants: 72 caught,
18 unviable, one missed (the equivalent deletion above), and one timeout
(the division mutation above). Each run used
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-verify-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-2`
and returned exit status 3 because of those two documented outcomes.
