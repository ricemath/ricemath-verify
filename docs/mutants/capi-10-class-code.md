Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete `Class::PosNormal => 7` | The fallback arm returns `RM_VERIFY_UNKNOWN_ERROR`, which `capi/src/lib.rs:27` defines as 7, so a positive normal still gets tag 7 and no output changes. |

No test can tell this mutant apart from the real code, because both versions
return 7 for every input. `capi/tests/mutants_10_class_code.rs` pins the fact
that makes the two versions equal:

- `fallback_code_equals_positive_normal_tag` checks that `RM_VERIFY_UNKNOWN_ERROR`
  is 7, that its kind is 7 and that its kind name is `unknown_error`. If the
  constant changes, this test fails, and the arm deletion then becomes a
  mutant that tests can catch.
- `normal_signs_f64` and `normal_signs_f32` classify positive and negative
  normals (smallest normal, 0.5, 3.0 and the largest finite value) through
  `rm_verify_class` and `rm_verify_class_f32`. They compare each result with
  the core `ricemath_verify::class`, the exact tag (7 or 2), the success code 0
  and a detail that is all zero.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The mutated loop has no limit when truncation stops inside a UTF-8 character, because dividing by one never changes `len`. |

The real loop makes `len` smaller until it reaches a character boundary. It
runs at most `len` times, because index zero is always a boundary. Only the
mutated line can make the loop run with no limit. This row does not change the
production code.

## Validation

This session could not run `cargo mutants`, because the command needed an
approval that the session did not have. As step 1 of the task allows, the
mutant was made by hand instead. With the `Class::PosNormal => 7` line deleted
from `capi/src/lib.rs`, every test of `ricemath-verify-capi` passed, including
the three new tests. The file was then restored from git. The new tests run in
0.00 seconds.
