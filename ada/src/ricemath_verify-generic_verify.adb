with Ricemath_Verify.Bit_Conv;

package body Ricemath_Verify.Generic_Verify is

   use Interfaces;

   Fraction_Bits  : constant Natural := Real'Machine_Mantissa - 1;
   Exponent_Bits  : constant Natural := Real'Size - Fraction_Bits - 1;
   Exponent_Mask  : constant Unsigned_64 :=
     Shift_Left
       (Shift_Left (Unsigned_64'(1), Exponent_Bits) - 1, Fraction_Bits);
   Sign_Mask      : constant Unsigned_64 :=
     Shift_Left (Unsigned_64'(1), Real'Size - 1);
   Magnitude_Mask : constant Unsigned_64 := Sign_Mask - 1;

   function Magnitude (X : Real) return Unsigned_64
   is (To_Bits (X) and Magnitude_Mask);

   function Is_Negative (X : Real) return Boolean
   is ((To_Bits (X) and Sign_Mask) /= 0);

   function Is_Nan (X : Real) return Boolean
   is (Magnitude (X) > Exponent_Mask);

   function Is_Finite (X : Real) return Boolean
   is (Magnitude (X) < Exponent_Mask);

   function Abs_Real (X : Real) return Real
   is (From_Bits (Magnitude (X)));

   function Invalid_Input (Name : String) return Real_Result
   is (Ok => False, Failure => Invalid (Name, "must be finite"));

   function Finite_Value (V : Real) return Real_Result
   is (if Is_Finite (V)
       then (Ok => True, Value => V)
       else (Ok => False, Failure => Not_Finite_Value));

   function Name (C : Class_Kind) return String
   is (case C is
         when Nan           => "nan",
         when Neg_Infinite  => "-inf",
         when Neg_Normal    => "-normal",
         when Neg_Subnormal => "-subnormal",
         when Neg_Zero      => "-zero",
         when Pos_Zero      => "+zero",
         when Pos_Subnormal => "+subnormal",
         when Pos_Normal    => "+normal",
         when Pos_Infinite  => "+inf");

   function Class (X : Real) return Class_Kind is
      Neg : constant Boolean := Is_Negative (X);
      Mag : constant Unsigned_64 := Magnitude (X);
   begin
      if Is_Nan (X) then
         return Nan;
      elsif not Is_Finite (X) then
         return (if Neg then Neg_Infinite else Pos_Infinite);
      elsif Mag = 0 then
         return (if Neg then Neg_Zero else Pos_Zero);
      elsif Mag < Shift_Left (Unsigned_64'(1), Fraction_Bits) then
         return (if Neg then Neg_Subnormal else Pos_Subnormal);
      else
         return (if Neg then Neg_Normal else Pos_Normal);
      end if;
   end Class;

   function Class_Match (Expected, Got : Real) return Boolean is
   begin
      if Is_Nan (Expected) then
         return Is_Nan (Got);
      elsif not Is_Finite (Expected) or else Magnitude (Expected) = 0 then
         return To_Bits (Expected) = To_Bits (Got);
      else
         return Is_Finite (Got);
      end if;
   end Class_Match;

   function Abs_Error (Expected, Got : Real) return Real_Result is
   begin
      if not Is_Finite (Expected) then
         return Invalid_Input ("expected");
      elsif not Is_Finite (Got) then
         return Invalid_Input ("got");
      end if;
      return Finite_Value (Abs_Real (Got - Expected));
   end Abs_Error;

   function Rel_Error (Expected, Got : Real) return Real_Result is
      Half : constant Real := 0.5;
   begin
      if not Is_Finite (Expected) then
         return Invalid_Input ("expected");
      elsif not Is_Finite (Got) then
         return Invalid_Input ("got");
      elsif Magnitude (Expected) = 0 then
         return
           (Ok      => False,
            Failure =>
              Invalid
                ("expected",
                 "must not be 0 for a relative error; use abs_error"));
      end if;
      declare
         D : constant Real := Abs_Real (Got - Expected);
      begin
         if Is_Finite (D) then
            return Finite_Value (D / Abs_Real (Expected));
         else
            return
              Finite_Value
                (Abs_Real (Got * Half - Expected * Half)
                 / Abs_Real (Expected)
                 * 2.0);
         end if;
      end;
   end Rel_Error;

   function Ulp_Distance (A, B : Real) return Distance_Result is
      Ma : constant Unsigned_64 := Magnitude (A);
      Mb : constant Unsigned_64 := Magnitude (B);
   begin
      if Is_Nan (A) or else Is_Nan (B) then
         return (Has_Value => False);
      elsif not Is_Finite (A) or else not Is_Finite (B) then
         return
           (if To_Bits (A) = To_Bits (B)
            then (Has_Value => True, Value => 0)
            else (Has_Value => False));
      elsif Is_Negative (A) /= Is_Negative (B) then
         return (Has_Value => True, Value => Ma + Mb);
      else
         return
           (Has_Value => True,
            Value     => (if Ma >= Mb then Ma - Mb else Mb - Ma));
      end if;
   end Ulp_Distance;

   function Ulp_Size (X : Real) return Real_Result is
      Field : Unsigned_64;
      Bits  : Unsigned_64;
      Frac  : constant Unsigned_64 := Unsigned_64 (Fraction_Bits);
   begin
      if not Is_Finite (X) then
         return Invalid_Input ("x");
      end if;
      Field := Shift_Right (Magnitude (X), Fraction_Bits);
      if Field <= 1 then
         Bits := 1;
      elsif Field > Frac then
         Bits := Shift_Left (Field - Frac, Fraction_Bits);
      else
         Bits := Shift_Left (Unsigned_64'(1), Natural (Field - 1));
      end if;
      return (Ok => True, Value => From_Bits (Bits));
   end Ulp_Size;

   function Signed_Ulp_Error
     (Oracle : Long_Float; Got : Real) return Long_Result
   is
      Emin      : constant Integer := Real'Machine_Emin - 1;
      Precision : constant Integer := Real'Machine_Mantissa;
   begin
      if not Bit_Conv.Is_Finite (Oracle) then
         return (Ok => False, Failure => Invalid ("oracle", "must be finite"));
      elsif abs Oracle > Long_Float (Real'Last) then
         return
           (Ok      => False,
            Failure =>
              Invalid
                ("oracle",
                 "magnitude must not exceed the maximum of the type"));
      elsif not Is_Finite (Got) then
         return (Ok => False, Failure => Invalid ("got", "must be finite"));
      end if;
      declare
         Magnitude_Value : constant Long_Float := abs Oracle;
         Exponent        : constant Integer :=
           (if Magnitude_Value = 0.0
            then Emin
            else
              Integer'Max (Long_Float'Exponent (Magnitude_Value) - 1, Emin));
         U               : constant Long_Float :=
           Long_Float'Scaling (1.0, Exponent - Precision + 1);
         Result          : constant Long_Float :=
           (Long_Float (Got) - Oracle) / U;
      begin
         if Bit_Conv.Is_Finite (Result) then
            return (Ok => True, Value => Result);
         else
            return (Ok => False, Failure => Not_Finite_Value);
         end if;
      end;
   end Signed_Ulp_Error;

   function Ulp_Error (Oracle : Long_Float; Got : Real) return Long_Result is
      R : constant Long_Result := Signed_Ulp_Error (Oracle, Got);
   begin
      return (if R.Ok then (Ok => True, Value => abs R.Value) else R);
   end Ulp_Error;

end Ricemath_Verify.Generic_Verify;
