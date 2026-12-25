with Ada.Text_IO;
with Interfaces;
with Fixture_Text;
with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Double;
with Ricemath_Verify.Double_Report;
with Ricemath_Verify.Double_Score;
with Ricemath_Verify.Double_Tolerance;
with Ricemath_Verify.Generic_Score;
with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Generic_Verify;
with Ricemath_Verify.Histograms;
with Ricemath_Verify.Single;
with Ricemath_Verify.Single_Report;
with Ricemath_Verify.Single_Score;
with Ricemath_Verify.Single_Tolerance;

package body Score_Checks is

   use Interfaces;
   use Fixture_Text;

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; Label : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: " & Label);
      end if;
   end Check;

   generic
      type Real is digits <>;
      with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
      with package T is new Ricemath_Verify.Generic_Tolerance (Real, V);
      with package S is new Ricemath_Verify.Generic_Score (Real, V, T);
      with function Markdown (Title : String; Item : S.Score) return String;
      Type_Name : String;
   function Replay return Natural;

   function Replay return Natural is
      use Ricemath_Verify.Histograms;

      Rows : Natural := 0;

      function Arg (Token : String) return Real
      is (V.From_Bits (Hex (Token)));

      function Tier (Token : String) return T.Tolerance is
      begin
         if Item (Token, ':', 1) = "ulps" then
            return T.Ulps_Tier (Unsigned_64'Value (Item (Token, ':', 2)));
         end if;
         return
           (Kind      => T.Abs_Rel,
            Abs_Bound => Arg (Item (Token, ':', 2)),
            Rel_Bound => Arg (Item (Token, ':', 3)));
      end Tier;

      procedure Row (Line : String) is
         Is_Markdown : constant Boolean := Field (Line, 1) = "write_markdown";
         Whole       : constant String := Field (Line, 3);
         Title       : constant String := (if Is_Markdown then Item (Whole, '|', 1) else "");
         Args        : constant String :=
           (if Is_Markdown then Whole (Whole'First + Title'Length + 1 .. Whole'Last) else Whole);
         Want        : constant String := Unescape (Field (Line, 5));
         Label       : constant String := Field (Line, 1) & " " & Type_Name & " " & Args;
         Tiers       : constant T.Tier_Array (1 .. 3) :=
           [Tier (Item (Item (Args, '|', 1), ',', 1)),
            Tier (Item (Item (Args, '|', 1), ',', 2)),
            Tier (Item (Item (Args, '|', 1), ',', 3))];
         Where       : constant String := Item (Args, '|', 2);
         Cases       : constant String := Item (Args, '|', 3);
         A           : constant Axis :=
           (Kind => (if Item (Where, ',', 1) = "log10" then Log10 else Linear),
            Lo   => Ricemath_Verify.Bit_Conv.From_Bits (Hex (Item (Where, ',', 2))),
            Hi   => Ricemath_Verify.Bit_Conv.From_Bits (Hex (Item (Where, ',', 3))));
         H           : Histogram (4, 8);
         Sc          : S.Score (3, 4, 8);
         Ok          : Boolean;
      begin
         Rows := Rows + 1;
         Ok := Init (H, A).Ok;
         Check (Ok, Label & " histogram");
         Ok := Ok and then S.Init (Sc, Tiers, H).Ok;
         Check (Ok, Label & " score");
         if Ok and then Cases /= "-" then
            for I in 1 .. Count (Cases, ',') loop
               declare
                  Text : constant String := Item (Cases, ',', I);
               begin
                  S.Add
                    (Sc,
                     Natural'Value (Item (Text, ':', 1)),
                     Ricemath_Verify.Bit_Conv.From_Bits (Hex (Item (Text, ':', 2))),
                     Arg (Item (Text, ':', 3)),
                     Arg (Item (Text, ':', 4)));
               end;
            end loop;
         end if;
         if Ok then
            if Is_Markdown then
               Check (Markdown (Unescape (Title), Sc) = Want, Label & " want " & Want);
            else
               Check (S.Write_Summary (Sc) = Want, Label & " want " & Want);
            end if;
         end if;
      end Row;

      File : Ada.Text_IO.File_Type;
   begin
      Failures := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/exact.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then (Field (Line, 1) = "write_summary"
                        or else Field (Line, 1) = "write_markdown")
              and then Field (Line, 2) = Type_Name
            then
               Row (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check
        (Rows = 16, Type_Name & " write_summary and write_markdown rows:" & Natural'Image (Rows));
      return Failures;
   end Replay;

   function Replay_F is new
     Replay
       (Float,
        Ricemath_Verify.Single,
        Ricemath_Verify.Single_Tolerance,
        Ricemath_Verify.Single_Score,
        Ricemath_Verify.Single_Report.Write_Markdown,
        "f32");
   function Replay_D is new
     Replay
       (Long_Float,
        Ricemath_Verify.Double,
        Ricemath_Verify.Double_Tolerance,
        Ricemath_Verify.Double_Score,
        Ricemath_Verify.Double_Report.Write_Markdown,
        "f64");

   function Replay_Float return Natural
   is (Replay_F);
   function Replay_Long_Float return Natural
   is (Replay_D);

   function Wrong_Inputs return Natural is
      use Ricemath_Verify.Double_Score;
      use Ricemath_Verify.Double_Tolerance;
      use Ricemath_Verify.Histograms;
      Unit : constant Axis := (Kind => Linear, Lo => 0.0, Hi => 1.0);
      H    : Histogram (2, 4);
      Sc   : Score (1, 2, 4);
   begin
      Failures := 0;
      Check (Init (H, Unit).Ok, "histogram");
      Check
        (not Init (Sc, [Tolerance'(Kind => Abs_Rel, Abs_Bound => -1.0, Rel_Bound => 0.0)], H).Ok,
         "score with a negative bound");
      Check (Init (Sc, [Ulps_Tier (0)], H).Ok, "score");
      Add (Sc, 3, 0.5, 1.0, 1.0);
      Add (Sc, 4, 0.5, 1.0, 2.0);
      Add (Sc, 5, 0.5, 1.0, Long_Float'Last);
      Check (Sc.Cases = 3 and then Sc.Passed (1) = 1 and then Sc.Failed = 2, "counts");
      Check
        (Sc.Has_Max_Ulps and then Sc.Max_Ulps_Case = 5,
         "largest ULP distance is the first largest");
      Check
        (Write_Summary (Sc)'Length > 0 and then Write_Summary (Sc) (1 .. 8) = "cases=3;",
         "summary text");
      return Failures;
   end Wrong_Inputs;

end Score_Checks;
