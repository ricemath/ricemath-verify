with Interfaces;
with Ricemath_Verify.Double;
with Ricemath_Verify.Errors;

--  The functions of src/histogram.rs: Axis, XBin, x_bin, error_bin and Histogram. The x values
--  are always binary64 (Long_Float).

package Ricemath_Verify.Histograms is

   use Ricemath_Verify.Errors;

   type Axis_Kind is (Linear, Log10);

   type Axis is record
      Kind : Axis_Kind := Linear;
      Lo   : Long_Float := 0.0;
      Hi   : Long_Float := 1.0;
   end record;

   type X_Kind is (Bin, Under, Over, Nan);

   type X_Bin_Value is record
      Kind  : X_Kind := Nan;
      Index : Natural := 0;
   end record;

   type X_Bin_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : X_Bin_Value;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Error_Bin_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Index : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Success or the first failure.
   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   subtype Distance is Ricemath_Verify.Double.Distance_Result;

   function X_Bin
     (A : Axis; Bins : Natural; X : Long_Float) return X_Bin_Result;

   --  The bin of an error: Ulps without a value goes to the last bin.
   function Error_Bin
     (Bins : Natural; Ulps : Distance) return Error_Bin_Result;

   type Cell_Array is
     array (Natural range <>, Natural range <>) of Interfaces.Unsigned_64;

   --  A histogram of X columns and Y error bins. Cells counts from 1; Cell counts from 0.
   --  Init sets the axis and clears the counts.
   type Histogram (X, Y : Positive) is record
      Where     : Axis;
      Cells     : Cell_Array (1 .. X, 1 .. Y) := [others => [others => 0]];
      Under     : Interfaces.Unsigned_64 := 0;
      Over      : Interfaces.Unsigned_64 := 0;
      Not_A_Num : Interfaces.Unsigned_64 := 0;
   end record;

   function Init (H : in out Histogram; A : Axis) return Status;

   procedure Add (H : in out Histogram; X : Long_Float; Ulps : Distance);

   function Cell (H : Histogram; I, J : Natural) return Interfaces.Unsigned_64;

   --  Adds the counts of From to Into, each saturating at 2**64 - 1. An unequal axis or unequal
   --  dimensions gives Invalid_Input named "from", and Into does not change.
   function Merge_Histograms
     (Into : in out Histogram; From : Histogram) return Status;

   --  The saturating sum of the cells and the under, over and NaN counts.
   function Histogram_Total (H : Histogram) return Interfaces.Unsigned_64;

   type Quantile_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Present : Boolean := False;
            Index   : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The first error bin (counted from 0) that holds max (1, ceil (Num * N / Den)) cases of the
   --  cells; Present is False when no bin does. Den = 0 gives Invalid_Input named "den"; Num > Den
   --  gives Invalid_Input named "num".
   function Error_Quantile
     (H : Histogram; Num, Den : Interfaces.Unsigned_64) return Quantile_Result;

end Ricemath_Verify.Histograms;
