with Interfaces;
with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Generic_Verify;
with Ricemath_Verify.Histograms;

--  The functions of src/score.rs: Score and write_summary.

generic
   type Real is digits <>;
   with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
   with package T is new Ricemath_Verify.Generic_Tolerance (Real, V);
package Ricemath_Verify.Generic_Score is

   use Interfaces;

   type Count_Array is array (Positive range <>) of Unsigned_64;

   --  A score of N tiers over a histogram of X columns and Y error bins.
   type Score (N, X, Y : Positive) is record
      Tiers            : T.Tier_Array (1 .. N);
      Hist             : Histograms.Histogram (X, Y);
      Cases            : Unsigned_64 := 0;
      Passed           : Count_Array (1 .. N) := [others => 0];
      Failed           : Unsigned_64 := 0;
      Class_Mismatches : Unsigned_64 := 0;
      Unscored         : Unsigned_64 := 0;
      Has_Max_Ulps     : Boolean := False;
      Max_Ulps         : Unsigned_64 := 0;
      Max_Ulps_Case    : Natural := 0;
      Has_Max_Abs      : Boolean := False;
      Max_Abs          : Real := 0.0;
      Max_Abs_Case     : Natural := 0;
   end record;

   --  Sets the tiers and the histogram (copied, with the same X and Y) and clears the counts.
   function Init
     (S : in out Score; Tiers : T.Tier_Array; Hist : Histograms.Histogram)
      return Histograms.Status;

   --  Scores one case: Index names the case, Input is the x value of the histogram.
   procedure Add
     (S             : in out Score;
      Index         : Natural;
      Input         : Long_Float;
      Expected, Got : Real);

   --  The summary line of src/score.rs.
   function Write_Summary (S : Score) return String;

end Ricemath_Verify.Generic_Score;
