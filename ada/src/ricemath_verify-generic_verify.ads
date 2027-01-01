with Interfaces;
with Ricemath_Verify.Errors;

--  The functions of src/metric.rs, src/ulp.rs and src/fractional.rs for one IEEE binary type.

generic
   type Real is digits <>;
   with function To_Bits (X : Real) return Interfaces.Unsigned_64;
   with function From_Bits (B : Interfaces.Unsigned_64) return Real;
package Ricemath_Verify.Generic_Verify is

   use Ricemath_Verify.Errors;

   --  Machine epsilon of Real: the model epsilon, never Real'Epsilon.
   Epsilon : constant Real := Real'Model_Epsilon;

   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Long_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Long_Float;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Distance_Result (Has_Value : Boolean := False) is record
      case Has_Value is
         when True =>
            Value : Interfaces.Unsigned_64;

         when False =>
            null;
      end case;
   end record;

   type Class_Kind is
     (Nan,
      Neg_Infinite,
      Neg_Normal,
      Neg_Subnormal,
      Neg_Zero,
      Pos_Zero,
      Pos_Subnormal,
      Pos_Normal,
      Pos_Infinite);

   --  The name of a class, as in Class::name of the Rust crate.
   function Name (C : Class_Kind) return String;

   function Is_Finite (X : Real) return Boolean;

   function Class (X : Real) return Class_Kind;
   function Class_Match (Expected, Got : Real) return Boolean;
   function Abs_Error (Expected, Got : Real) return Real_Result;
   function Rel_Error (Expected, Got : Real) return Real_Result;
   function Ulp_Distance (A, B : Real) return Distance_Result;
   function Ulp_Size (X : Real) return Real_Result;
   function Signed_Ulp_Error
     (Oracle : Long_Float; Got : Real) return Long_Result;
   function Ulp_Error (Oracle : Long_Float; Got : Real) return Long_Result;

end Ricemath_Verify.Generic_Verify;
