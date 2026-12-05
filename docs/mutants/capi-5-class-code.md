Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete `Class::PosNormal => 7` | The deleted arm returns 7 and the wildcard arm returns `RM_VERIFY_UNKNOWN_ERROR`, whose value is also 7, so every input still produces the same result. |

`capi/tests/mutants_5_class_code.rs` checks every class tag through both
`rm_verify_class` and `rm_verify_class_f32`, comparing the corresponding class
with the core result. It covers the largest subnormal, smallest normal and
largest finite values of each sign, exact success codes, kind names, cleared
details, optional detail pointers and null output faults. The equivalent
mutation must continue to pass; no test can distinguish its output.

## Timeout review

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The original loop decreases `len` until a UTF-8 boundary (at latest zero); the mutation leaves a non-boundary `len` unchanged and has no iteration limit, so it can run forever. |

For example, the existing unit test
`tests::copy_text_exact_capacity_and_utf8_boundaries` calls
`copy_text::<2>("é")`: `len` starts at 1, inside the two-byte character.
Division by 1 never reaches a boundary. Production code is unchanged.

## Validation

Both full sweeps used cargo-mutants 27.1.0 with
`CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-verify-capi -f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-5`.
Two jobs follow the repository CPU limit. Each sweep tested 92 mutants:
72 caught, 18 unviable, the one equivalent deletion above missed, and the
one `copy_text` timeout above. Both sweeps exited 3 for those findings.
The three new tests passed in 0.00 seconds, and workspace tests passed.

The full gate exited 0 with final line `GATE GREEN`, using writable caches:
`XDG_CACHE_HOME="$PWD/target/cache" GOLANGCI_LINT_CACHE="$PWD/target/cache/golangci-lint" nice -n 10 tools/gate.sh`.
The default Staticcheck cache is read-only in this environment.
