with Ricemath_Verify.Generic_Score;
with Ricemath_Verify.Single;
with Ricemath_Verify.Single_Tolerance;

--  The score for Float.

package Ricemath_Verify.Single_Score is new
  Ricemath_Verify.Generic_Score
    (Real => Float,
     V    => Ricemath_Verify.Single,
     T    => Ricemath_Verify.Single_Tolerance);
