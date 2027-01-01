with Ada.Directories;
with Ada.Text_IO;
with Fixture_Text;
with Interfaces;
with Ricemath_Verify.Bit_Conv;
with Ricemath_Verify.Double;
with Ricemath_Verify.Double_Tolerance;
with Ricemath_Verify.Double_Vector;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Generic_Verify;
with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Generic_Vector;
with Ricemath_Verify.Single;
with Ricemath_Verify.Single_Tolerance;
with Ricemath_Verify.Single_Vector;

package body Gap_Checks is
   use Fixture_Text;
   use Ricemath_Verify.Errors;
   use type Interfaces.Unsigned_64;

   Failures : Natural := 0;

   procedure Check (Passed : Boolean; Label : String) is
   begin
      if not Passed then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: " & Label);
      end if;
   end Check;

   generic
      type Real is digits <>;
      with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
      with package T is new Ricemath_Verify.Generic_Tolerance (Real, V);
      with package W is new Ricemath_Verify.Generic_Vector (Real, V);
      Type_Name : String;
   procedure Replay_Type;

   procedure Replay_Type is
      Rows : array (1 .. 8) of Natural := [others => 0];

      function Arg (Text : String) return Real
      is (V.From_Bits (Hex (Text)));

      function Long_Arg (Text : String) return Long_Float
      is (Ricemath_Verify.Bit_Conv.From_Bits (Hex (Text)));

      function List (Text : String) return W.Vector is
         Result : W.Vector (1 .. (if Text = "-" then 0 else Count (Text, ',')));
      begin
         for I in Result'Range loop
            Result (I) := Arg (Item (Text, ',', I));
         end loop;
         return Result;
      end List;

      function Oracles (Text : String) return W.Oracle_Vector is
         Result : W.Oracle_Vector (1 .. (if Text = "-" then 0 else Count (Text, ',')));
      begin
         for I in Result'Range loop
            Result (I) := Long_Arg (Item (Text, ',', I));
         end loop;
         return Result;
      end Oracles;

      procedure Scan (Name : String) is
         File      : Ada.Text_IO.File_Type;
         Directory : constant String :=
           Ada.Directories.Containing_Directory (Fixture_Dir) & "/data/";
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Directory & Name);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line   : constant String := Ada.Text_IO.Get_Line (File);
               Fn     : constant String := Field (Line, 1);
               Args   : constant String := Field (Line, 3);
               Label  : constant String := Type_Name & " " & Fn & " " & Args;
               Signed : constant Boolean := Name = "fractional_signed.tsv";
               Err    : constant String := (if Signed then Field (Line, 8) else Field (Line, 4));
               Want   : constant String := Field (Line, (if Signed then 4 else 5));

               procedure Error_Row (Ok : Boolean; Failure : Error) is
               begin
                  Check (not Ok and then Token (Failure) = Err, Label & " error " & Err);
               end Error_Row;

               procedure Value_Row (R : V.Real_Result; Exact : Boolean := False) is
               begin
                  if Err /= "-" then
                     Error_Row (R.Ok, (if R.Ok then Invalid ("", "") else R.Failure));
                  elsif not R.Ok then
                     Check (False, Label & " " & Message (R.Failure));
                  elsif Exact then
                     Check (V.To_Bits (R.Value) = Hex (Want), Label);
                  else
                     declare
                        O    : constant Long_Float := Long_Float'Value (Want);
                        K    : constant Long_Float := Long_Float'Value (Field (Line, 6));
                        Tiny : constant Long_Float :=
                          Long_Float'Scaling (1.0, Real'Machine_Emin - 1);
                     begin
                        Check
                          (abs (Long_Float (R.Value) - O)
                           <= K * (Long_Float (Real'Model_Epsilon) * abs O + Tiny),
                           Label);
                     end;
                  end if;
               end Value_Row;
            begin
               if Field (Line, 2) = Type_Name then
                  if Fn = "l1_norm" then
                     Rows (1) := Rows (1) + 1;
                     Value_Row (W.L1_Norm (List (Args)));
                  elsif Fn = "rel_l1_error" then
                     Rows (2) := Rows (2) + 1;
                     Value_Row
                       (W.Rel_L1_Error (List (Item (Args, '|', 1)), List (Item (Args, '|', 2))));
                  elsif Fn = "max_ulp_distance" then
                     Rows (3) := Rows (3) + 1;
                     declare
                        R : constant W.Distance_Max_Result :=
                          W.Max_Ulp_Distance
                            (List (Item (Args, '|', 1)), List (Item (Args, '|', 2)));
                     begin
                        if Err /= "-" then
                           Error_Row (R.Ok, (if R.Ok then Invalid ("", "") else R.Failure));
                        else
                           Check
                             (R.Ok
                              and then R.Value = Interfaces.Unsigned_64'Value (Item (Want, '@', 1))
                              and then R.Position = Natural'Value (Item (Want, '@', 2)),
                              Label);
                        end if;
                     end;
                  elsif Fn = "min_abs" or else Fn = "min_rel" then
                     if Fn = "min_abs" then
                        Rows (4) := Rows (4) + 1;
                        Value_Row
                          (T.Min_Abs (Arg (Item (Args, ',', 1)), Arg (Item (Args, ',', 2))), True);
                     else
                        Rows (5) := Rows (5) + 1;
                        Value_Row
                          (T.Min_Rel (Arg (Item (Args, ',', 1)), Arg (Item (Args, ',', 2))), True);
                     end if;
                  elsif Fn = "signed_ulp_error" then
                     Rows (6) := Rows (6) + 1;
                     declare
                        R : constant V.Long_Result :=
                          V.Signed_Ulp_Error
                            (Long_Arg (Item (Args, ',', 1)), Arg (Item (Args, ',', 2)));
                     begin
                        if Err /= "ok" then
                           Error_Row (R.Ok, (if R.Ok then Invalid ("", "") else R.Failure));
                        else
                           Check (R.Ok and then R.Value = Long_Arg (Want), Label);
                        end if;
                     end;
                  elsif Fn = "max_ulp_error" then
                     Rows (7) := Rows (7) + 1;
                     declare
                        R : constant W.Ulp_Max_Result :=
                          W.Max_Ulp_Error
                            (Oracles (Item (Args, '|', 1)), List (Item (Args, '|', 2)));
                     begin
                        if Err /= "ok" then
                           Error_Row (R.Ok, (if R.Ok then Invalid ("", "") else R.Failure));
                        else
                           Check
                             (R.Ok
                              and then R.Value = Long_Arg (Want)
                              and then R.Position = Natural'Value (Field (Line, 7)),
                              Label);
                        end if;
                     end;
                  elsif Fn = "growth_fit" then
                     Rows (8) := Rows (8) + 1;
                     declare
                        R : constant W.Fit_Result :=
                          W.Growth_Fit (List (Item (Args, '|', 1)), List (Item (Args, '|', 2)));
                     begin
                        if Err /= "-" then
                           Error_Row (R.Ok, (if R.Ok then Invalid ("", "") else R.Failure));
                        else
                           if R.Ok then
                              declare
                                 O     : constant Long_Float := Long_Float'Value (Want);
                                 K     : constant Long_Float := Long_Float'Value (Field (Line, 6));
                                 Value : constant Real :=
                                   (if Field (Line, 8) = "0" then R.P else R.C);
                              begin
                                 Check
                                   (abs (Long_Float (Value) - O)
                                    <= K * Long_Float (Real'Model_Epsilon) * (abs O + 1.0),
                                    Label);
                              end;
                           else
                              Check (False, Label & " " & Message (R.Failure));
                           end if;
                        end if;
                     end;
                  end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Scan;
   begin
      Scan ("vector_l1.tsv");
      Scan ("tolerance_min.tsv");
      Scan ("fractional_signed.tsv");
      Scan ("growth.tsv");
      for I in Rows'Range loop
         Check (Rows (I) > 0, Type_Name & " missing replay function" & Natural'Image (I));
      end loop;
      Ada.Text_IO.Put_Line (Type_Name & " eight gap functions replayed");
   end Replay_Type;

   procedure Replay_Single is new
     Replay_Type
       (Float,
        Ricemath_Verify.Single,
        Ricemath_Verify.Single_Tolerance,
        Ricemath_Verify.Single_Vector,
        "f32");
   procedure Replay_Double is new
     Replay_Type
       (Long_Float,
        Ricemath_Verify.Double,
        Ricemath_Verify.Double_Tolerance,
        Ricemath_Verify.Double_Vector,
        "f64");

   function Replay return Natural is
   begin
      Failures := 0;
      Replay_Single;
      Replay_Double;
      return Failures;
   end Replay;
end Gap_Checks;
