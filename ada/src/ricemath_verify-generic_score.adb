with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Verify.Errors;

package body Ricemath_Verify.Generic_Score is

   use Ricemath_Verify.Errors;
   use type T.Tier_Kind;

   function Image (V : Unsigned_64) return String
   is (Ada.Strings.Fixed.Trim (Unsigned_64'Image (V), Ada.Strings.Both));

   function Image (V : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (V), Ada.Strings.Both));

   function Saturating_Add (V : Unsigned_64) return Unsigned_64
   is (if V = Unsigned_64'Last then V else V + 1);

   function Init
     (S : in out Score; Tiers : T.Tier_Array; Hist : Histograms.Histogram)
      return Histograms.Status is
   begin
      if Tiers'Length /= S.N then
         return
           (Ok => False, Failure => Invalid ("tiers", "must not be empty"));
      end if;
      for Tier of Tiers loop
         if Tier.Kind = T.Abs_Rel
           and then not T.Abs_Rel_Tier (Tier.Abs_Bound, Tier.Rel_Bound).Ok
         then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("tiers", "bounds must be finite and not below 0"));
         end if;
      end loop;
      S.Tiers := Tiers;
      S.Hist := Hist;
      S.Cases := 0;
      S.Passed := [others => 0];
      S.Failed := 0;
      S.Class_Mismatches := 0;
      S.Unscored := 0;
      S.Has_Max_Ulps := False;
      S.Has_Max_Abs := False;
      return (Ok => True);
   end Init;

   procedure Add
     (S        : in out Score;
      Index    : Natural;
      Input    : Long_Float;
      Expected : Real;
      Got      : Real)
   is
      First    : constant T.Tier_Result :=
        T.First_Passing (S.Tiers, Expected, Got);
      Distance : constant V.Distance_Result := V.Ulp_Distance (Expected, Got);
      Error    : constant V.Real_Result := V.Abs_Error (Expected, Got);
   begin
      S.Cases := Saturating_Add (S.Cases);
      if not V.Class_Match (Expected, Got) then
         S.Class_Mismatches := Saturating_Add (S.Class_Mismatches);
      end if;
      if not First.Ok then
         S.Unscored := Saturating_Add (S.Unscored);
      elsif First.Found then
         S.Passed (First.Index + 1) :=
           Saturating_Add (S.Passed (First.Index + 1));
      else
         S.Failed := Saturating_Add (S.Failed);
      end if;
      if Distance.Has_Value
        and then (not S.Has_Max_Ulps or else Distance.Value > S.Max_Ulps)
      then
         S.Has_Max_Ulps := True;
         S.Max_Ulps := Distance.Value;
         S.Max_Ulps_Case := Index;
      end if;
      if Error.Ok and then (not S.Has_Max_Abs or else Error.Value > S.Max_Abs)
      then
         S.Has_Max_Abs := True;
         S.Max_Abs := Error.Value;
         S.Max_Abs_Case := Index;
      end if;
      Histograms.Add
        (S.Hist,
         Input,
         (if Distance.Has_Value
          then (Has_Value => True, Value => Distance.Value)
          else (Has_Value => False)));
   end Add;

   function Hex (Bits : Unsigned_64; Width : Positive) return String is
      Digits_Text : constant String := "0123456789abcdef";
      Result      : String (1 .. Width);
      Rest        : Unsigned_64 := Bits;
   begin
      for I in reverse Result'Range loop
         Result (I) := Digits_Text (Natural (Rest and 15) + 1);
         Rest := Shift_Right (Rest, 4);
      end loop;
      return Result;
   end Hex;

   function Write_Summary (S : Score) return String is
      use Ada.Strings.Unbounded;
      Text      : Unbounded_String;
      Separator : Unbounded_String;
      Width     : constant Positive := (if Real'Size = 32 then 8 else 16);
   begin
      Append (Text, "cases=" & Image (S.Cases) & ";passed=");
      for I in S.Passed'Range loop
         Append (Text, Separator & Image (S.Passed (I)));
         Separator := To_Unbounded_String (",");
      end loop;
      Append
        (Text,
         ";failed="
         & Image (S.Failed)
         & ";class="
         & Image (S.Class_Mismatches)
         & ";unscored="
         & Image (S.Unscored)
         & ";max_ulps=");
      Append
        (Text,
         (if S.Has_Max_Ulps
          then Image (S.Max_Ulps) & "@" & Image (S.Max_Ulps_Case)
          else "-"));
      Append (Text, ";max_abs=");
      Append
        (Text,
         (if S.Has_Max_Abs
          then
            "0x"
            & Hex (V.To_Bits (S.Max_Abs), Width)
            & "@"
            & Image (S.Max_Abs_Case)
          else "-"));
      Append (Text, ";cells=");
      Separator := Null_Unbounded_String;
      for I in 0 .. S.X - 1 loop
         for J in 0 .. S.Y - 1 loop
            declare
               Count : constant Unsigned_64 := Histograms.Cell (S.Hist, I, J);
            begin
               if Count > 0 then
                  Append
                    (Text,
                     Separator
                     & Image (I)
                     & ":"
                     & Image (J)
                     & ":"
                     & Image (Count));
                  Separator := To_Unbounded_String (",");
               end if;
            end;
         end loop;
      end loop;
      if Length (Separator) = 0 then
         Append (Text, "-");
      end if;
      Append
        (Text,
         ";under="
         & Image (S.Hist.Under)
         & ";over="
         & Image (S.Hist.Over)
         & ";nan="
         & Image (S.Hist.Not_A_Num));
      return To_String (Text);
   end Write_Summary;

end Ricemath_Verify.Generic_Score;
