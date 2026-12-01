# Compute error in fractions of an ULP of an oracle

Compute fractional ULP error against a reference (oracle) supplied as `f64`, using `ulp_error`; the dimensionless result counts ULPs of the computed value’s type at the oracle magnitude.

## Compute the result

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::ulp_error;

let oracle = 1.0 + f64::from(f32::EPSILON) / 4.0; // dimensionless, f64
let got = 1.0_f32; // dimensionless, computed in f32
let error = ulp_error(oracle, got)?;
println!("error={error} f32 ULP");
assert_eq!(error, 0.25);
assert_eq!(ulp_error(0.0, -0.0_f32), Ok(0.0));
assert!(ulp_error(f64::MAX, 1.0_f32).is_err());
Ok(())
```

## Inputs and units

| Name | Unit | Valid range; outside it |
|---|---|---|
| `oracle` | Same physical unit as `got` | Finite `f64`, with magnitude at most `T::MAX`; otherwise `InvalidInput` naming `oracle`. |
| `got` | Same physical unit as `oracle` | Finite `f32` or `f64`; otherwise `InvalidInput` naming `got`. |

## Handle errors

Propagate errors with `?` or match `InvalidInput` to correct the named argument (oracle checked first). `NoValue` means the subtraction or quotient is not finite in `f64`; report that case separately from a numerical error value.

## Accuracy on the fixture set

The [validation report](../validation-report.json) has 51 rows per input type with `worst = 0`; 4 `f64` rows and 3 `f32` rows expect errors. For value rows, `worst` is measured in `eps * |o| + tiny`, using the `f64` result type’s `EPSILON` and `MIN_POSITIVE`, with `o` the oracle error result. This describes tested rows only. See the [spec](../../spec/fractional.yaml).

## Pitfalls to avoid

Keep an `f32` result typed as `f32` to measure its ULPs. The oracle argument is only `f64`: it cannot carry arbitrary precision beyond that format, even if produced by a high-precision calculation. The denominator uses spacing at the oracle magnitude, not at `got`; at zero it uses the smallest subnormal of `T`. Both signed zeros have zero error. Use integer ULP distance when both values are already in the same float type.

## Related tasks and functions

[Count integer ULP steps](ulp-distance-of-two-floats.md), [compute absolute and relative error](absolute-and-relative-error-of-a-computed-value.md), or [check tolerance tiers](check-result-against-tolerance-tiers.md).
