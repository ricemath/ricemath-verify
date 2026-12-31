# Worked examples

These examples show small checks that fit into a numerical test or report.

## Check a sensor reading

A meter reports 5 metres when the expected reading is 4 metres. The absolute error keeps the metre unit, and the relative error is a ratio.

```rust
use ricemath_verify::{abs_error, rel_error};

fn main() -> Result<(), ricemath_verify::Error> {
    let expected = 4.0_f64; // metres
    let got = 5.0_f64; // metres
    let absolute = abs_error(expected, got)?;
    let relative = rel_error(expected, got)?;
    println!("absolute={absolute} m; relative={relative}");
    Ok(())
}
```

```python
expected = 4.0  # metres
reported = 5.0  # metres
absolute = abs(reported - expected)
relative = absolute / abs(expected)
print(f"absolute={absolute:g} m; relative={relative:g}")
```

```text
absolute=1 m; relative=0.25
```

The reading is 1 metre high, or one quarter of the expected value.

## Compare two computed floats

A calculation returns a value two representable `f64` steps above 0.1. Counting ULP steps helps compare results at the scale of the floating-point format.

```rust
use ricemath_verify::ulp_distance;

fn main() {
    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + 2);
    println!("distance={} ULP steps", ulp_distance(expected, got).unwrap());
}
```

```python
import math
import struct

expected = 0.1
bits = struct.unpack(">Q", struct.pack(">d", expected))[0]
got = struct.unpack(">d", struct.pack(">Q", bits + 2))[0]
distance = round((got - expected) / math.ulp(expected))
print(f"distance={distance} ULP steps")
```

```text
distance=2 ULP steps
```

The computed value is two representable steps from the expected value.

## Check errors across a short vector

A two component position is expected to be (3, -4) metres and the computed position is (3, -3) metres. Vector errors show both the overall scale and the largest component difference.

```rust
use ricemath_verify::{l2_norm, max_abs_error, rel_l2_error};

fn main() -> Result<(), ricemath_verify::Error> {
    let expected = [3.0_f64, -4.0]; // metres per component
    let got = [3.0_f64, -3.0]; // metres per component
    let norm = l2_norm(&expected)?;
    let relative = rel_l2_error(&expected, &got)?;
    let largest = max_abs_error(&expected, &got)?;
    println!("norm={norm} m; relative L2={relative}; largest=({}, {}) (m, index)", largest.0, largest.1);
    Ok(())
}
```

```python
import math

expected = [3.0, -4.0]  # metres per component
computed = [3.0, -3.0]  # metres per component
norm = math.sqrt(sum(value * value for value in expected))
difference = [actual - target for target, actual in zip(expected, computed)]
relative = math.sqrt(sum(value * value for value in difference)) / norm
largest = max((abs(actual - target), index) for index, (target, actual) in enumerate(zip(expected, computed)))
print(f"norm={norm:g} m; relative L2={relative:g}; largest=({largest[0]:g}, {largest[1]}) (m, index)")
```

```text
norm=5 m; relative L2=0.2; largest=(1, 1) (m, index)
```

The position error has length 1 metre, which is 20 percent of the expected vector length.
