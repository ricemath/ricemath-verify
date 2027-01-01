# Ada package

The Ada 2022 library provides binary64 operations through `Ricemath_Verify.Double` and binary32 operations through `Ricemath_Verify.Single`. Errors are returned as values. Build with `gprbuild -P ada/ricemath_verify.gpr -j2` from the repository root.

The full user guide is [ricemath-verify for Ada](../docs/ada.md).

| Function | Binary64 package | Result |
| --- | --- | --- |
| `Growth_Fit` | `Ricemath_Verify.Double_Vector` | `P` and `C` for log2(error) = P * log2(size) + C |
| `L1_Norm` | `Ricemath_Verify.Double_Vector` | sum of absolute values |
| `Max_Ulp_Distance` | `Ricemath_Verify.Double_Vector` | largest integer ULP distance and first zero-based position |
| `Max_Ulp_Error` | `Ricemath_Verify.Double_Vector` | largest fractional ULP error and first zero-based position |
| `Min_Abs` | `Ricemath_Verify.Double_Tolerance` | smallest passing absolute bound |
| `Min_Rel` | `Ricemath_Verify.Double_Tolerance` | smallest passing relative bound with absolute bound zero |
| `Rel_L1_Error` | `Ricemath_Verify.Double_Vector` | L1 of differences divided by L1 of expected |
| `Signed_Ulp_Error` | `Ricemath_Verify.Double` | signed fractional ULP error |

Use the corresponding `Single`, `Single_Tolerance`, and `Single_Vector` packages for binary32. Vector indices in returned records count from zero even when input arrays have another lower bound. `Max_Ulp_Error` accepts a binary64 `Oracle_Vector` in both precisions.

The AUnit replay checks in `tests/src/gap_checks.adb` read the reference data in `tests/data/` of the repository. They cover both precisions, invalid inputs, overflow, subnormals, and first-index ties.
