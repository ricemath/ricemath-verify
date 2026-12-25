with Ricemath_Verify.Generic_Score;
with Ricemath_Verify.Double;
with Ricemath_Verify.Double_Tolerance;

--  The score for Long_Float.

package Ricemath_Verify.Double_Score is new
  Ricemath_Verify.Generic_Score
    (Real => Long_Float,
     V    => Ricemath_Verify.Double,
     T    => Ricemath_Verify.Double_Tolerance);
