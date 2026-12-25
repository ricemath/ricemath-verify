with Ricemath_Verify.Generic_Report;
with Ricemath_Verify.Double;
with Ricemath_Verify.Double_Score;
with Ricemath_Verify.Double_Tolerance;

--  The markdown report for Long_Float.

package Ricemath_Verify.Double_Report is new
  Ricemath_Verify.Generic_Report
    (Real => Long_Float,
     V    => Ricemath_Verify.Double,
     T    => Ricemath_Verify.Double_Tolerance,
     S    => Ricemath_Verify.Double_Score);
