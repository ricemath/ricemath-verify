with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Generic_Verify;

--  The functions for Long_Float (IEEE binary64).

package Ricemath_Verify.Double is new
  Ricemath_Verify.Generic_Verify
    (Real      => Long_Float,
     To_Bits   => Ricemath_Verify.Bit_Conv.To_Bits,
     From_Bits => Ricemath_Verify.Bit_Conv.From_Bits);
