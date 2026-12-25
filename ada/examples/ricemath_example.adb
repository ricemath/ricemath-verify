--  Example of the Ada package ricemath_verify: the main functions and one error.
--  The output of this program is the example block of docs/ada.md; the gate compares them.

with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Verify.Double;
with Ricemath_Verify.Errors;

procedure Ricemath_Example is

   use Ricemath_Verify.Double;

   procedure Put_Real (Label : String; X : Long_Float) is
   begin
      Ada.Text_IO.Put (Label & " ");
      Ada.Long_Float_Text_IO.Put (X, Fore => 1, Aft => 6, Exp => 0);
      Ada.Text_IO.New_Line;
   end Put_Real;

   Expected : constant Long_Float := 2.0;
   Got      : constant Long_Float := 2.5;
   A        : constant Real_Result := Abs_Error (Expected, Got);
   R        : constant Real_Result := Rel_Error (Expected, Got);
   D        : constant Distance_Result := Ulp_Distance (1.0, Long_Float'Succ (1.0));
   Inf      : Long_Float := Long_Float'Last;
begin
   Inf := Inf * 2.0;
   declare
      Bad : constant Real_Result := Abs_Error (Expected, Inf);
   begin
   Put_Real ("abs_error", A.Value);
   Put_Real ("rel_error", R.Value);
   Ada.Text_IO.Put_Line ("ulp_distance " & Ada.Strings.Fixed.Trim (Interfaces.Unsigned_64'Image (D.Value), Ada.Strings.Left));
   Ada.Text_IO.Put_Line ("class " & Name (Class (Got)));
   if Bad.Ok then
      Put_Real ("abs_error", Bad.Value);
   else
      Ada.Text_IO.Put_Line ("error " & Ricemath_Verify.Errors.Message (Bad.Failure));
   end if;
   end;
end Ricemath_Example;
