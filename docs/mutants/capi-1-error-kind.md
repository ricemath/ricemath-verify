Previously uncaught mutants: 12; killed by this row: 11; equivalent: 1.

The twelve entries below use the original locations from the work packet;
function names identify the same code after test additions.

The previously recorded full sweeps used cargo-mutants 27.1.0 with the packet's
command, offline builds, and two Cargo build jobs. Before these tests, the 82 mutations produced
12 missed, 55 caught, 14 unviable, and one timeout. With these tests, the same
82 mutations produced one missed, 66 caught, 14 unviable, and one timeout.
The only remaining missed mutation is the equivalent `PosNormal` deletion.

| Location in `capi/src/lib.rs` | Mutation | Result and checkable reason |
|---|---|---|
| `error_code`, line 94 | Replace result with `-1` | Killed by `error_code_preserves_kinds_positions_and_aliases`, which requires 257 for an invalid first parameter. |
| `error_code`, line 94 | Replace result with `0` | Killed by `error_code_preserves_kinds_positions_and_aliases`, which requires 2 for a core `NoValue` error. |
| `error_code`, line 94 | Replace result with `1` | Killed by `error_code_preserves_kinds_positions_and_aliases`, which requires 513 for an invalid second parameter alias. |
| `class_code`, line 256 | Delete `Class::PosNormal` arm | Equivalent because the deleted arm returns 7 and the fallback returns `RM_VERIFY_UNKNOWN_ERROR`, also 7. |
| `rm_verify_error_kind_name`, line 483 | Delete `RM_VERIFY_OK` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `ok` rather than the fallback `unknown`. |
| `rm_verify_error_kind_name`, line 484 | Delete `RM_VERIFY_INVALID_INPUT` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `invalid_input` rather than `unknown`. |
| `rm_verify_error_kind_name`, line 485 | Delete `RM_VERIFY_NO_VALUE` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `no_value` rather than `unknown`. |
| `rm_verify_error_kind_name`, line 486 | Delete `RM_VERIFY_FORMAT` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `format` rather than `unknown`. |
| `rm_verify_error_kind_name`, line 487 | Delete `RM_VERIFY_IO` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `io` rather than `unknown`. |
| `rm_verify_error_kind_name`, line 488 | Delete `RM_VERIFY_NULL_POINTER` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `null_pointer` rather than `unknown`. |
| `rm_verify_error_kind_name`, line 489 | Delete `RM_VERIFY_PANIC` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `panic` rather than `unknown`. |
| `rm_verify_error_kind_name`, line 490 | Delete `RM_VERIFY_UNKNOWN_ERROR` arm | Killed by `every_kind_has_its_exact_exported_name`, which requires `unknown_error` rather than `unknown`. |

The integration tests are in `capi/tests/mutants_1_error_kind.rs`.
They also check packed positions, negative codes, unknown kinds, both floating
precisions at positive normal boundaries, unchanged output bits on failure,
core error text, zeroed unset detail fields, and detail clearing on success.
`exported_format_error_preserves_line_and_output` checks both table exports
against the core format error, including the line presence bit, zeroed unset
fields, terminated reason, and unchanged table output.
`exported_io_error_preserves_reason_and_output` uses a path containing a zero
byte to check the core IO reason, exact code and name, and unchanged buffer
and byte count without depending on a file's existence.
`copy_text_exact_capacity_and_utf8_boundaries` in the private test module checks
zero capacity, one-byte capacity, exact fits, truncation, and two-, three-, and
four-byte UTF-8 sequences, including the final zero byte.

## Timeout mutant

At `copy_text`, original line 119, replacing `len -= 1` with `len /= 1`
has no iteration limit: if truncation splits a UTF-8 character, `len` stays
unchanged and the loop never ends. The original code decreases `len` on every
iteration and must stop by zero, which is always a character boundary.
The existing UTF-8 detail test and the new copy boundary test exercise this
case; cargo-mutants must stop the changed code with its test timeout.
Production code is unchanged; no fault in the original implementation was found.


## Current checkout recheck

The full cargo-mutants 27.1.0 sweep on this checkout completed all 82 mutations:
63 caught, one missed, 14 unviable, and four timeouts with the automatic
20-second test limit. The only missed mutation was the equivalent `PosNormal`
arm deletion listed above. A focused sweep of `run`, `put`, and `finish` with
`--timeout 120` caught all seven selected mutations, including the three that
had timed out. These replacements introduce no loops: `put` and `finish`
have no loops, and `run` checks a finite slice before calling its closure.
The fourth timeout was the nonterminating `copy_text` mutation described above.
An earlier attempt using the default temporary directory was inconclusive
(13 caught, 69 unviable) while temporary storage was exhausted; the completed
recheck used temporary build storage under `target/`.

Validation: the seven integration tests passed in 0.00 seconds, all workspace
tests passed, and `tools/gate.sh` exited 0 with final line `GATE GREEN`.
The gate used writable temporary and cache directories under `target/`.
