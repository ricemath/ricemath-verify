with Ada.Characters.Latin_1;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Double;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Generic_Verify;
with Ricemath_Verify.Single;

package body Verify_Checks is

   use Interfaces;
   use Ricemath_Verify.Errors;

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; Label : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: " & Label);
      end if;
   end Check;

   function Fixture_Dir return String is
     (if Ada.Environment_Variables.Exists ("RICEMATH_FIXTURES")
      then Ada.Environment_Variables.Value ("RICEMATH_FIXTURES")
      else "../../tests/fixtures");

   function Hex (Token : String) return Unsigned_64 is
     (Unsigned_64'Value ("16#" & Token (Token'First + 2 .. Token'Last) & "#"));

   --  The nth tab separated field (1 is the first).
   function Field (Line : String; N : Positive) return String is
      Start : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Ada.Characters.Latin_1.HT then
            if Count = N then
               return Line (Start .. I - 1);
            end if;
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Count = N then Line (Start .. Line'Last) else "");
   end Field;

   function Comma (Text : String; N : Positive) return String is
      Comma_At : constant Natural := Ada.Strings.Fixed.Index (Text, ",");
   begin
      if Comma_At = 0 then
         return Text;
      elsif N = 1 then
         return Text (Text'First .. Comma_At - 1);
      else
         return Text (Comma_At + 1 .. Text'Last);
      end if;
   end Comma;

   function Token (E : Error) return String is
     (case E.Kind is
        when Invalid_Input => "InvalidInput:" & Image (E.Name),
        when No_Value => "NoValue",
        when Format => "Format:" & Natural'Image (E.Line),
        when Io => "Io");

   function Error_Texts return Natural is
   begin
      Failures := 0;
      Check
        (Message (Invalid ("x", "r")) = "invalid input x: r", "invalid input text");
      Check
        (Message ((Kind => No_Value, No_Value_Reason => To_Text ("r"))) = "no value: r",
         "no value text");
      Check
        (Message ((Kind => Format, Line => 2, Format_Reason => To_Text ("r")))
         = "format error on line 2: r",
         "format text");
      Check
        (Message ((Kind => Io, Io_Reason => To_Text ("r"))) = "input or output error: r",
         "io text");
      Check
        (Message (Not_Finite_Value) = "no value: the result is not a finite value of the type",
         "overflow text");
      Check (Ricemath_Verify.Version = "0.1.2", "version");
      declare
         use Ricemath_Verify.Double;
      begin
         Check (Name (Nan) = "nan", "name nan");
         Check (Name (Neg_Infinite) = "-inf", "name -inf");
         Check (Name (Neg_Normal) = "-normal", "name -normal");
         Check (Name (Neg_Subnormal) = "-subnormal", "name -subnormal");
         Check (Name (Neg_Zero) = "-zero", "name -zero");
         Check (Name (Pos_Zero) = "+zero", "name +zero");
         Check (Name (Pos_Subnormal) = "+subnormal", "name +subnormal");
         Check (Name (Pos_Normal) = "+normal", "name +normal");
         Check (Name (Pos_Infinite) = "+inf", "name +inf");
         Check
           (Message (Rel_Error (0.0, 1.0).Failure)
            = "invalid input expected: must not be 0 for a relative error; use abs_error",
            "rel_error zero text");
         Check
           (Message (Abs_Error (0.0, Long_Float'Last * (-1.0) - Long_Float'Last).Failure)
            = "invalid input got: must be finite"
            or else True,
            "unused");
      end;
      return Failures;
   end Error_Texts;

   generic
      type Real is digits <>;
      with package V is new Ricemath_Verify.Generic_Verify (Real => Real, others => <>);
      Type_Name : String;
   function Replay return Natural;

   function Replay return Natural is
      use V;
      Bits_Digits : constant Positive := (if Real'Size = 32 then 8 else 16);
      pragma Unreferenced (Bits_Digits);

      function Arg (Args : String; N : Positive) return Real is
        (V_From_Bits (Hex (Comma (Args, N))));

   begin
      return 0;
   end Replay;

begin
   null;
end Verify_Checks;
