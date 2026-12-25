with Ada.Characters.Latin_1;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Histograms;

package body Hist_Checks is

   use Interfaces;
   use Ricemath_Verify.Errors;
   use Ricemath_Verify.Histograms;

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; Label : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: " & Label);
      end if;
   end Check;

   function Fixture_Dir return String
   is (if Ada.Environment_Variables.Exists ("RICEMATH_FIXTURES")
       then Ada.Environment_Variables.Value ("RICEMATH_FIXTURES")
       else "../../tests/fixtures");

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   function Item (Text : String; Sep : Character; N : Positive) return String is
      Start : Positive := Text'First;
      Seen  : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            if Seen = N then
               return Text (Start .. I - 1);
            end if;
            Seen := Seen + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Seen = N then Text (Start .. Text'Last) else "");
   end Item;

   function Field (Line : String; N : Positive) return String
   is (Item (Line, Ada.Characters.Latin_1.HT, N));

   function Hex (Token : String) return Unsigned_64
   is (Unsigned_64'Value ("16#" & Token (Token'First + 2 .. Token'Last) & "#"));

   function Real (Token : String) return Long_Float
   is (Ricemath_Verify.Bit_Conv.From_Bits (Hex (Token)));

   function Token (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when No_Value      => "NoValue",
         when Format        => "Format",
         when Io            => "Io");

   function Image (V : X_Bin_Value) return String
   is (case V.Kind is
         when Bin   => "bin:" & Trim (Natural'Image (V.Index)),
         when Under => "under",
         when Over  => "over",
         when Nan   => "nan");

   function Replay return Natural is
      Rows : Natural := 0;
      File : Ada.Text_IO.File_Type;
   begin
      Failures := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/exact.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Fn    : constant String := Field (Line, 1);
            Args  : constant String := Field (Line, 3);
            Err   : constant String := Field (Line, 4);
            Want  : constant String := Field (Line, 5);
            Label : constant String := Fn & " " & Args;
         begin
            if Fn = "x_bin" then
               Rows := Rows + 1;
               declare
                  A : constant Axis :=
                    (Kind => (if Item (Args, ',', 1) = "log10" then Log10 else Linear),
                     Lo   => Real (Item (Args, ',', 2)),
                     Hi   => Real (Item (Args, ',', 3)));
                  R : constant X_Bin_Result :=
                    X_Bin (A, Natural'Value (Item (Args, ',', 4)), Real (Item (Args, ',', 5)));
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                  else
                     Check (R.Ok and then Image (R.Value) = Want, Label & " want " & Want);
                  end if;
               end;
            elsif Fn = "error_bin" then
               Rows := Rows + 1;
               declare
                  Text : constant String := Item (Args, ',', 2);
                  D    : constant Distance :=
                    (if Text = "none"
                     then (Has_Value => False)
                     else (Has_Value => True, Value => Unsigned_64'Value (Text)));
                  R    : constant Error_Bin_Result :=
                    Error_Bin (Natural'Value (Item (Args, ',', 1)), D);
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                  else
                     Check
                       (R.Ok and then Trim (Natural'Image (R.Index)) = Want,
                        Label & " want " & Want);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Rows > 900, "histogram replayed too few rows:" & Natural'Image (Rows));
      Ada.Text_IO.Put_Line ("histogram rows replayed:" & Natural'Image (Rows));
      return Failures;
   end Replay;

   function Wrong_Inputs return Natural is
      Unit : constant Axis := (Kind => Linear, Lo => 0.0, Hi => 1.0);
      None : constant Distance := (Has_Value => False);
      H    : Histogram (2, 4);
   begin
      Failures := 0;
      Check (not X_Bin (Unit, 0, 0.5).Ok, "x_bin zero bins");
      Check (not X_Bin (Unit, 65_537, 0.5).Ok, "x_bin too many bins");
      Check (not X_Bin ((Kind => Log10, Lo => 0.0, Hi => 1.0), 2, 0.5).Ok, "x_bin log of zero");
      Check (not X_Bin ((Kind => Linear, Lo => 1.0, Hi => 1.0), 2, 0.5).Ok, "x_bin empty axis");
      Check (X_Bin (Unit, 2, 0.5).Value.Kind = Bin, "x_bin middle");
      Check (X_Bin (Unit, 2, 1.0).Value.Index = 1, "x_bin upper end");
      Check (X_Bin (Unit, 2, 2.0).Value.Kind = Over, "x_bin over");
      Check (not Error_Bin (2, None).Ok and then not Error_Bin (67, None).Ok, "error_bin range");
      Check (Error_Bin (4, None).Index = 3, "error_bin none is the last bin");
      Check (Error_Bin (4, (Has_Value => True, Value => 1_000)).Index = 2, "error_bin capped");
      Check (not Init (H, (Kind => Linear, Lo => 2.0, Hi => 1.0)).Ok, "init bad axis");
      Check (Init (H, Unit).Ok, "init");
      Add (H, 0.25, (Has_Value => True, Value => 0));
      Add (H, 0.25, (Has_Value => True, Value => 1));
      Add (H, 0.75, None);
      Add (H, -1.0, None);
      Add (H, 2.0, None);
      Add (H, Real ("0x7ff0000000000000"), None);
      Check (Cell (H, 0, 0) = 1 and then Cell (H, 0, 1) = 1, "add cells");
      Check (Cell (H, 1, 3) = 1 and then Cell (H, 5, 5) = 0, "add last bin, outside cell");
      Check (H.Under = 1 and then H.Over = 2, "add under and over");
      return Failures;
   end Wrong_Inputs;

   function Data_Dir return String
   is (if Ada.Environment_Variables.Exists ("RICEMATH_DATA")
       then Ada.Environment_Variables.Value ("RICEMATH_DATA")
       else "../../tests/data");

   --  Cases "x:ulps,x:ulps" as in tests/data/histogram_merge.tsv; "-" is no case.
   procedure Fill (H : in out Histogram; Cases : String) is
      N : Natural := 0;
   begin
      if Cases = "-" then
         return;
      end if;
      loop
         N := N + 1;
         declare
            Pair : constant String := Item (Cases, ',', N);
            X    : constant String := Item (Pair, ':', 1);
            D    : constant String := Item (Pair, ':', 2);
         begin
            exit when Pair = "";
            Add
              (H,
               (if X = "nan" then Real ("0x7ff8000000000000") else Long_Float'Value (X)),
               (if D = "none"
                then (Has_Value => False)
                else (Has_Value => True, Value => Unsigned_64'Value (D))));
         end;
      end loop;
   end Fill;

   function Counts (H : Histogram) return String is
      Text : String (1 .. 4096);
      Last : Natural := 0;

      procedure Put (V : Unsigned_64) is
         S : constant String := (if Last = 0 then "" else ",") & Trim (Unsigned_64'Image (V));
      begin
         Text (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Put;
   begin
      for I in 0 .. 3 loop
         for J in 0 .. 7 loop
            Put (Cell (H, I, J));
         end loop;
      end loop;
      Put (H.Under);
      Put (H.Over);
      Put (H.Not_A_Num);
      return Text (1 .. Last);
   end Counts;

   function Merge_Replay return Natural is
      Rows : array (1 .. 3) of Natural := [others => 0];
      File : Ada.Text_IO.File_Type;
   begin
      Failures := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_Dir & "/histogram_merge.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Fn    : constant String := Field (Line, 1);
            Args  : constant String := Field (Line, 3);
            Err   : constant String := Field (Line, 4);
            Want  : constant String := Field (Line, 5);
            A     : constant String := Item (Args, '|', 1);
            B     : constant String := Item (Args, '|', 2);
            Unit  : constant Axis := (Kind => Linear, Lo => 0.0, Hi => 4.0);
            Wide  : constant Axis := (Kind => Linear, Lo => 0.0, Hi => 8.0);
            H     : Histogram (4, 8);
            Other : Histogram (4, 8);
            Label : constant String := Line;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' and then Fn /= "function" then
               Check (Init (H, Unit).Ok, "init " & Label);
               Fill (H, A);
               if Fn = "merge_histograms" then
                  Rows (1) := Rows (1) + 1;
                  Check (Init (Other, (if Err = "-" then Unit else Wide)).Ok, "init " & Label);
                  Fill (Other, B);
                  declare
                     R      : constant Status := Merge_Histograms (H, Other);
                     Before : constant String := Counts (H);
                  begin
                     if Err /= "-" then
                        Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                        declare
                           Same : Histogram (4, 8);
                        begin
                           Check (Init (Same, Unit).Ok, "init " & Label);
                           Fill (Same, A);
                           Check (Before = Counts (Same), Label & " changed before the error");
                        end;
                     else
                        Check (R.Ok and then Before = Want, Label & " want " & Want);
                     end if;
                  end;
               elsif Fn = "histogram_total" then
                  Rows (2) := Rows (2) + 1;
                  Check (Trim (Unsigned_64'Image (Histogram_Total (H))) = Want, Label & " want " & Want);
               elsif Fn = "error_quantile" then
                  Rows (3) := Rows (3) + 1;
                  declare
                     R : constant Quantile_Result :=
                       Error_Quantile
                         (H,
                          Unsigned_64'Value (Item (B, '/', 1)),
                          Unsigned_64'Value (Item (B, '/', 2)));
                  begin
                     if Err /= "-" then
                        Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                     else
                        Check
                          (R.Ok
                           and then
                             (if R.Present then Trim (Natural'Image (R.Index)) else "none") = Want,
                           Label & " want " & Want);
                     end if;
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Rows = [10, 8, 20], "merge replay row counts");
      return Failures;
   end Merge_Replay;

   function Merge_Wrong_Inputs return Natural is
      Unit : constant Axis := (Kind => Linear, Lo => 0.0, Hi => 1.0);
      Last : constant Distance := (Has_Value => False);
      A, B : Histogram (2, 4);
      C    : Histogram (3, 4);
   begin
      Failures := 0;
      Check (Init (A, Unit).Ok and then Init (B, Unit).Ok and then Init (C, Unit).Ok, "init");
      Check (Error_Quantile (A, 1, 0).Failure.Kind = Invalid_Input, "error_quantile den zero");
      Check (not Error_Quantile (A, 2, 1).Ok, "error_quantile num above den");
      Check (not Error_Quantile (A, 0, 1).Present, "error_quantile of no cases");
      Check (not Merge_Histograms (A, C).Ok, "merge unequal dimensions");
      Check (Init (B, (Kind => Linear, Lo => 0.0, Hi => 2.0)).Ok, "init");
      Check (not Merge_Histograms (A, B).Ok, "merge unequal axes");
      Check (Init (B, Unit).Ok, "init");
      A.Cells (1, 1) := Unsigned_64'Last - 1;
      A.Under := 1;
      Add (B, 0.1, (Has_Value => True, Value => 0));
      Add (B, 0.1, (Has_Value => True, Value => 0));
      Add (B, 0.1, (Has_Value => True, Value => 0));
      B.Under := Unsigned_64'Last;
      Check (Merge_Histograms (A, B).Ok, "merge saturating");
      Check (Cell (A, 0, 0) = Unsigned_64'Last and then A.Under = Unsigned_64'Last, "merge saturates");
      Check (Histogram_Total (A) = Unsigned_64'Last, "total saturates");
      Check (Last.Has_Value = False, "no distance");
      return Failures;
   end Merge_Wrong_Inputs;

end Hist_Checks;
