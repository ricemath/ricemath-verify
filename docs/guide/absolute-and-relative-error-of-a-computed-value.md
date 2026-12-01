# Compute absolute and relative error of a computed value

Compute absolute error in the input unit and relative error as a dimensionless ratio with `abs_error` and `rel_error` for `f32` or `f64` results.

## Compute the result

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::{abs_error, rel_error};

let expected = 4.0_f64; // metres
let got = 5.0_f64; // metres
let absolute = abs_error(expected, got)?;
let relative = rel_error(expected, got)?;
println!("absolute={absolute} m; relative={relative}");
assert_eq!((absolute, relative), (1.0, 0.25));
assert!(rel_error(0.0_f32, 1.0).is_err());
assert!(abs_error(f32::MAX, -f32::MAX).is_err());
Ok(())
```

## Inputs and units

| Name | Unit | Valid range; outside it |
|---|---|---|
| `expected` | Same as `got` | Finite, from `-T::MAX` to `T::MAX`; nonfinite gives `InvalidInput`. Relative error also rejects either zero. |
| `got` | Same as `expected` | Finite, from `-T::MAX` to `T::MAX`; nonfinite gives `InvalidInput`. |

## Handle errors

Propagate errors with `?`, as above, or match `Error::InvalidInput { .. }` to correct the named input. Use absolute error for an expected zero. `Error::NoValue { .. }` means the error overflows the type; handle that case explicitly.

## Accuracy on the fixture set

In the [validation report](../validation-report.json), each type has 173 `abs_error` rows (`worst = 0`) and 133 `rel_error` rows (`worst = 5.000e-1`). Absolute-error rows are exact comparisons; relative-error `worst` is measured in `eps * |o| + tiny`, where `o` is the oracle result, `eps` is the result type’s `EPSILON` and `tiny` its `MIN_POSITIVE`. These are fixture measurements, not a bound for all inputs.

## Pitfalls to avoid

Convert inputs to the same unit first. Relative error is a ratio, not a percentage. `f32` arithmetic can overflow sooner; subtraction can overflow even with finite inputs. The relative-error method rescales an overflowing difference. See [the specs](../../spec/metric.yaml) and [relative-error rules](../../spec/metric_rel.yaml).

## Related tasks and functions

[Count ULP steps](ulp-distance-of-two-floats.md), [check tolerance tiers](check-result-against-tolerance-tiers.md), or use [class_match](../../src/metric.rs) for NaN, infinities and signed zeros.
