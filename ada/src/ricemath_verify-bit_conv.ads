with Interfaces;

--  Bit patterns of the IEEE binary types, and a finite test on them.

package Ricemath_Verify.Bit_Conv is

   function To_Bits (X : Float) return Interfaces.Unsigned_64;
   function From_Bits (B : Interfaces.Unsigned_64) return Float;
   function To_Bits (X : Long_Float) return Interfaces.Unsigned_64;
   function From_Bits (B : Interfaces.Unsigned_64) return Long_Float;

   --  False for NaN and for the infinities.
   function Is_Finite (X : Long_Float) return Boolean;

end Ricemath_Verify.Bit_Conv;
