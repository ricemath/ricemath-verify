with Interfaces;
with Ricemath_Verify.Errors;

--  The functions of src/field.rs: parse_f64, parse_f32, Expect, parse_expect, list and
--  write_repr_f64.

package Ricemath_Verify.Fields is

   use Ricemath_Verify.Errors;

   type F64_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Long_Float;

         when False =>
            Failure : Error;
      end case;
   end record;

   type F32_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Float;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Decimal text of the grammar of Rust: sign, digits with a point, exponent, inf, infinity, nan.
   function Parse_F64 (Text : String) return F64_Result;
   function Parse_F32 (Text : String) return F32_Result;

   type Expect_Kind is (Value, No_Value, Invalid_Input, Format, Io);

   --  An expectation token of a fixture: Name for Invalid_Input, Line for Format.
   type Expect (Kind : Expect_Kind := Value) is record
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when Format =>
            Line : Interfaces.Unsigned_64;

         when others =>
            null;
      end case;
   end record;

   type Expect_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Item : Expect;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Parse_Expect (Text : String) return Expect_Result;

   --  A list of items separated by a comma or a semicolon. "-" is the empty list.
   type List_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Count : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;

   function List (Text : String; Separator : Character) return List_Result;

   --  The item N (from 1) of a list that List accepted; empty when N is out of range.
   function List_Item
     (Text : String; Separator : Character; N : Positive) return String;

   --  The text of a binary64 as in Python repr: the shortest text that reads back to X.
   function Write_Repr_F64 (X : Long_Float) return String;

end Ricemath_Verify.Fields;
