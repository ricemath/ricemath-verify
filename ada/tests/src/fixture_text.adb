with Ada.Characters.Latin_1;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;

package body Fixture_Text is

   use Ricemath_Verify.Errors;

   function Fixture_Dir return String
   is (if Ada.Environment_Variables.Exists ("RICEMATH_FIXTURES")
       then Ada.Environment_Variables.Value ("RICEMATH_FIXTURES")
       else "../../tests/fixtures");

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

   function Count (Text : String; Sep : Character) return Positive is
      N : Positive := 1;
   begin
      for C of Text loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count;

   function Field (Line : String; N : Positive) return String
   is (Item (Line, Ada.Characters.Latin_1.HT, N));

   function Hex (Token : String) return Interfaces.Unsigned_64
   is (Interfaces.Unsigned_64'Value ("16#" & Token (Token'First + 2 .. Token'Last) & "#"));

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   function Token (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when No_Value      => "NoValue",
         when Format        => "Format:" & Trim (Natural'Image (E.Line)),
         when Io            => "Io");

   function Unescape (S : String) return String is
      use Ada.Strings.Unbounded;
      Result : Unbounded_String;
      I      : Natural := S'First;
   begin
      while I <= S'Last loop
         if S (I) = '\' and then I < S'Last and then S (I + 1) = 'n' then
            Append (Result, Ada.Characters.Latin_1.LF);
            I := I + 2;
         elsif S (I) = '\' and then I < S'Last and then S (I + 1) = 'r' then
            Append (Result, Ada.Characters.Latin_1.CR);
            I := I + 2;
         elsif S (I) = '\' and then I < S'Last and then S (I + 1) = 't' then
            Append (Result, Ada.Characters.Latin_1.HT);
            I := I + 2;
         elsif S (I) = '\' and then I < S'Last and then S (I + 1) = '\' then
            Append (Result, '\');
            I := I + 2;
         else
            Append (Result, S (I));
            I := I + 1;
         end if;
      end loop;
      return To_String (Result);
   end Unescape;

end Fixture_Text;
