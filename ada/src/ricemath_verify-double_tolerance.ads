with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Double;

--  The tolerance functions for Long_Float.

package Ricemath_Verify.Double_Tolerance is new
  Ricemath_Verify.Generic_Tolerance
    (Real => Long_Float,
     V    => Ricemath_Verify.Double);
