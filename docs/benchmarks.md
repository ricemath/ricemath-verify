# Table batches and SIMD candidates

The five f64 calls below are the floating-point error metrics used once per table row.
They avoid repeated language boundary calls by writing a caller-owned result buffer.
This run measures no speed and implements no SIMD kernel.

| Scalar function | Batch function | SIMD candidate | Reason |
| --- | --- | --- | --- |
| `abs_error` | `abs_error_batch` | Yes | Subtraction and absolute value form a fixed arithmetic path; finite-input and overflow checks need masks. |
| `rel_error` | `rel_error_batch` | Yes, with masks | Subtraction, absolute value and division use arithmetic only. The overflow path and zero-domain check need masks while preserving each operation's rounding. |
| `ulp_size` | `ulp_size_batch` | No under the arithmetic criterion | Its main work extracts an exponent and constructs a power-of-two spacing with frexp/ldexp, rather than a fixed arithmetic sequence or array sum. |
| `ulp_error` | `ulp_error_batch` | No under the arithmetic criterion | It extracts exponent-dependent spacing with frexp/ldexp before subtraction and division. |
| `signed_ulp_error` | `signed_ulp_error_batch` | No under the arithmetic criterion | It uses the same exponent-dependent spacing as ulp_error and preserves the sign of the subtraction. |

Classification, class matching and whole-number ULP distance return tags, booleans or
integers, so they are outside this f64-result selection. Tolerance calls take structured
tiers. Parsers and writers take text or callbacks. Vector metrics already consume whole
arrays. Solar and steam modules expose structured calculations rather than these
per-row scalar error metrics.

Rust calls live in `ricemath_verify::batch`. Each input has its own slice; the output
slice must have the first input's length. All lengths are checked before any output
changes. An empty batch succeeds. Each failed element becomes NaN, every remaining
element is evaluated, and `BatchError::Element` contains the first zero-based index and
the unchanged scalar error. A length mismatch returns `BatchError::Length`.
The scalar call defines each successful result's bits, including signed zero.
No fused multiply-add or reordered sum is introduced. These calls allocate nothing
and work without the `std` feature.

C uses the same names with the `rm_verify_` prefix. Each pointer has a separate
element count, including the output. Pointers must be non-null and aligned even for
empty slices. Inputs may overlap each other; output and detail must be disjoint from
inputs and each other. Error detail carries the scalar error and first element index;
success clears the entire detail. Length errors leave output unchanged.

Python exposes the same batch names with a caller-owned output buffer as the last
argument. Inputs accept one-dimensional native-double buffers, including read-only and
strided buffers. Output must be a writable one-dimensional native-double buffer and
may be strided. Buffer adaptation can copy; Rust and C do not allocate. Python writes
all results back before raising an element error with its `index` attribute.
Both Python backends use these C batch exports. Python does not loop over scalar calls.
