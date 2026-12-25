with Ada.Characters.Latin_1;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Text;
with Ricemath_Verify.Tables;

package body Table_Checks is

   use Fixture_Text;
   use Ricemath_Verify.Tables;

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; Label : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: " & Label);
      end if;
   end Check;

   function Summary (Text : String; T : Table) return String is
      First : constant Table_Record := First_Record (Text, T);
      Last  : Table_Record := First;
      Next  : Table_Record := First;
      Cells : Ada.Strings.Unbounded.Unbounded_String;
   begin
      while Next.Line /= 0 loop
         Last := Next;
         Next := Next_Record (Text, Last);
      end loop;
      if First.Line = 0 then
         Cells := Ada.Strings.Unbounded.To_Unbounded_String ("-");
      else
         for I in 0 .. Column_Count (T) - 1 loop
            Ada.Strings.Unbounded.Append
              (Cells, (if I > 0 then "|" else "") & Image (Text, Field (Text, First, I)));
         end loop;
      end if;
      return
        "columns="
        & Trim (Natural'Image (Column_Count (T)))
        & ";header="
        & Trim (Natural'Image (Header_Lines (T)))
        & ";records="
        & Trim (Natural'Image (Record_Count (T)))
        & ";lines="
        & (if First.Line = 0
           then "-"
           else Trim (Natural'Image (First.Line)) & "," & Trim (Natural'Image (Last.Line)))
        & ";first="
        & Ada.Strings.Unbounded.To_String (Cells);
   end Summary;

   function Replay return Natural is
      Rows : Natural := 0;
      File : Ada.Text_IO.File_Type;
   begin
      Failures := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/exact.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Fn   : constant String := (if Line'Length > 0 then Field (Line, 1) else "");
            Raw  : constant String := Field (Line, 3);
            Err  : constant String := Field (Line, 4);
            Want : constant String := Field (Line, 5);
         begin
            if Fn = "parse_table" then
               Rows := Rows + 1;
               declare
                  Text : constant String := Unescape (Raw);
                  R    : constant Table_Result := Parse_Table (Text);
               begin
                  if Err /= "-" then
                     Check
                       (not R.Ok and then Token (R.Failure) = Err,
                        "parse_table " & Raw & " want " & Err);
                  else
                     Check
                       (R.Ok and then Summary (Text, R.Value) = Unescape (Want),
                        "parse_table " & Raw & " want " & Want);
                  end if;
               end;
            elsif Fn = "read_file" then
               Rows := Rows + 1;
               declare
                  R : constant File_Result := Read_File (Fixture_Dir & "/../../" & Raw);
               begin
                  if Err /= "-" then
                     Check (not R.Ok and then Token (R.Failure) = Err, "read_file " & Raw);
                  elsif R.Ok then
                     declare
                        Content : constant String := Ada.Strings.Unbounded.To_String (R.Content);
                        Lines   : Natural := 0;
                     begin
                        for C of Content loop
                           if C = Ada.Characters.Latin_1.LF then
                              Lines := Lines + 1;
                           end if;
                        end loop;
                        Check
                          ("bytes="
                           & Trim (Natural'Image (Content'Length))
                           & ";lines="
                           & Trim (Natural'Image (Lines))
                           = Want,
                           "read_file " & Raw & " want " & Want);
                     end;
                  else
                     Check (False, "read_file " & Raw & " unexpected failure");
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Rows = 24, "table rows replayed:" & Natural'Image (Rows));
      return Failures;
   end Replay;

   function Wrong_Inputs return Natural is
      Text : constant String :=
        "a"
        & Ada.Characters.Latin_1.HT
        & "b"
        & Ada.Characters.Latin_1.LF
        & "1"
        & Ada.Characters.Latin_1.HT
        & "2"
        & Ada.Characters.Latin_1.LF;
      R    : constant Table_Result := Parse_Table (Text);
   begin
      Failures := 0;
      Check (not Parse_Table ("").Ok, "parse_table empty");
      Check (R.Ok and then Column (Text, R.Value, "b").Found, "column found");
      Check (R.Ok and then not Column (Text, R.Value, "c").Found, "column unknown");
      Check
        (R.Ok
         and then Image (Text, Get (Text, R.Value, First_Record (Text, R.Value), "b")) = "2"
         and then not Get (Text, R.Value, First_Record (Text, R.Value), "z").Found,
         "get by name");
      Check
        (R.Ok
         and then Image (Text, Column_Name (Text, R.Value, 1)) = "b"
         and then not Column_Name (Text, R.Value, 2).Found,
         "column name");
      Check (not Read_File ("no/such/file").Ok, "read_file missing");
      return Failures;
   end Wrong_Inputs;

end Table_Checks;
