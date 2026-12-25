with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Generic_Verify;

--  The functions for Float (IEEE binary32).

package Ricemath_Verify.Single is new
  Ricemath_Verify.Generic_Verify
    (Real      => Float,
     To_Bits   => Ricemath_Verify.Bit_Conv.To_Bits,
     From_Bits => Ricemath_Verify.Bit_Conv.From_Bits);
