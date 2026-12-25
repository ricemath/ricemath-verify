with Ada.Characters.Latin_1;
with Ada.Streams.Stream_IO;
with Interfaces;

package body Ricemath_Verify.Tables is

   use Ada.Strings.Unbounded;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   --  The line that starts at Start: its place without the line feed and without one carriage
   --  return, and the place after the line feed. Start must not be after the end of the text.
   procedure Next_Line
     (Text : String; Start : Integer; First, Last, After : out Integer)
   is
      I : Integer := Start;
   begin
      while I <= Text'Last and then Text (I) /= Ada.Characters.Latin_1.LF loop
         I := I + 1;
      end loop;
      First := Start;
      Last := I - 1;
      After := I + 1;
      if Last >= First and then Text (Last) = Ada.Characters.Latin_1.CR then
         Last := Last - 1;
      end if;
   end Next_Line;

   function Is_Comment (Text : String; First, Last : Integer) return Boolean
   is (Last >= First and then Text (First) = '#');

   function Format_Failure (Line : Positive; Reason : String) return Error
   is (Kind => Format, Line => Line, Format_Reason => To_Text (Reason));

   --  The count of fields of a line, separated by tabs.
   function Fields_In (Text : String; First, Last : Integer) return Positive is
      N : Positive := 1;
   begin
      for I in First .. Last loop
         if Text (I) = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Fields_In;

   function Field_Slice
     (Text : String; First, Last : Integer; Index : Natural) return Slice
   is
      Start : Integer := First;
      Seen  : Natural := 0;
   begin
      for I in First .. Last loop
         if Text (I) = Tab then
            if Seen = Index then
               return (Found => True, First => Start, Last => I - 1);
            end if;
            Seen := Seen + 1;
            Start := I + 1;
         end if;
      end loop;
      return
        (if Seen = Index
         then (Found => True, First => Start, Last => Last)
         else (Found => False));
   end Field_Slice;

   function Parse_Table (Text : String) return Table_Result is
      Pos         : Integer := Text'First;
      Line_Number : Natural := 0;
      First       : Integer;
      Last        : Integer;
      After       : Integer;
      Result      : Table;
   begin
      loop
         if Pos > Text'Last then
            return
              (Ok      => False,
               Failure =>
                 Format_Failure (Line_Number + 1, "missing column line"));
         end if;
         Next_Line (Text, Pos, First, Last, After);
         Line_Number := Line_Number + 1;
         Pos := After;
         exit when not Is_Comment (Text, First, Last);
      end loop;
      Result.Column_Line := Line_Number;
      Result.Columns_First := First;
      Result.Columns_Last := Last;
      Result.Body_Start := After;
      Result.Width := Fields_In (Text, First, Last);
      for Index in 0 .. Result.Width - 1 loop
         declare
            Name : constant Slice := Field_Slice (Text, First, Last, Index);
         begin
            if Name.Last < Name.First then
               return
                 (Ok      => False,
                  Failure =>
                    Format_Failure
                      (Line_Number, "empty or repeated column name"));
            end if;
            for Prior in 0 .. Index - 1 loop
               declare
                  Other : constant Slice :=
                    Field_Slice (Text, First, Last, Prior);
               begin
                  if Text (Other.First .. Other.Last)
                    = Text (Name.First .. Name.Last)
                  then
                     return
                       (Ok      => False,
                        Failure =>
                          Format_Failure
                            (Line_Number, "empty or repeated column name"));
                  end if;
               end;
            end loop;
         end;
      end loop;
      while Pos <= Text'Last loop
         Next_Line (Text, Pos, First, Last, After);
         Line_Number := Line_Number + 1;
         Pos := After;
         if not Is_Comment (Text, First, Last) then
            if Last < First
              or else Fields_In (Text, First, Last) /= Result.Width
            then
               return
                 (Ok      => False,
                  Failure =>
                    Format_Failure
                      (Line_Number, "empty record or wrong field count"));
            end if;
            Result.Count := Result.Count + 1;
         end if;
      end loop;
      return (Ok => True, Value => Result);
   end Parse_Table;

   function Header_Lines (T : Table) return Natural
   is (T.Column_Line - 1);

   function Column_Count (T : Table) return Natural
   is (T.Width);

   function Column
     (Text : String; T : Table; Name : String) return Column_Result is
   begin
      for Index in 0 .. T.Width - 1 loop
         declare
            S : constant Slice :=
              Field_Slice (Text, T.Columns_First, T.Columns_Last, Index);
         begin
            if Text (S.First .. S.Last) = Name then
               return (Found => True, Index => Index);
            end if;
         end;
      end loop;
      return (Found => False);
   end Column;

   function Column_Name
     (Text : String; T : Table; Index : Natural) return Slice
   is (Field_Slice (Text, T.Columns_First, T.Columns_Last, Index));

   function Record_Count (T : Table) return Natural
   is (T.Count);

   --  The first record that is not a comment, from the line Line of the place Start.
   function Record_From
     (Text : String; Start : Integer; Line : Natural) return Table_Record
   is
      Pos         : Integer := Start;
      Line_Number : Natural := Line;
      First       : Integer;
      Last        : Integer;
      After       : Integer;
   begin
      while Pos <= Text'Last loop
         Next_Line (Text, Pos, First, Last, After);
         Line_Number := Line_Number + 1;
         Pos := After;
         if not Is_Comment (Text, First, Last) then
            return
              (Line       => Line_Number,
               First      => First,
               Last       => Last,
               Next_Start => After);
         end if;
      end loop;
      return (Line => 0, First => 1, Last => 0, Next_Start => Text'Last + 1);
   end Record_From;

   function First_Record (Text : String; T : Table) return Table_Record
   is (Record_From (Text, T.Body_Start, T.Column_Line));

   function Next_Record
     (Text : String; Previous : Table_Record) return Table_Record
   is (if Previous.Line = 0
       then Previous
       else Record_From (Text, Previous.Next_Start, Previous.Line));

   function Field
     (Text : String; R : Table_Record; Index : Natural) return Slice
   is (if R.Line = 0
       then (Found => False)
       else Field_Slice (Text, R.First, R.Last, Index));

   function Get
     (Text : String; T : Table; R : Table_Record; Name : String) return Slice
   is
      C : constant Column_Result := Column (Text, T, Name);
   begin
      return (if C.Found then Field (Text, R, C.Index) else (Found => False));
   end Get;

   --  True when the bytes are well formed UTF-8.
   function Is_Utf_8 (Data : String) return Boolean is
      use Interfaces;
      I : Integer := Data'First;

      function Byte (K : Integer) return Unsigned_32
      is (Unsigned_32 (Character'Pos (Data (K))));

      function Continuation (K : Integer) return Boolean
      is (K <= Data'Last and then (Byte (K) and 16#C0#) = 16#80#);
   begin
      while I <= Data'Last loop
         declare
            B : constant Unsigned_32 := Byte (I);
         begin
            if B < 16#80# then
               I := I + 1;
            elsif B in 16#C2# .. 16#DF# then
               if not Continuation (I + 1) then
                  return False;
               end if;
               I := I + 2;
            elsif B in 16#E0# .. 16#EF# then
               if not (Continuation (I + 1) and then Continuation (I + 2)) then
                  return False;
               end if;
               declare
                  Code : constant Unsigned_32 :=
                    Shift_Left (B and 16#0F#, 12)
                    or Shift_Left (Byte (I + 1) and 16#3F#, 6)
                    or (Byte (I + 2) and 16#3F#);
               begin
                  if Code < 16#800# or else Code in 16#D800# .. 16#DFFF# then
                     return False;
                  end if;
               end;
               I := I + 3;
            elsif B in 16#F0# .. 16#F4# then
               if not (Continuation (I + 1)
                       and then Continuation (I + 2)
                       and then Continuation (I + 3))
               then
                  return False;
               end if;
               declare
                  Code : constant Unsigned_32 :=
                    Shift_Left (B and 16#07#, 18)
                    or Shift_Left (Byte (I + 1) and 16#3F#, 12)
                    or Shift_Left (Byte (I + 2) and 16#3F#, 6)
                    or (Byte (I + 3) and 16#3F#);
               begin
                  if Code < 16#1_0000# or else Code > 16#10_FFFF# then
                     return False;
                  end if;
               end;
               I := I + 4;
            else
               return False;
            end if;
         end;
      end loop;
      return True;
   end Is_Utf_8;

   function Read_File (Path : String) return File_Result is
      use Ada.Streams.Stream_IO;
      File : File_Type;
   begin
      Open (File, In_File, Path);
      declare
         Size : constant Natural :=
           Natural (Ada.Streams.Stream_IO.Size (File));
         Data : String (1 .. Size);
      begin
         String'Read (Stream (File), Data);
         Close (File);
         if not Is_Utf_8 (Data) then
            return
              (Ok      => False,
               Failure =>
                 (Kind => Io, Io_Reason => To_Text ("the file is not UTF-8")));
         end if;
         return (Ok => True, Content => To_Unbounded_String (Data));
      end;
   exception
      when others =>
         --  A missing file, a directory or an unreadable file: the reason is the same.
         if Is_Open (File) then
            Close (File);
         end if;
         return
           (Ok      => False,
            Failure =>
              (Kind      => Io,
               Io_Reason => To_Text ("the file could not be read")));
   end Read_File;

end Ricemath_Verify.Tables;
