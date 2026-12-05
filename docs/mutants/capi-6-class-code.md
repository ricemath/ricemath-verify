Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:267`, `class_code` | Delete the `Class::PosNormal` match arm | The deleted arm returns `7`, and the wildcard returns `RM_VERIFY_UNKNOWN_ERROR`, whose value is also `7`, so every input retains the same output. |

Given the lower and upper mantissa bounds of every finite positive normal exponent,
when both exported classification functions run, then the class tag agrees with the
core `Class::PosNormal`, the return code and kind are zero, the kind name is `ok`,
and every supplied detail field is cleared (including positive-zero float bits).
The tests are `positive_normal_exponents_f64` and `positive_normal_exponents_f32`
in `capi/tests/mutants_6_class_code.rs`. They exercise 4,092 double-precision inputs
and 508 single-precision inputs. They cannot distinguish the equivalent deletion.

Timeout analysis: `capi/src/lib.rs:119`, `copy_text`, replacing `len -= 1` with
`len /= 1` removes progress whenever truncation splits a UTF-8 character.
For example, `copy_text::<2>("é")` starts at byte index 1, which is not a character
boundary, and division by one leaves that index unchanged forever. There is no
iteration cap or other exit in that loop. The original decrement reaches a boundary
in at most three iterations for UTF-8. The existing unit test
`copy_text_exact_capacity_and_utf8_boundaries` covers this case. Production code
is unchanged.

The initial cargo-mutants 27.1.0 sweep tested 92 mutants: 72 caught, 18 unviable,
one missed (the equivalent deletion above), and one timeout (the loop above).
The final sweep after adding the tests produced the same counts and locations.
Both sweeps exited 3 because the equivalent survivor and known timeout remain.
