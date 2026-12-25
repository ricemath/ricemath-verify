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

end Hist_Checks;
