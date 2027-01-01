with Interfaces;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Generic_Verify;

--  The functions of src/vector.rs: l2_norm, rel_l2_error, rel_max_error and max_abs_error.

generic
   type Real is digits <>;
   with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
package Ricemath_Verify.Generic_Vector is

   use Ricemath_Verify.Errors;

   type Vector is array (Positive range <>) of Real;

   --  The largest absolute difference and its position, counted from 0.
   type Max_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value    : Real;
            Position : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Distance_Max_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value    : Interfaces.Unsigned_64;
            Position : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Oracle_Vector is array (Positive range <>) of Long_Float;
   type Ulp_Max_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value    : Long_Float;
            Position : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Fit_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            P, C : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   function L1_Norm (X : Vector) return V.Real_Result;
   function Rel_L1_Error (Expected, Got : Vector) return V.Real_Result;
   function Max_Ulp_Distance
     (Expected, Got : Vector) return Distance_Max_Result;
   function Max_Ulp_Error
     (Oracle : Oracle_Vector; Got : Vector) return Ulp_Max_Result;
   --  Fits log2(error) = P * log2(size) + C with centered sums in binary64.
   function Growth_Fit (Sizes, Errors : Vector) return Fit_Result;

   function L2_Norm (X : Vector) return V.Real_Result;
   function Rel_L2_Error (Expected, Got : Vector) return V.Real_Result;
   function Rel_Max_Error (Expected, Got : Vector) return V.Real_Result;
   function Max_Abs_Error (Expected, Got : Vector) return Max_Result;

end Ricemath_Verify.Generic_Vector;
