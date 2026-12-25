with Ricemath_Verify.Generic_Vector;
with Ricemath_Verify.Double;

--  The vector functions for Long_Float.

package Ricemath_Verify.Double_Vector is new
  Ricemath_Verify.Generic_Vector
    (Real => Long_Float,
     V    => Ricemath_Verify.Double);
