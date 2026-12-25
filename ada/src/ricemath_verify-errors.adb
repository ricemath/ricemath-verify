package body Ricemath_Verify.Errors
  with SPARK_Mode
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      for I in 1 .. S'Length loop
         pragma Loop_Invariant (Result.Length = S'Length);
         Result.Data (I) := S (S'First + (I - 1));
      end loop;
      return Result;
   end To_Text;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Image;

   function Invalid (Name : String; Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => To_Text (Name),
         Reason => To_Text (Reason));
   end Invalid;

   function Not_Finite_Value return Error is
   begin
      return
        (Kind            => No_Value,
         No_Value_Reason =>
           To_Text ("the result is not a finite value of the type"));
   end Not_Finite_Value;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when No_Value      =>
            return "no value: " & Image (E.No_Value_Reason);

         when Format        =>
            declare
               Digits_Text : constant String := Natural'Image (E.Line);
            begin
               return
                 "format error on line "
                 & Digits_Text (Digits_Text'First + 1 .. Digits_Text'Last)
                 & ": "
                 & Image (E.Format_Reason);
            end;

         when Io            =>
            return "input or output error: " & Image (E.Io_Reason);
      end case;
   end Message;

end Ricemath_Verify.Errors;
