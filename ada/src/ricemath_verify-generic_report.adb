with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Interfaces;
with Ricemath_Verify.Fields;
with Ricemath_Verify.Histograms;

package body Ricemath_Verify.Generic_Report is

   use Ada.Strings.Unbounded;
   use type T.Tier_Kind;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Image (N : Interfaces.Unsigned_64) return String
   is (Ada.Strings.Fixed.Trim
         (Interfaces.Unsigned_64'Image (N), Ada.Strings.Both));

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Both));

   function Repr (X : Real) return String
   is (Fields.Write_Repr_F64 (Long_Float (X)));

   function Write_Markdown (Title : String; Item : S.Score) return String is
      Text : Unbounded_String;

      procedure Line (Value : String) is
      begin
         Append (Text, Value & LF);
      end Line;
   begin
      Line ("## " & Title);
      Line ("");
      Line ("| measure | value |");
      Line ("|---|---|");
      Line ("| cases | " & Image (Item.Cases) & " |");
      for I in Item.Tiers'Range loop
         declare
            Tier : constant T.Tolerance := Item.Tiers (I);
         begin
            Line
              ("| tier "
               & Image (I)
               & ": "
               & (if Tier.Kind = T.Abs_Rel
                  then
                    "abs "
                    & Repr (Tier.Abs_Bound)
                    & " + rel "
                    & Repr (Tier.Rel_Bound)
                  else Image (Tier.Count) & " ULP")
               & " | "
               & Image (Item.Passed (I))
               & " |");
         end;
      end loop;
      Line ("| failed | " & Image (Item.Failed) & " |");
      Line ("| class mismatch | " & Image (Item.Class_Mismatches) & " |");
      Line ("| no verdict | " & Image (Item.Unscored) & " |");
      Line
        ("| largest ULP distance | "
         & (if Item.Has_Max_Ulps
            then
              Image (Item.Max_Ulps)
              & " (case "
              & Image (Item.Max_Ulps_Case)
              & ")"
            else "-")
         & " |");
      Line
        ("| largest absolute error | "
         & (if Item.Has_Max_Abs
            then
              Repr (Item.Max_Abs) & " (case " & Image (Item.Max_Abs_Case) & ")"
            else "-")
         & " |");
      Line ("");
      declare
         Header : Unbounded_String := To_Unbounded_String ("| input bin |");
         Rule   : Unbounded_String := To_Unbounded_String ("|---|");
      begin
         for J in 0 .. Item.Y - 1 loop
            Append (Header, " e" & Image (J) & " |");
            Append (Rule, "---|");
         end loop;
         Line (To_String (Header));
         Line (To_String (Rule));
      end;
      for I in 0 .. Item.X - 1 loop
         declare
            Row : Unbounded_String :=
              To_Unbounded_String ("| " & Image (I) & " |");
         begin
            for J in 0 .. Item.Y - 1 loop
               Append
                 (Row, " " & Image (Histograms.Cell (Item.Hist, I, J)) & " |");
            end loop;
            Line (To_String (Row));
         end;
      end loop;
      Line ("");
      Line
        ("outside the input range: under "
         & Image (Item.Hist.Under)
         & ", over "
         & Image (Item.Hist.Over)
         & ", NaN "
         & Image (Item.Hist.Not_A_Num));
      return To_String (Text);
   end Write_Markdown;

end Ricemath_Verify.Generic_Report;
