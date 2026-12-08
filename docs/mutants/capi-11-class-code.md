Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete `Class::PosNormal => 7` | The fallback arm returns `RM_VERIFY_UNKNOWN_ERROR`, which `capi/src/lib.rs:27` defines as 7, so a positive normal still gets tag 7 and no output changes. |

No test can tell this mutant from the real code, because both versions return
7 for every input. `capi/tests/mutants_11_class_code.rs` pins the fact that
makes them equal and checks every tag:

- `fallback_code_is_the_positive_normal_tag` checks that
  `RM_VERIFY_UNKNOWN_ERROR` is 7, that its kind is 7 and that its kind name is
  `unknown_error`. If the constant changes, this test fails, and the arm
  deletion becomes a mutant that tests catch.
- `all_class_tags_f64` and `all_class_tags_f32` classify one value of each of
  the nine classes through `rm_verify_class` and `rm_verify_class_f32`. They
  compare each value with the core `ricemath_verify::class`, the exact tag 0
  to 8, the return code 0 and a detail that is all zero.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The mutated loop has no limit when truncation stops inside a UTF-8 character, because dividing by one never changes `len`. |

The real loop makes `len` smaller until it reaches a character boundary. It
runs at most `len` times, because index zero is always a boundary. Only the
mutated line can make the loop run with no limit; the existing unit test of
`copy_text` (multi-byte text at buffer sizes 1 to 4) reaches that state, so
the mutant is detected as a timeout. This row does not change production code.

## Validation

This session could not run `cargo mutants`, because the command needed an
approval that the session did not have. As step 1 of the task allows, the
mutant was made by hand: with the `Class::PosNormal => 7` line deleted from
`capi/src/lib.rs`, every test of `ricemath-verify-capi` passed, including the
three new tests. The file was then restored from git. The new tests run in
0.00 seconds. `tools/gate.sh` ends with `GATE GREEN`.
