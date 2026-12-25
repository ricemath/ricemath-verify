with Ada.Unchecked_Conversion;

package body Ricemath_Verify.Bit_Conv is

   use Interfaces;

   function Float_To_U32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function U32_To_Float is new Ada.Unchecked_Conversion (Unsigned_32, Float);
   function Long_To_U64 is new
     Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function U64_To_Long is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   function To_Bits (X : Float) return Unsigned_64
   is (Unsigned_64 (Float_To_U32 (X)));

   function From_Bits (B : Unsigned_64) return Float
   is (U32_To_Float (Unsigned_32 (B and 16#FFFF_FFFF#)));

   function To_Bits (X : Long_Float) return Unsigned_64
   is (Long_To_U64 (X));

   function From_Bits (B : Unsigned_64) return Long_Float
   is (U64_To_Long (B));

   function Is_Finite (X : Long_Float) return Boolean
   is ((Long_To_U64 (X) and 16#7FF0_0000_0000_0000#)
       /= 16#7FF0_0000_0000_0000#);

end Ricemath_Verify.Bit_Conv;
