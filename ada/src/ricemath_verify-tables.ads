with Ada.Strings.Unbounded;
with Ricemath_Verify.Errors;

--  The functions of src/table.rs: Table, Records, Record, parse_table and read_file. A table does
--  not own the text: every subprogram takes the text that Parse_Table checked.

package Ricemath_Verify.Tables is

   use Ricemath_Verify.Errors;

   type Table is record
      --  The line number (from 1) of the column line, and its place in the text.
      Column_Line   : Positive := 1;
      Columns_First : Integer := 1;
      Columns_Last  : Integer := 0;
      Width         : Natural := 0;
      Count         : Natural := 0;
      --  The place of the first line after the column line.
      Body_Start    : Integer := 1;
   end record;

   type Table_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Table;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  A record of the table: Line is 0 when there is none.
   type Table_Record is record
      Line       : Natural := 0;
      First      : Integer := 1;
      Last       : Integer := 0;
      Next_Start : Integer := 1;
   end record;

   --  A part of the text; Found is False when the item does not exist.
   type Slice (Found : Boolean := False) is record
      case Found is
         when True =>
            First : Integer;
            Last  : Integer;

         when False =>
            null;
      end case;
   end record;

   function Parse_Table (Text : String) return Table_Result;

   --  The count of comment lines before the column line.
   function Header_Lines (T : Table) return Natural;

   function Column_Count (T : Table) return Natural;

   --  The position (from 0) of a column; Found is False for an unknown name.
   type Column_Result (Found : Boolean := False) is record
      case Found is
         when True =>
            Index : Natural;

         when False =>
            null;
      end case;
   end record;

   function Column
     (Text : String; T : Table; Name : String) return Column_Result;

   function Column_Name
     (Text : String; T : Table; Index : Natural) return Slice;

   function Record_Count (T : Table) return Natural;

   --  The first record, and the record after Previous; Line is 0 after the last.
   function First_Record (Text : String; T : Table) return Table_Record;
   function Next_Record
     (Text : String; Previous : Table_Record) return Table_Record;

   function Field
     (Text : String; R : Table_Record; Index : Natural) return Slice;

   function Get
     (Text : String; T : Table; R : Table_Record; Name : String) return Slice;

   function Image (Text : String; S : Slice) return String
   is (if S.Found then Text (S.First .. S.Last) else "");

   type File_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Content : Ada.Strings.Unbounded.Unbounded_String;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The text of a file; Io when it cannot be read or is not UTF-8.
   function Read_File (Path : String) return File_Result;

end Ricemath_Verify.Tables;
