with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Verify.Bit_Conv;

package body Ricemath_Verify.Generic_Vector is

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  A check result: Failed is False when the input is accepted.
   type Check is record
      Failed  : Boolean := False;
      Failure : Error := Invalid ("", "");
   end record;

   function Fail (Name, Reason : String) return Check
   is (Failed => True, Failure => Invalid (Name, Reason));

   function Check_Finite (Name : String; X : Vector) return Check is
   begin
      for E of X loop
         if not V.Is_Finite (E) then
            return Fail (Name, "must be finite");
         end if;
      end loop;
      return (others => <>);
   end Check_Finite;

   function Check_Vector (Name : String; X : Vector) return Check is
   begin
      if X'Length = 0 then
         return Fail (Name, "must not be empty");
      end if;
      return Check_Finite (Name, X);
   end Check_Vector;

   function Check_Pair (Expected, Got : Vector) return Check is
      First : constant Check := Check_Vector ("expected", Expected);
   begin
      if First.Failed then
         return First;
      elsif Got'Length /= Expected'Length then
         return Fail ("got", "must have the length of expected");
      end if;
      return Check_Finite ("got", Got);
   end Check_Pair;

   function Max_Abs (X : Vector) return Real is
      M : Real := 0.0;
   begin
      for E of X loop
         if abs E > M then
            M := abs E;
         end if;
      end loop;
      return M;
   end Max_Abs;

   function Check_Relative (Expected, Got : Vector) return Check is
      Pair : constant Check := Check_Pair (Expected, Got);
   begin
      if Pair.Failed then
         return Pair;
      elsif Max_Abs (Expected) > 0.0 then
         return (others => <>);
      end if;
      return Fail ("expected", "must not be all 0 for a relative error");
   end Check_Relative;

   function Failed (C : Check) return V.Real_Result
   is (Ok => False, Failure => C.Failure);

   function Finite (Value : Real) return V.Real_Result
   is (if V.Is_Finite (Value)
       then (Ok => True, Value => Value)
       else (Ok => False, Failure => Not_Finite_Value));

   function Scaled_Norm (X : Vector) return V.Real_Result is
      M : constant Real := Max_Abs (X);
      S : Real := 0.0;
      Q : Real;
   begin
      if M > 0.0 then
         for E of X loop
            Q := abs E / M;
            S := S + Q * Q;
         end loop;
         return Finite (M * Math.Sqrt (S));
      end if;
      return (Ok => True, Value => 0.0);
   end Scaled_Norm;

   --  got - expected, element by element. Overflow is a failure of the caller's result.
   function Differences (Expected, Got : Vector) return Vector is
      D : Vector (1 .. Expected'Length);
   begin
      for I in D'Range loop
         D (I) := Got (Got'First + I - 1) - Expected (Expected'First + I - 1);
      end loop;
      return D;
   end Differences;

   function All_Finite (X : Vector) return Boolean is
   begin
      for E of X loop
         if not V.Is_Finite (E) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   function L2_Norm (X : Vector) return V.Real_Result is
      C : constant Check := Check_Vector ("x", X);
   begin
      return (if C.Failed then Failed (C) else Scaled_Norm (X));
   end L2_Norm;

   function Rel_L2_Error (Expected, Got : Vector) return V.Real_Result is
      C : constant Check := Check_Relative (Expected, Got);
   begin
      if C.Failed then
         return Failed (C);
      end if;
      declare
         D : constant Vector := Differences (Expected, Got);
      begin
         if not All_Finite (D) then
            return (Ok => False, Failure => Not_Finite_Value);
         end if;
         declare
            Numerator   : constant V.Real_Result := Scaled_Norm (D);
            Denominator : V.Real_Result;
         begin
            if not Numerator.Ok then
               return Numerator;
            end if;
            Denominator := Scaled_Norm (Expected);
            if not Denominator.Ok then
               return Denominator;
            end if;
            return Finite (Numerator.Value / Denominator.Value);
         end;
      end;
   end Rel_L2_Error;

   function Rel_Max_Error (Expected, Got : Vector) return V.Real_Result is
      C : constant Check := Check_Relative (Expected, Got);
   begin
      if C.Failed then
         return Failed (C);
      end if;
      declare
         D : constant Vector := Differences (Expected, Got);
      begin
         if not All_Finite (D) then
            return (Ok => False, Failure => Not_Finite_Value);
         end if;
         return Finite (Max_Abs (D) / Max_Abs (Expected));
      end;
   end Rel_Max_Error;

   function Max_Abs_Error (Expected, Got : Vector) return Max_Result is
      C : constant Check := Check_Pair (Expected, Got);
   begin
      if C.Failed then
         return (Ok => False, Failure => C.Failure);
      end if;
      declare
         D     : constant Vector := Differences (Expected, Got);
         Best  : Real := 0.0;
         Where : Natural := 0;
      begin
         if not All_Finite (D) then
            return (Ok => False, Failure => Not_Finite_Value);
         end if;
         for I in D'Range loop
            if abs D (I) > Best then
               Best := abs D (I);
               Where := I - D'First;
            end if;
         end loop;
         return (Ok => True, Value => Best, Position => Where);
      end;
   end Max_Abs_Error;

   function Sum_Abs (X : Vector) return V.Real_Result is
      S : Real := 0.0;
   begin
      for E of X loop
         S := S + abs E;
      end loop;
      return Finite (S);
   end Sum_Abs;

   function L1_Norm (X : Vector) return V.Real_Result is
      C : constant Check := Check_Vector ("x", X);
   begin
      return (if C.Failed then Failed (C) else Sum_Abs (X));
   end L1_Norm;

   function Rel_L1_Error (Expected, Got : Vector) return V.Real_Result is
      C : constant Check := Check_Relative (Expected, Got);
   begin
      if C.Failed then
         return Failed (C);
      end if;
      declare
         D   : constant Vector := Differences (Expected, Got);
         N   : constant V.Real_Result := Sum_Abs (D);
         Den : constant V.Real_Result := Sum_Abs (Expected);
      begin
         if not All_Finite (D) or else not N.Ok or else not Den.Ok then
            return (Ok => False, Failure => Not_Finite_Value);
         end if;
         return Finite (N.Value / Den.Value);
      end;
   end Rel_L1_Error;

   function Max_Ulp_Distance
     (Expected, Got : Vector) return Distance_Max_Result
   is
      use type Interfaces.Unsigned_64;
      C        : constant Check := Check_Pair (Expected, Got);
      Best     : Interfaces.Unsigned_64 := 0;
      Position : Natural := 0;
   begin
      if C.Failed then
         return (Ok => False, Failure => C.Failure);
      end if;
      for I in 0 .. Expected'Length - 1 loop
         declare
            R : constant V.Distance_Result :=
              V.Ulp_Distance
                (Expected (Expected'First + I), Got (Got'First + I));
         begin
            if not R.Has_Value then
               return (Ok => False, Failure => Not_Finite_Value);
            elsif R.Value > Best then
               Best := R.Value;
               Position := I;
            end if;
         end;
      end loop;
      return (Ok => True, Value => Best, Position => Position);
   end Max_Ulp_Distance;

   function Max_Ulp_Error
     (Oracle : Oracle_Vector; Got : Vector) return Ulp_Max_Result
   is
      Best     : Long_Float := 0.0;
      Position : Natural := 0;
   begin
      if Oracle'Length = 0 then
         return
           (Ok => False, Failure => Invalid ("oracle", "must not be empty"));
      elsif Got'Length /= Oracle'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid ("got", "length must equal the length of oracle"));
      end if;
      for I in 0 .. Oracle'Length - 1 loop
         declare
            R : constant V.Long_Result :=
              V.Ulp_Error (Oracle (Oracle'First + I), Got (Got'First + I));
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            elsif R.Value > Best then
               Best := R.Value;
               Position := I;
            end if;
         end;
      end loop;
      return (Ok => True, Value => Best, Position => Position);
   end Max_Ulp_Error;

   function Growth_Fit (Sizes, Errors : Vector) return Fit_Result is
      package Long_Math is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      U_Sum, W_Sum, N, Numerator, Denominator : Long_Float := 0.0;
      U_Mean, W_Mean, U, W, P, C              : Long_Float;
      Equal                                   : Boolean := True;
   begin
      if Sizes'Length < 2 then
         return
           (Ok      => False,
            Failure =>
              Invalid ("sizes", "need at least two finite positive sizes"));
      end if;
      for E of Sizes loop
         if not V.Is_Finite (E) or else E <= 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("sizes", "need at least two finite positive sizes"));
         end if;
         Equal := Equal and then E = Sizes (Sizes'First);
      end loop;
      if Errors'Length /= Sizes'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid ("errors", "need one finite positive error per size"));
      end if;
      for E of Errors loop
         if not V.Is_Finite (E) or else E <= 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid
                   ("errors", "need one finite positive error per size"));
         end if;
      end loop;
      if Equal then
         return
           (Ok      => False,
            Failure => Invalid ("sizes", "must not all be equal"));
      end if;
      for I in 0 .. Sizes'Length - 1 loop
         U_Sum :=
           U_Sum + Long_Math.Log (Long_Float (Sizes (Sizes'First + I)), 2.0);
         W_Sum :=
           W_Sum + Long_Math.Log (Long_Float (Errors (Errors'First + I)), 2.0);
         N := N + 1.0;
      end loop;
      U_Mean := U_Sum / N;
      W_Mean := W_Sum / N;
      for I in 0 .. Sizes'Length - 1 loop
         U :=
           Long_Math.Log (Long_Float (Sizes (Sizes'First + I)), 2.0) - U_Mean;
         W :=
           Long_Math.Log (Long_Float (Errors (Errors'First + I)), 2.0)
           - W_Mean;
         Numerator := Numerator + U * W;
         Denominator := Denominator + U * U;
      end loop;
      P := Numerator / Denominator;
      C := W_Mean - P * U_Mean;
      if not Bit_Conv.Is_Finite (P)
        or else not Bit_Conv.Is_Finite (C)
        or else abs P > Long_Float (Real'Last)
        or else abs C > Long_Float (Real'Last)
      then
         return (Ok => False, Failure => Not_Finite_Value);
      end if;
      return (Ok => True, P => Real (P), C => Real (C));
   end Growth_Fit;

end Ricemath_Verify.Generic_Vector;
