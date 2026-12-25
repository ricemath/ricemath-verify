with Interfaces;
with Ricemath_Verify.Errors;

--  Helpers of the tests that read the reference files.

package Fixture_Text is

   function Fixture_Dir return String;

   --  The Nth item (1 is the first) of Text separated by Sep; empty when there is none.
   function Item (Text : String; Sep : Character; N : Positive) return String;

   --  The number of items of Text separated by Sep.
   function Count (Text : String; Sep : Character) return Positive;

   --  The Nth tab separated field of a line.
   function Field (Line : String; N : Positive) return String;

   --  The value of a token 0x... of hexadecimal digits.
   function Hex (Token : String) return Interfaces.Unsigned_64;

   function Trim (S : String) return String;

   --  The token of an error: InvalidInput:name, NoValue, Format:line or Io.
   function Token (E : Ricemath_Verify.Errors.Error) return String;

   --  The text of a fixture result where \n stands for a line feed.
   function Unescape (S : String) return String;

end Fixture_Text;
