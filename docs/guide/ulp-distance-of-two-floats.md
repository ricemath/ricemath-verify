# Compute ULP distance of two floating-point numbers

Compute ULP distance (units in the last place) as an integer count of representable steps between two `f32` or two `f64` values; `ulp_size` gives local spacing in the input unit.

## Compute the result

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::{class_match, ulp_distance, ulp_size};

let expected = 0.1_f64; // dimensionless
let got = f64::from_bits(expected.to_bits() + 2);
let distance = ulp_distance(expected, got);
let spacing = ulp_size(expected)?;
println!("distance={distance:?} ULP steps; spacing={spacing}");
assert_eq!(distance, Some(2));
assert_eq!(ulp_distance(0.0_f32, -0.0), Some(0));
assert!(!class_match(0.0_f32, -0.0));
assert_eq!(ulp_distance(f64::MAX, f64::INFINITY), None);
Ok(())
```

## Inputs and units

| Name | Unit | Valid range; outside it |
|---|---|---|
| `a`, `b` in `ulp_distance` | Same physical unit | Every bit pattern; NaN, exactly one infinity or opposite infinities return `None`. |
| `x` in `ulp_size` | Input unit | Finite, from `-T::MAX` to `T::MAX`; otherwise `InvalidInput`. |

## Handle errors

Handle `None` separately from a distance of zero. Equal infinities return `Some(0)`. `ulp_size` returns `Error::InvalidInput { name: "x", .. }` for nonfinite input; propagate it with `?` or reject the input. Finite `MAX` still has a finite ULP size.

## Accuracy on the fixture set

The [validation report](../validation-report.json) records 864 `ulp_distance` rows and 68 `ulp_size` rows per type, all with `worst = 0` under exact fixture comparison. The [spec](../../spec/ulp.yaml) defines the integer ordering and bit-based spacing.

## Pitfalls to avoid

Both zeros occupy one point: distance alone cannot check the sign of zero. Use `class_match` when that sign matters. Spacing changes at powers of two; integer distance is not generally absolute error divided by one local spacing. Keep the original type: converting an `f32` result to `f64` changes the step count. Zeros and subnormals use the smallest subnormal spacing.

## Related tasks and functions

[Compute absolute and relative error](absolute-and-relative-error-of-a-computed-value.md), [check tolerance tiers](check-result-against-tolerance-tiers.md), or [measure fractional ULP error](error-in-ulps-of-an-oracle.md).
