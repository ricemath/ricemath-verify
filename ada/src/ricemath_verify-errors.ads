--  An error is a value, not an exception. Texts equal the Display texts of src/error.rs.

package Ricemath_Verify.Errors
  with SPARK_Mode, Pure
is

   Max_Text : constant := 96;

   --  A bounded text: Length characters of Data.
   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   type Error_Kind is (Invalid_Input, No_Value, Format, Io);

   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value =>
            No_Value_Reason : Text;

         when Format =>
            Line          : Natural := 1;
            Format_Reason : Text;

         when Io =>
            Io_Reason : Text;
      end case;
   end record;

   function Invalid (Name : String; Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function Not_Finite_Value return Error;

   --  The Display text of the Rust error.
   function Message (E : Error) return String;

end Ricemath_Verify.Errors;
