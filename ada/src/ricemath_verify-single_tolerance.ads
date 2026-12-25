with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Single;

--  The tolerance functions for Float.

package Ricemath_Verify.Single_Tolerance is new
  Ricemath_Verify.Generic_Tolerance
    (Real => Float,
     V    => Ricemath_Verify.Single);
