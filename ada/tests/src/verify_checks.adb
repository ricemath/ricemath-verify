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

   function Fixture_Dir return String
   is (if Ada.Environment_Variables.Exists ("RICEMATH_FIXTURES")
       then Ada.Environment_Variables.Value ("RICEMATH_FIXTURES")
       else "../../tests/fixtures");

   function Hex (Token : String) return Unsigned_64
   is (Unsigned_64'Value ("16#" & Token (Token'First + 2 .. Token'Last) & "#"));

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

   function Token (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when No_Value      => "NoValue",
         when Format        => "Format:" & Natural'Image (E.Line),
         when Io            => "Io");

   function Error_Texts return Natural is
   begin
      Failures := 0;
      Check (Message (Invalid ("x", "r")) = "invalid input x: r", "invalid input text");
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
      Check (Message (Invalid (Ricemath_Verify.Version, "")) = "invalid input 0.1.2: ", "version");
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
      end;
      return Failures;
   end Error_Texts;

   generic
      type Real is digits <>;
      with function To_Bits (X : Real) return Unsigned_64;
      with function From_Bits (B : Unsigned_64) return Real;
      with package V is new Ricemath_Verify.Generic_Verify (Real, To_Bits, From_Bits);
      Type_Name : String;
   function Replay return Natural;

   function Replay return Natural is
      use V;

      Rows : Natural := 0;

      function Trim (S : String) return String
      is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

      function Arg (Args : String; N : Positive) return Real
      is (From_Bits (Hex (Comma (Args, N))));

      function Long_Arg (Args : String; N : Positive) return Long_Float
      is (Ricemath_Verify.Bit_Conv.From_Bits (Hex (Comma (Args, N))));

      procedure Compare_Error (R : Real_Result; Want : String; Label : String) is
      begin
         Check (not R.Ok and then Token (R.Failure) = Want, Label & " want " & Want);
      end Compare_Error;

      procedure Exact_Rows is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/exact.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line  : constant String := Ada.Text_IO.Get_Line (File);
               Fn    : constant String := (if Line'Length > 0 then Field (Line, 1) else "");
               Args  : constant String := Field (Line, 3);
               Err   : constant String := Field (Line, 4);
               Want  : constant String := Field (Line, 5);
               Label : constant String := Fn & " " & Type_Name & " " & Args;
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Field (Line, 2) = Type_Name
               then
                  if Fn = "abs_error" then
                     Rows := Rows + 1;
                     declare
                        R : constant Real_Result := Abs_Error (Arg (Args, 1), Arg (Args, 2));
                     begin
                        if Err = "-" then
                           Check (R.Ok and then To_Bits (R.Value) = Hex (Want), Label);
                        else
                           Compare_Error (R, Err, Label);
                        end if;
                     end;
                  elsif Fn = "class_match" then
                     Rows := Rows + 1;
                     Check (Class_Match (Arg (Args, 1), Arg (Args, 2)) = (Want = "true"), Label);
                  elsif Fn = "ulp_distance" then
                     Rows := Rows + 1;
                     declare
                        R : constant Distance_Result := Ulp_Distance (Arg (Args, 1), Arg (Args, 2));
                     begin
                        Check
                          ((if R.Has_Value
                            then Trim (Unsigned_64'Image (R.Value)) = Want
                            else Want = "none"),
                           Label);
                     end;
                  elsif Fn = "ulp_size" then
                     Rows := Rows + 1;
                     declare
                        R : constant Real_Result := Ulp_Size (Arg (Args, 1));
                     begin
                        if Err = "-" then
                           Check (R.Ok and then To_Bits (R.Value) = Hex (Want), Label);
                        else
                           Compare_Error (R, Err, Label);
                        end if;
                     end;
                  end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Exact_Rows;

      procedure Value_Rows is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/values.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line  : constant String := Ada.Text_IO.Get_Line (File);
               Fn    : constant String := (if Line'Length > 0 then Field (Line, 1) else "");
               Args  : constant String := Field (Line, 3);
               Err   : constant String := Field (Line, 4);
               Label : constant String := Fn & " " & Type_Name & " " & Args;
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Field (Line, 2) = Type_Name
                 and then (Fn = "rel_error" or else Fn = "ulp_error")
               then
                  Rows := Rows + 1;
                  declare
                     O         : constant String := Field (Line, 5);
                     K         : constant String := Field (Line, 6);
                     --  rel_error: result of type Real; ulp_error: always Long_Float.
                     Eps       : constant Long_Float :=
                       (if Fn = "rel_error"
                        then Long_Float (Epsilon)
                        else Long_Float'Model_Epsilon);
                     Tiny      : constant Long_Float :=
                       (if Fn = "rel_error"
                        then Long_Float'Scaling (1.0, Real'Machine_Emin - 1)
                        else Long_Float'Scaling (1.0, Long_Float'Machine_Emin - 1));
                     Ok        : Boolean;
                     Y         : Long_Float := 0.0;
                     Fail_Kind : Error := Invalid ("", "");
                  begin
                     if Fn = "rel_error" then
                        declare
                           R : constant Real_Result := Rel_Error (Arg (Args, 1), Arg (Args, 2));
                        begin
                           Ok := R.Ok;
                           if Ok then
                              Y := Long_Float (R.Value);
                           else
                              Fail_Kind := R.Failure;
                           end if;
                        end;
                     else
                        declare
                           R : constant Long_Result :=
                             Ulp_Error (Long_Arg (Args, 1), Arg (Args, 2));
                        begin
                           Ok := R.Ok;
                           if Ok then
                              Y := R.Value;
                           else
                              Fail_Kind := R.Failure;
                           end if;
                        end;
                     end if;
                     if Err /= "-" then
                        Check (not Ok and then Token (Fail_Kind) = Err, Label & " want " & Err);
                     elsif not Ok then
                        Check (False, Label & " unexpected " & Message (Fail_Kind));
                     else
                        declare
                           Want  : constant Long_Float := Long_Float'Value (O);
                           Bound : constant Long_Float :=
                             Long_Float'Value (K) * (Eps * abs Want + Tiny);
                        begin
                           Check (abs (Y - Want) <= Bound, Label & " out of tolerance");
                        end;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Value_Rows;

   begin
      Failures := 0;
      Exact_Rows;
      Value_Rows;
      Check (Rows > 1000, Type_Name & " replayed too few rows:" & Natural'Image (Rows));
      Ada.Text_IO.Put_Line (Type_Name & " rows replayed:" & Natural'Image (Rows));
      return Failures;
   end Replay;

   function Replay_F is new
     Replay
       (Float,
        Ricemath_Verify.Bit_Conv.To_Bits,
        Ricemath_Verify.Bit_Conv.From_Bits,
        Ricemath_Verify.Single,
        "f32");
   function Replay_D is new
     Replay
       (Long_Float,
        Ricemath_Verify.Bit_Conv.To_Bits,
        Ricemath_Verify.Bit_Conv.From_Bits,
        Ricemath_Verify.Double,
        "f64");

   function Replay_Float return Natural
   is (Replay_F);
   function Replay_Long_Float return Natural
   is (Replay_D);

   generic
      type Real is digits <>;
      with function To_Bits (X : Real) return Unsigned_64;
      with function From_Bits (B : Unsigned_64) return Real;
      with package V is new Ricemath_Verify.Generic_Verify (Real, To_Bits, From_Bits);
   function Edges return Natural;

   function Edges return Natural is
      use V;
      Inf_Bits   : constant Unsigned_64 :=
        (if Real'Size = 32 then 16#7F80_0000# else 16#7FF0_0000_0000_0000#);
      Sign       : constant Unsigned_64 :=
        (if Real'Size = 32 then 16#8000_0000# else 16#8000_0000_0000_0000#);
      Zero       : constant Real := From_Bits (0);
      Minus_Zero : constant Real := From_Bits (Sign);
      Inf        : constant Real := From_Bits (Inf_Bits);
      Minus_Inf  : constant Real := From_Bits (Inf_Bits or Sign);
      Nan_Value  : constant Real := From_Bits (Inf_Bits or 1);
      Tiny       : constant Real := From_Bits (1);
      Max        : constant Real := Real'Last;
   begin
      Failures := 0;
      Check (Class (Zero) = Pos_Zero and then Class (Minus_Zero) = Neg_Zero, "class zero");
      Check (Class (Inf) = Pos_Infinite and then Class (Minus_Inf) = Neg_Infinite, "class inf");
      Check (Class (Nan_Value) = Nan, "class nan");
      Check (Class (Tiny) = Pos_Subnormal and then Class (-Tiny) = Neg_Subnormal, "class tiny");
      Check (Class (Max) = Pos_Normal, "class max");
      Check
        (not Class_Match (Minus_Zero, Zero) and then Class_Match (Minus_Zero, Minus_Zero),
         "match zero");
      Check (Class_Match (Inf, Inf) and then not Class_Match (Inf, Max), "match inf");
      Check
        (Class_Match (Nan_Value, Nan_Value) and then not Class_Match (Tiny, Nan_Value),
         "match nan");
      Check (Abs_Error (Tiny, Zero).Ok and then not Abs_Error (Inf, Zero).Ok, "abs_error edges");
      Check (not Abs_Error (Zero, Nan_Value).Ok, "abs_error nan");
      Check (not Abs_Error (Max, -Max).Ok, "abs_error overflow");
      Check (not Rel_Error (Zero, Tiny).Ok, "rel_error zero");
      Check
        (Rel_Error (Max, -Max).Ok and then Rel_Error (Max, -Max).Value = 2.0,
         "rel_error scaled overflow");
      Check (not Rel_Error (Tiny, Max).Ok, "rel_error overflow");
      Check
        (Ulp_Distance (Zero, Minus_Zero) = (Has_Value => True, Value => 0), "ulp_distance zeros");
      Check
        (Ulp_Distance (Tiny, -Tiny) = (Has_Value => True, Value => 2), "ulp_distance across zero");
      Check (Ulp_Distance (Inf, Inf) = (Has_Value => True, Value => 0), "ulp_distance inf");
      Check
        (not Ulp_Distance (Inf, Max).Has_Value
         and then not Ulp_Distance (Nan_Value, Nan_Value).Has_Value,
         "ulp_distance none");
      Check (Ulp_Size (Zero).Ok and then To_Bits (Ulp_Size (Zero).Value) = 1, "ulp_size zero");
      Check (not Ulp_Size (Inf).Ok and then not Ulp_Size (Nan_Value).Ok, "ulp_size non finite");
      Check
        (Ulp_Error (0.0, Zero).Ok and then Ulp_Error (0.0, Tiny).Value = 1.0,
         "ulp_error zero oracle");
      Check
        (not Ulp_Error (Long_Float'Last, Zero).Ok or else Real'Size = 64,
         "ulp_error oracle over max");
      Check
        (not Ulp_Error (0.0, Inf).Ok and then not Ulp_Error (0.0, Nan_Value).Ok,
         "ulp_error got non finite");
      return Failures;
   end Edges;

   function Edges_F is new
     Edges
       (Float,
        Ricemath_Verify.Bit_Conv.To_Bits,
        Ricemath_Verify.Bit_Conv.From_Bits,
        Ricemath_Verify.Single);
   function Edges_D is new
     Edges
       (Long_Float,
        Ricemath_Verify.Bit_Conv.To_Bits,
        Ricemath_Verify.Bit_Conv.From_Bits,
        Ricemath_Verify.Double);

   function Edges_Float return Natural
   is (Edges_F);
   function Edges_Long_Float return Natural
   is (Edges_D);

end Verify_Checks;
