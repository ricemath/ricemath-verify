Previously not caught: 1; killed by this row: 0; equivalent: 1.

# C library mutants: `class_code` (row 12)

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete match arm `Class::PosNormal => 7` | The fallback arm `_ => RM_VERIFY_UNKNOWN_ERROR` returns the constant that `capi/src/lib.rs:27` defines as 7, so a positive normal value still gets tag 7. |

No test can tell this mutant from the real code, because both versions return
7 for every input. `capi/tests/mutants_12_class_code.rs` pins the fact that
makes them equal and checks the tag at the bounds of the range:

- `fallback_constant_equals_positive_normal_tag` checks that
  `RM_VERIFY_UNKNOWN_ERROR` is 7, that its kind (`code & 255`) and
  `rm_verify_error_kind` are 7, and that `rm_verify_error_kind_name` gives
  `unknown_error`. If the constant changes, this test fails and the arm
  deletion becomes a mutant that the tests catch.
- `positive_normal_bounds_f64` and `positive_normal_bounds_f32` classify
  `MIN_POSITIVE`, the next value up, 1.0, the value below `MAX` and `MAX`
  through `rm_verify_class` and `rm_verify_class_f32`. Each test compares the
  value with the core `ricemath_verify::class` and checks the return code 0, the
  tag 7 and a detail that is all zero. They also check that the value just
  below `MIN_POSITIVE` gets tag 6 and that infinity gets tag 8, with a null
  detail pointer.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:119`, `copy_text` | Replace `len -= 1` with `len /= 1` | The mutated loop has no limit when truncation stops inside a UTF-8 character, because dividing by one never changes `len`. |

The real loop makes `len` smaller until it reaches a character boundary. It
runs at most `len` times, because index zero is always a character boundary.
Only the mutated line can make the loop run with no limit. The existing unit
test of `copy_text` in `capi/src/lib.rs` reaches that state, so cargo-mutants
reports the mutant as a timeout, which means that the tests detect it. This
row does not change production code.

## Validation

This session could not run `cargo mutants`, because the command needed an
approval that the session did not have. As step 1 of the task allows, the
mutant was made by hand. With the `Class::PosNormal => 7` line deleted from
`capi/src/lib.rs`, every test of `ricemath-verify-capi` passed, including the
three new tests. The file was then restored from git. The new tests run in
0.00 seconds.
