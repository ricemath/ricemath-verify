Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:267`, `class_code` | Delete match arm `Class::PosNormal` | The explicit arm returns `7` and the wildcard returns `RM_VERIFY_UNKNOWN_ERROR`, also `7`, so deleting the arm preserves the result for every input. |

The class tag is separate from the return code: tag `7` accompanies success
code `0`, kind `0`, name `ok`, and cleared details. No test can distinguish
this deletion from the original implementation. No production defect was found.

`capi/tests/mutants_4_class_code.rs` protects that observable contract for both
precisions with supplied and null detail pointers. Each test compares the core
class with `Class::PosNormal` at the minimum normal value, maximum finite value,
one, and the adjacent values on either side of one. It checks both output tags,
return codes, error kinds, the terminated success name, and every cleared detail
field, including the floating-point zero bits.

| Timeout location | Mutation | Termination assessment |
| --- | --- | --- |
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | Division by one leaves a non-boundary index unchanged, and the mutated loop has no iteration limit. |

For example, `copy_text::<2>("é")` starts at byte index `1`, inside the UTF-8
character, so the mutated loop never terminates. The original loop decreases
the index and stops at zero at the latest. The existing unit test
`tests::copy_text_exact_capacity_and_utf8_boundaries` exercises this input.
The mutation runner's timeout bounds the test process, not the loop.
Production code is unchanged.

The initial full run with cargo-mutants 27.1.0 tested 92 mutants: 72 caught,
18 unviable, one missed (the equivalent deletion above), and one timeout
(the division mutation above), returning exit status 3. The command was
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-verify-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-4`.

The repeat full run with the new tests used the same command and returned
the same counts and exit status, with no additional missed or timeout mutants.
Both new tests passed in 0.00 seconds, and `cargo test --offline --locked -j 2
--workspace` passed. The project gate exited zero with final line `GATE GREEN`
when run as `XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh`;
the cache override keeps staticcheck writes inside the writable checkout.
