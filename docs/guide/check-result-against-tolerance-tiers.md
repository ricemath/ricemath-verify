# Check a result against tolerance tiers

Check floating-point results against absolute and relative tolerances or ULP bounds, then find the first passing tolerance tier with `check` and `first_passing`; relative bounds are dimensionless.

## Compute the result

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::{Tolerance, check, first_passing};

let expected = 1.0_f64; // dimensionless
let got = f64::from_bits(expected.to_bits() + 2);
let tiers = [Tolerance::ulps(0), Tolerance::ulps(2)];
let tier = first_passing(&tiers, expected, got)?;
let bound = Tolerance::abs_rel(0.25_f64, 0.0)?;
let passes = check(&bound, 1.0, 1.25)?;
println!("first tier={tier:?}; absolute bound passes={passes}");
assert_eq!(tier, Some(1));
assert!(passes);
let relative_only = Tolerance::abs_rel(0.0_f32, f32::EPSILON)?;
assert!(check(&relative_only, 0.0, 0.0).is_err());
Ok(())
```

## Inputs and units

| Name | Unit | Valid range; outside it |
|---|---|---|
| `abs`, `rel` | Input unit; ratio | Finite and nonnegative (negative zero allowed); otherwise `InvalidInput` naming `abs`, then `rel`. |
| ULP bound | Representable steps | Any `u64`, including zero; no invalid bound. |
| `tiers` | Ordered tolerances | Nonempty; otherwise `InvalidInput` naming `tiers`. |
| `expected`, `got` | Same physical unit and type | Every bit pattern; nonfinite cases use `class_match`. Expected zero with `abs = 0`, `rel > 0` gives `InvalidInput`. |

## Handle errors

`Ok(false)` is a failed tolerance, and `Ok(None)` means no tier passed. An `Err` is an invalid rule or input: fix its named argument. `first_passing` stops at the first error or pass, so later tiers are not validated.

## Accuracy on the fixture set

The [validation report](../validation-report.json) records 653 `check` rows and 120 `first_passing` rows per type, with `worst = 0` for exact verdict and index comparisons. These validate the rounded formula in the [spec](../../spec/tolerance.yaml), not an exact-real inequality.

## Pitfalls to avoid

Order tiers as you want them reported. `AbsRel` uses `|got - expected| <= abs + rel * |expected|` in the input type, including `f32` rounding and IEEE overflow semantics; an infinite bound can pass an infinite difference. Finite signed zeros pass `Ulps(0)` despite differing classes. NaNs match NaNs regardless of payload; infinities must have matching signs.

## Related tasks and functions

[Count ULP steps](ulp-distance-of-two-floats.md), [compute scalar errors](absolute-and-relative-error-of-a-computed-value.md), or accumulate counts with [Score](../../src/score.rs).
