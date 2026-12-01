# Compute norm errors of vectors

Compute the Euclidean (L2) norm, relative L2 error, relative maximum-norm error and largest absolute component error for `f32` or `f64` vectors; norms keep the component unit and relative errors are dimensionless.

## Compute the result

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::{l2_norm, max_abs_error, rel_l2_error, rel_max_error};

let expected = [3.0_f64, -4.0]; // metres per component
let got = [3.0_f64, -3.0]; // metres per component
let norm = l2_norm(&expected)?;
let relative_l2 = rel_l2_error(&expected, &got)?;
let relative_max = rel_max_error(&expected, &got)?;
let largest = max_abs_error(&expected, &got)?;
println!(
    "norm={norm} m; relative L2={relative_l2}; relative max={relative_max}; largest={largest:?} (m, index)"
);
assert_eq!(
    (norm, relative_l2, relative_max, largest),
    (5.0, 0.2, 0.25, (1.0, 1))
);
assert!(rel_l2_error(&[0.0_f32], &[1.0]).is_err());
assert!(l2_norm(&[f32::MAX, f32::MAX]).is_err());
Ok(())
```

## Inputs and units

| Name | Unit | Valid range; outside it |
|---|---|---|
| `x` for `l2_norm` | Component unit | Nonempty, finite entries in `[-T::MAX, T::MAX]`; otherwise `InvalidInput` naming `x`. |
| `expected`, `got` | Same component unit | Nonempty, finite, equal-length slices; otherwise `InvalidInput` naming `expected` or `got`. Relative errors also reject all-zero `expected`. |

## Handle errors

Fix empty slices, length mismatches or nonfinite components on `InvalidInput`. Use `max_abs_error` when the expected vector is all zero. `NoValue` means a difference, norm or quotient overflowed; propagate it or handle the unrepresentable result.

## Accuracy on the fixture set

The [validation report](../validation-report.json) gives `worst` below in units of `eps * |o| + tiny` (`o`: oracle result; `eps`: result type’s `EPSILON`; `tiny`: its `MIN_POSITIVE`). These are fixture measurements, not a general guarantee.

| Function | Rows per type | f64 worst | f32 worst |
|---|---|---|---|
| `l2_norm` | 26 | 8.657e-1 | 8.153e-1 |
| `rel_l2_error` | 47 | 4.755e14 | 5.285e5 |
| `rel_max_error` | 47 | 0 | 4.072e-1 |
| `max_abs_error` | 47 | 0 (exact comparison) | 0 (exact comparison) |

## Pitfalls to avoid

The scaled two-pass norm uses `m * sqrt(sum((|x_i| / m)^2))`; the final norm can still overflow. Large measured relative-L2 errors limit conclusions for edge inputs. Keep components in the same unit; interleave real and imaginary parts for complex vectors. `f32` retains its own rounding and range. Ties in `max_abs_error` return the first index. See [norm rules](../../spec/vector.yaml) and [maximum-error rules](../../spec/vector_max.yaml).

## Related tasks and functions

[Compute scalar errors](absolute-and-relative-error-of-a-computed-value.md), [check tolerance tiers](check-result-against-tolerance-tiers.md), or [measure fractional ULP error](error-in-ulps-of-an-oracle.md).
