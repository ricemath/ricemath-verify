# C library

Build the C library from this checkout. See [the C API](../docs/c-api.md).

## Number types

The forms use the plain function's name with an ending:
`rm_verify_<name>_f32`, `rm_verify_<name>_ratio`, or `rm_verify_<name>_i64`.
The list below names the forms that are unavailable and explains why.

The plain form takes `double`. The `_f32` form uses `float` where the existing binding
has a generic real value. Mixed-precision oracle coordinates and the axis of `x_bin`
keep their existing `double` type. For example, `rm_verify_abs_error_f32(1.0f,
1.5f, &out, NULL)` gives `0.5f`.

The `_ratio` form takes `rm_ratio`, with signed `int64_t num` and `den` fields.
A zero denominator is an input error. The index currently marks every available
ratio calculation as rounded, so its real result is `double`, rounded through the
plain function. An exact formula would return `rm_ratio` and fail if the result
cannot fit its fields; no such formula is marked in the current index.
For example, `rm_verify_abs_error_ratio((rm_ratio){1, 1}, (rm_ratio){3, 2}, &out,
NULL)` gives `0.5`.

The `_i64` form takes an `int64_t` for each scalar real input and has the same
outputs as `_ratio`. It is necessary because C changes an `int64_t` to `double`
without a message, including above 2^53. Every `int32_t` fits `_i64` without loss.
For example, `rm_verify_abs_error_i64(4, 5, &out, NULL)` gives `1.0`.
Both integer inputs and integer-valued ratios refuse 2^53 + 1, rather than round
it silently. A fractional ratio is rounded once on input. Error details follow
the plain function, and outputs stay untouched on invalid input.
A finite calculation outside the range of `float` gives a no-value error in
fallible float forms; the existing mixed-precision outputs remain `double`.


```c
#include <stdio.h>
#include "ricemath_verify.h"
int main(void) {
  float single = 0.0f;
  double ratio = 0.0, integer = 0.0;
  if (rm_verify_abs_error_f32(1.0f, 1.5f, &single, NULL) != 0) return 1;
  if (rm_verify_abs_error_ratio((rm_ratio){1, 1}, (rm_ratio){3, 2}, &ratio, NULL) != 0) return 1;
  if (rm_verify_abs_error_i64(4, 5, &integer, NULL) != 0) return 1;
  printf("float %g, ratio %g, integer %g\n", (double)single, ratio, integer);
  return 0;
}
```

Output:

```text
float 0.5, ratio 0.5, integer 1
```

The index defines no ratio or integer forms for `class`, `write_repr_f64`,
`write_summary`, or `write_markdown`. Parsing takes text: `parse_f64` offers
float and double results. Functions without real-number inputs retain their
existing entry points.

These indexed forms have no added C entry point:

- `rm_verify_parse_f64_f32`: use `rm_verify_parse_f32`, the existing float parser.
- `rm_verify_max_ulp_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_ulp_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_x_bin_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_x_bin_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_growth_fit_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_growth_fit_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_check_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_check_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_first_passing_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_first_passing_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l2_norm_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l2_norm_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l2_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l2_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_max_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_max_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_abs_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_abs_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l1_norm_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l1_norm_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l1_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l1_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_ulp_distance_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_ulp_distance_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.

