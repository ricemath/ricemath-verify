with Interfaces;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Generic_Verify;

--  The functions of src/tolerance.rs: Tolerance, check and first_passing.

generic
   type Real is digits <>;
   with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
package Ricemath_Verify.Generic_Tolerance is

   use Ricemath_Verify.Errors;

   type Tier_Kind is (Abs_Rel, Ulps);

   --  One tier: an absolute and a relative bound, or a count of ULPs.
   type Tolerance (Kind : Tier_Kind := Abs_Rel) is record
      case Kind is
         when Abs_Rel =>
            Abs_Bound : Real := 0.0;
            Rel_Bound : Real := 0.0;

         when Ulps =>
            Count : Interfaces.Unsigned_64 := 0;
      end case;
   end record;

   type Tolerance_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Tolerance;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Check_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Passed : Boolean;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The first passing tier: Found is False when no tier passes. Index counts from 0.
   type Tier_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Found : Boolean;
            Index : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Tier_Array is array (Positive range <>) of Tolerance;

   --  Tolerance::abs_rel: both bounds finite and not below 0.
   function Abs_Rel_Tier (Abs_Bound, Rel_Bound : Real) return Tolerance_Result;

   function Ulps_Tier (N : Interfaces.Unsigned_64) return Tolerance;

   function Check (Tier : Tolerance; Expected, Got : Real) return Check_Result;

   --  Smallest bound which passes Check with the other bound zero.
   function Min_Abs (Expected, Got : Real) return V.Real_Result;
   function Min_Rel (Expected, Got : Real) return V.Real_Result;

   function First_Passing
     (Tiers : Tier_Array; Expected, Got : Real) return Tier_Result;

end Ricemath_Verify.Generic_Tolerance;
