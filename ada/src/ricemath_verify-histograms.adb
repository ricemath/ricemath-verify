with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Verify.Bit_Conv;

package body Ricemath_Verify.Histograms is

   use Interfaces;

   type Ends_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Lo : Long_Float;
            Hi : Long_Float;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Not_Finite (Name : String) return Ends_Result
   is (Ok => False, Failure => Invalid (Name, "must be finite"));

   function Ends (A : Axis) return Ends_Result is
   begin
      if not Bit_Conv.Is_Finite (A.Lo) then
         return Not_Finite ("lo");
      elsif A.Kind = Log10 and then A.Lo <= 0.0 then
         return
           (Ok => False, Failure => Invalid ("lo", "must be greater than 0"));
      elsif not Bit_Conv.Is_Finite (A.Hi) then
         return Not_Finite ("hi");
      elsif A.Hi <= A.Lo then
         return
           (Ok => False, Failure => Invalid ("hi", "must be greater than lo"));
      elsif A.Kind = Linear and then not Bit_Conv.Is_Finite (A.Hi - A.Lo) then
         return
           (Ok => False, Failure => Invalid ("hi", "hi - lo must be finite"));
      end if;
      return (Ok => True, Lo => A.Lo, Hi => A.Hi);
   end Ends;

   function Count_Failure return Error
   is (Invalid ("bins", "must be from 1 to 65536"));

   function Log10_Of (X : Long_Float) return Long_Float
   is (Ada.Numerics.Long_Elementary_Functions.Log (X, 10.0));

   function X_Bin
     (A : Axis; Bins : Natural; X : Long_Float) return X_Bin_Result
   is
      E : constant Ends_Result := Ends (A);
   begin
      if not E.Ok then
         return (Ok => False, Failure => E.Failure);
      elsif Bins < 1 or else Bins > 65_536 then
         return (Ok => False, Failure => Count_Failure);
      elsif X /= X then
         return (Ok => True, Value => (Kind => Nan, Index => 0));
      elsif X < E.Lo then
         return (Ok => True, Value => (Kind => Under, Index => 0));
      elsif X > E.Hi then
         return (Ok => True, Value => (Kind => Over, Index => 0));
      end if;
      declare
         Count : constant Long_Float := Long_Float (Bins);
         T     : Long_Float;
         I     : Long_Float;
      begin
         if X >= E.Hi then
            T := 1.0;
         elsif A.Kind = Linear then
            T := (X - E.Lo) / (E.Hi - E.Lo);
         else
            declare
               Start : constant Long_Float := Log10_Of (E.Lo);
            begin
               T := (Log10_Of (X) - Start) / (Log10_Of (E.Hi) - Start);
            end;
         end if;
         I := Long_Float'Floor (T * Count);
         I := Long_Float'Min (Long_Float'Max (I, 0.0), Count - 1.0);
         return (Ok => True, Value => (Kind => Bin, Index => Natural (I)));
      end;
   end X_Bin;

   function Error_Bin (Bins : Natural; Ulps : Distance) return Error_Bin_Result
   is
   begin
      if Bins < 3 or else Bins > 66 then
         return
           (Ok => False, Failure => Invalid ("bins", "must be from 3 to 66"));
      elsif not Ulps.Has_Value then
         return (Ok => True, Index => Bins - 1);
      end if;
      declare
         Length : Natural := 0;
         D      : Unsigned_64 := Ulps.Value;
      begin
         while D /= 0 loop
            Length := Length + 1;
            D := Shift_Right (D, 1);
         end loop;
         return (Ok => True, Index => Natural'Min (Length, Bins - 2));
      end;
   end Error_Bin;

   function Init (H : in out Histogram; A : Axis) return Status is
      E : constant Ends_Result := Ends (A);
   begin
      if not E.Ok then
         return (Ok => False, Failure => E.Failure);
      elsif H.X > 65_536 then
         return (Ok => False, Failure => Count_Failure);
      elsif H.Y < 3 or else H.Y > 66 then
         return
           (Ok => False, Failure => Invalid ("bins", "must be from 3 to 66"));
      end if;
      H.Where := A;
      H.Cells := [others => [others => 0]];
      H.Under := 0;
      H.Over := 0;
      H.Not_A_Num := 0;
      return (Ok => True);
   end Init;

   function Saturating_Add (V : Unsigned_64) return Unsigned_64
   is (if V = Unsigned_64'Last then V else V + 1);

   procedure Add (H : in out Histogram; X : Long_Float; Ulps : Distance) is
      B : constant X_Bin_Result := X_Bin (H.Where, H.X, X);
   begin
      if not B.Ok then
         return;
      end if;
      case B.Value.Kind is
         when Bin   =>
            declare
               J : constant Error_Bin_Result := Error_Bin (H.Y, Ulps);
            begin
               if J.Ok then
                  H.Cells (B.Value.Index + 1, J.Index + 1) :=
                    Saturating_Add (H.Cells (B.Value.Index + 1, J.Index + 1));
               end if;
            end;

         when Under =>
            H.Under := Saturating_Add (H.Under);

         when Over  =>
            H.Over := Saturating_Add (H.Over);

         when Nan   =>
            H.Not_A_Num := Saturating_Add (H.Not_A_Num);
      end case;
   end Add;

   function Cell (H : Histogram; I, J : Natural) return Unsigned_64
   is (if I < H.X and then J < H.Y then H.Cells (I + 1, J + 1) else 0);

   function Saturating_Sum (A, B : Unsigned_64) return Unsigned_64
   is (if Unsigned_64'Last - A < B then Unsigned_64'Last else A + B);

   function Merge_Histograms
     (Into : in out Histogram; From : Histogram) return Status is
   begin
      if Into.Where /= From.Where then
         return
           (Ok      => False,
            Failure => Invalid ("from", "must have the same axis"));
      elsif Into.X /= From.X or else Into.Y /= From.Y then
         return
           (Ok      => False,
            Failure => Invalid ("from", "must have the same dimensions"));
      end if;
      for I in Into.Cells'Range (1) loop
         for J in Into.Cells'Range (2) loop
            Into.Cells (I, J) :=
              Saturating_Sum (Into.Cells (I, J), From.Cells (I, J));
         end loop;
      end loop;
      Into.Under := Saturating_Sum (Into.Under, From.Under);
      Into.Over := Saturating_Sum (Into.Over, From.Over);
      Into.Not_A_Num := Saturating_Sum (Into.Not_A_Num, From.Not_A_Num);
      return (Ok => True);
   end Merge_Histograms;

   function Histogram_Total (H : Histogram) return Unsigned_64 is
      N : Unsigned_64 :=
        Saturating_Sum (Saturating_Sum (H.Under, H.Over), H.Not_A_Num);
   begin
      for V of H.Cells loop
         N := Saturating_Sum (N, V);
      end loop;
      return N;
   end Histogram_Total;

   --  The sum of all cells can pass 2**64 and Num * N can pass 2**128, so the rank is made in
   --  the way of the Rust function: (N / Den) * Num + ceil ((N mod Den) * Num / Den). N has at
   --  most 2**86 cases (65 536 * 66 cells of 2**64 - 1 or less), and the products stay below 2**128.
   function Error_Quantile
     (H : Histogram; Num, Den : Unsigned_64) return Quantile_Result
   is
      type Wide is mod 2**128;
      N : Wide := 0;
   begin
      if Den = 0 then
         return (Ok => False, Failure => Invalid ("den", "must be nonzero"));
      elsif Num > Den then
         return
           (Ok => False, Failure => Invalid ("num", "must not exceed den"));
      end if;
      for V of H.Cells loop
         N := N + Wide (V);
      end loop;
      declare
         D     : constant Wide := Wide (Den);
         Q     : constant Wide := N / D;
         R     : constant Wide := N mod D;
         --  Num <= Den, so Q * Num <= N and R * Num < 2**128.
         RN    : constant Wide := R * Wide (Num);
         Rank  : constant Wide :=
           Wide'Max
             (1, Q * Wide (Num) + RN / D + (if RN mod D = 0 then 0 else 1));
         Total : Wide := 0;
      begin
         for J in H.Cells'Range (2) loop
            for I in H.Cells'Range (1) loop
               Total := Total + Wide (H.Cells (I, J));
            end loop;
            if Total >= Rank then
               return (Ok => True, Present => True, Index => J - 1);
            end if;
         end loop;
         return (Ok => True, Present => False, Index => 0);
      end;
   end Error_Quantile;

end Ricemath_Verify.Histograms;
