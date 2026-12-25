with Ricemath_Verify.Generic_Report;
with Ricemath_Verify.Single;
with Ricemath_Verify.Single_Score;
with Ricemath_Verify.Single_Tolerance;

--  The markdown report for Float.

package Ricemath_Verify.Single_Report is new
  Ricemath_Verify.Generic_Report
    (Real => Float,
     V    => Ricemath_Verify.Single,
     T    => Ricemath_Verify.Single_Tolerance,
     S    => Ricemath_Verify.Single_Score);
