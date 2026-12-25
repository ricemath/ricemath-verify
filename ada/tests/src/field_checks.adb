with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;
with Fixture_Text;
with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Fields;

package body Field_Checks is

   use Interfaces;
   use Fixture_Text;
   use Ricemath_Verify.Errors;
   use Ricemath_Verify.Fields;

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; Label : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: " & Label);
      end if;
   end Check;

   function Expect_Token (E : Expect) return String
   is (case E.Kind is
         when Value         => "value",
         when No_Value      => "NoValue",
         when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when Format        => "Format:" & Trim (Unsigned_64'Image (E.Line)),
         when Io            => "Io");

   function Replay return Natural is
      Rows : Natural := 0;
      File : Ada.Text_IO.File_Type;
   begin
      Failures := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/exact.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Fn    : constant String := (if Line'Length > 0 then Field (Line, 1) else "");
            Args  : constant String := Unescape (Field (Line, 3));
            Err   : constant String := Field (Line, 4);
            Want  : constant String := Field (Line, 5);
            Label : constant String := Fn & " " & Args;
         begin
            if Fn = "parse_f64" then
               Rows := Rows + 1;
               declare
                  R : constant F64_Result := Parse_F64 (Args);
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                  else
                     Check
                       (R.Ok
                        and then (if Want = "nan"
                                  then R.Value /= R.Value
                                  else Ricemath_Verify.Bit_Conv.To_Bits (R.Value) = Hex (Want)),
                        Label & " want " & Want);
                  end if;
               end;
            elsif Fn = "parse_f32" then
               Rows := Rows + 1;
               declare
                  R : constant F32_Result := Parse_F32 (Args);
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                  else
                     Check
                       (R.Ok
                        and then (if Want = "nan"
                                  then R.Value /= R.Value
                                  else Ricemath_Verify.Bit_Conv.To_Bits (R.Value) = Hex (Want)),
                        Label & " want " & Want);
                  end if;
               end;
            elsif Fn = "parse_expect" then
               Rows := Rows + 1;
               declare
                  R : constant Expect_Result := Parse_Expect (Args);
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                  else
                     Check (R.Ok and then Expect_Token (R.Item) = Want, Label & " want " & Want);
                  end if;
               end;
            elsif Fn = "list" then
               Rows := Rows + 1;
               declare
                  Separator : constant Character := Args (Args'First);
                  Text      : constant String := Args (Args'First + 2 .. Args'Last);
                  R         : constant List_Result := List (Text, Separator);
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                  elsif R.Ok then
                     declare
                        use Ada.Strings.Unbounded;
                        Joined : Unbounded_String :=
                          To_Unbounded_String (Trim (Natural'Image (R.Count)) & ":");
                     begin
                        for I in 1 .. R.Count loop
                           Append
                             (Joined, (if I > 1 then "|" else "") & List_Item (Text, Separator, I));
                        end loop;
                        Check (To_String (Joined) = Want, Label & " want " & Want);
                     end;
                  else
                     Check (False, Label & " unexpected " & Message (R.Failure));
                  end if;
               end;
            elsif Fn = "write_repr_f64" then
               Rows := Rows + 1;
               Check
                 (Write_Repr_F64 (Ricemath_Verify.Bit_Conv.From_Bits (Hex (Args))) = Want,
                  Label & " want " & Want);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Rows > 250, "field replayed too few rows:" & Natural'Image (Rows));
      Ada.Text_IO.Put_Line ("field rows replayed:" & Natural'Image (Rows));
      return Failures;
   end Replay;

   function Wrong_Inputs return Natural is
   begin
      Failures := 0;
      Check (not Parse_F64 ("").Ok, "parse_f64 empty");
      Check (not Parse_F64 ("1e").Ok and then not Parse_F64 ("0x10").Ok, "parse_f64 bad text");
      Check
        (Message (Parse_F64 ("a").Failure) = "invalid input text: invalid f64 text",
         "parse_f64 text of the error");
      Check
        (Message (Parse_F32 ("a").Failure) = "invalid input text: invalid f32 text",
         "parse_f32 text of the error");
      Check (not Parse_F32 (" 1").Ok, "parse_f32 blank");
      Check
        (Parse_F32 ("1e39").Ok and then Parse_F32 ("1e39").Value > Float'Last, "parse_f32 over");
      Check (not Parse_Expect ("value").Ok, "parse_expect word");
      Check (not Parse_Expect ("Format:0").Ok, "parse_expect line 0");
      Check (not List ("a,,b", ',').Ok, "list empty item");
      Check (not List ("a b", ' ').Ok, "list separator");
      Check
        (Write_Repr_F64 (0.5) = "0.5" and then Write_Repr_F64 (-0.0) = "-0.0",
         "repr half and zero");
      Check
        (Write_Repr_F64 (1.0E16) = "1e+16" and then Write_Repr_F64 (100.0) = "100.0",
         "repr exponent form");
      return Failures;
   end Wrong_Inputs;

end Field_Checks;
