with Ada.Characters.Latin_1;
with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Verify.Double;
with Ricemath_Verify.Double_Tolerance;
with Ricemath_Verify.Double_Vector;
with Ricemath_Verify.Errors;
with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Generic_Vector;
with Ricemath_Verify.Generic_Verify;
with Ricemath_Verify.Single;
with Ricemath_Verify.Single_Tolerance;
with Ricemath_Verify.Single_Vector;

package body Tv_Checks is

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

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   --  The number of items of Text separated by Sep.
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

   --  The Nth item (1 is the first) of Text separated by Sep.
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

   function Field (Line : String; N : Positive) return String
   is (Item (Line, Ada.Characters.Latin_1.HT, N));

   function Token (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => "InvalidInput:" & Image (E.Name),
         when No_Value      => "NoValue",
         when Format        => "Format",
         when Io            => "Io");

   generic
      type Real is digits <>;
      with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
      with package T is new Ricemath_Verify.Generic_Tolerance (Real, V);
      with package W is new Ricemath_Verify.Generic_Vector (Real, V);
      Type_Name : String;
   function Replay return Natural;

   function Replay return Natural is
      Rows : Natural := 0;

      function Arg (Token : String) return Real
      is (V.From_Bits (Hex (Token)));

      function Tier (Token : String) return T.Tolerance is
      begin
         if Item (Token, ':', 1) = "ulps" then
            return T.Ulps_Tier (Unsigned_64'Value (Item (Token, ':', 2)));
         end if;
         return
           (Kind      => T.Abs_Rel,
            Abs_Bound => Arg (Item (Token, ':', 2)),
            Rel_Bound => Arg (Item (Token, ':', 3)));
      end Tier;

      --  A list of bit patterns separated by commas; "-" is the empty list.
      function List (Text : String) return W.Vector is
      begin
         if Text = "-" then
            return W.Vector'(1 .. 0 => 0.0);
         end if;
         declare
            Result : W.Vector (1 .. Count (Text, ','));
         begin
            for I in Result'Range loop
               Result (I) := Arg (Item (Text, ',', I));
            end loop;
            return Result;
         end;
      end List;

      procedure Row (Line : String) is
         Fn    : constant String := Field (Line, 1);
         Args  : constant String := Field (Line, 3);
         Err   : constant String := Field (Line, 4);
         Want  : constant String := Field (Line, 5);
         Label : constant String := Fn & " " & Type_Name & " " & Args;

         procedure Real_Row (R : V.Real_Result) is
            Eps  : constant Long_Float := Long_Float (V.Epsilon);
            Tiny : constant Long_Float := Long_Float'Scaling (1.0, Real'Machine_Emin - 1);
         begin
            if Err /= "-" then
               Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
            elsif not R.Ok then
               Check (False, Label & " unexpected " & Message (R.Failure));
            else
               declare
                  O     : constant Long_Float := Long_Float'Value (Want);
                  K     : constant Long_Float := Long_Float'Value (Field (Line, 6));
                  Bound : constant Long_Float := K * (Eps * abs O + Tiny);
               begin
                  Check (abs (Long_Float (R.Value) - O) <= Bound, Label & " out of tolerance");
               end;
            end if;
         end Real_Row;
      begin
         if Fn = "check" or else Fn = "first_passing" then
            declare
               N        : constant Positive := Count (Args, ',');
               Expected : constant Real := Arg (Item (Args, ',', N - 1));
               Got      : constant Real := Arg (Item (Args, ',', N));
            begin
               Rows := Rows + 1;
               if Fn = "check" then
                  declare
                     R : constant T.Check_Result :=
                       T.Check (Tier (Item (Args, ',', 1)), Expected, Got);
                  begin
                     if Err /= "-" then
                        Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                     else
                        Check (R.Ok and then R.Passed = (Want = "true"), Label);
                     end if;
                  end;
               else
                  declare
                     Tiers : T.Tier_Array (1 .. N - 2);
                  begin
                     for I in Tiers'Range loop
                        Tiers (I) := Tier (Item (Args, ',', I));
                     end loop;
                     declare
                        R : constant T.Tier_Result := T.First_Passing (Tiers, Expected, Got);
                     begin
                        if Err /= "-" then
                           Check
                             (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
                        else
                           Check
                             (R.Ok
                              and then (if R.Found
                                        then Trim (Natural'Image (R.Index)) = Want
                                        else Want = "none"),
                              Label);
                        end if;
                     end;
                  end;
               end if;
            end;
         elsif Fn = "l2_norm" then
            Rows := Rows + 1;
            Real_Row (W.L2_Norm (List (Args)));
         elsif Fn = "rel_l2_error" or else Fn = "rel_max_error" then
            Rows := Rows + 1;
            declare
               E : constant W.Vector := List (Item (Args, '|', 1));
               G : constant W.Vector := List (Item (Args, '|', 2));
            begin
               Real_Row
                 (if Fn = "rel_l2_error" then W.Rel_L2_Error (E, G) else W.Rel_Max_Error (E, G));
            end;
         elsif Fn = "max_abs_error" then
            Rows := Rows + 1;
            declare
               R : constant W.Max_Result :=
                 W.Max_Abs_Error (List (Item (Args, '|', 1)), List (Item (Args, '|', 2)));
            begin
               if Err /= "-" then
                  Check (not R.Ok and then Token (R.Failure) = Err, Label & " want " & Err);
               else
                  Check
                    (R.Ok
                     and then V.To_Bits (R.Value) = Hex (Item (Want, '@', 1))
                     and then Trim (Natural'Image (R.Position)) = Item (Want, '@', 2),
                     Label);
               end if;
            end;
         end if;
      end Row;

      procedure Scan (Name : String) is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Dir & "/" & Name);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Field (Line, 2) = Type_Name
               then
                  Row (Line);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Scan;
   begin
      Failures := 0;
      Scan ("exact.tsv");
      Scan ("values.tsv");
      Check (Rows > 300, Type_Name & " replayed too few rows:" & Natural'Image (Rows));
      Ada.Text_IO.Put_Line
        (Type_Name & " tolerance and vector rows replayed:" & Natural'Image (Rows));
      return Failures;
   end Replay;

   function Replay_F is new
     Replay
       (Float,
        Ricemath_Verify.Single,
        Ricemath_Verify.Single_Tolerance,
        Ricemath_Verify.Single_Vector,
        "f32");
   function Replay_D is new
     Replay
       (Long_Float,
        Ricemath_Verify.Double,
        Ricemath_Verify.Double_Tolerance,
        Ricemath_Verify.Double_Vector,
        "f64");

   function Replay_Float return Natural
   is (Replay_F);
   function Replay_Long_Float return Natural
   is (Replay_D);

   generic
      type Real is digits <>;
      with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
      with package T is new Ricemath_Verify.Generic_Tolerance (Real, V);
      with package W is new Ricemath_Verify.Generic_Vector (Real, V);
   function Wrong return Natural;

   function Wrong return Natural is
      Inf   : constant Real :=
        V.From_Bits (if Real'Size = 32 then 16#7F80_0000# else 16#7FF0_0000_0000_0000#);
      Empty : constant W.Vector (1 .. 0) := [];
      One   : constant W.Vector := [1.0];
      Two   : constant W.Vector := [1.0, 2.0];
      Zero  : constant W.Vector := [0.0];
      Bad   : constant W.Vector := [Inf];
      Big   : constant W.Vector := [Real'Last];
      Neg   : constant W.Vector := [-Real'Last];

      function Is_Failure (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then Image (E.Name) = Name);
   begin
      Failures := 0;
      --  tolerance
      Check (not T.Abs_Rel_Tier (-1.0, 0.0).Ok, "abs_rel negative abs");
      Check (not T.Abs_Rel_Tier (0.0, Inf).Ok, "abs_rel infinite rel");
      Check (T.Abs_Rel_Tier (0.0, 1.0).Ok, "abs_rel accepted");
      Check
        (not T.Check (T.Tolerance'(Kind => T.Abs_Rel, Abs_Bound => 0.0, Rel_Bound => 1.0), 0.0, 1.0)
               .Ok,
         "check relative only, expected zero");
      Check
        (T.Check (T.Ulps_Tier (1), Inf, Inf).Passed
         and then not T.Check (T.Ulps_Tier (1), Inf, 1.0).Passed,
         "check non finite uses class match");
      Check
        (not T.First_Passing (T.Tier_Array'(1 .. 0 => T.Ulps_Tier (0)), 1.0, 1.0).Ok,
         "first_passing no tiers");
      Check (not T.First_Passing ([T.Ulps_Tier (0)], 1.0, 2.0).Found, "first_passing none");
      --  vector
      Check
        (not W.L2_Norm (Empty).Ok and then Is_Failure (W.L2_Norm (Empty).Failure, "x"), "l2 empty");
      Check (not W.L2_Norm (Bad).Ok, "l2 infinite");
      Check (not W.L2_Norm ([Real'Last, Real'Last]).Ok, "l2 overflow");
      Check (W.L2_Norm (Zero).Ok and then W.L2_Norm (Zero).Value = 0.0, "l2 zero");
      Check (not W.Rel_L2_Error (Empty, Empty).Ok, "rel_l2 empty");
      Check (Is_Failure (W.Rel_L2_Error (One, Two).Failure, "got"), "rel_l2 length");
      Check (Is_Failure (W.Rel_L2_Error (Zero, Zero).Failure, "expected"), "rel_l2 all zero");
      Check (not W.Rel_L2_Error (Big, Neg).Ok, "rel_l2 overflow");
      Check (Is_Failure (W.Rel_Max_Error (One, Bad).Failure, "got"), "rel_max got infinite");
      Check (Is_Failure (W.Rel_Max_Error (Zero, One).Failure, "expected"), "rel_max all zero");
      Check (not W.Max_Abs_Error (Big, Neg).Ok, "max_abs overflow");
      Check (Is_Failure (W.Max_Abs_Error (One, Two).Failure, "got"), "max_abs length");
      Check
        (W.Max_Abs_Error ([1.0, 2.0, 4.0], [1.0, 3.0, 5.0]).Position = 1
         and then W.Max_Abs_Error ([1.0, 2.0, 4.0], [1.0, 3.0, 5.0]).Value = 1.0,
         "max_abs first maximum");
      return Failures;
   end Wrong;

   function Wrong_F is new
     Wrong
       (Float,
        Ricemath_Verify.Single,
        Ricemath_Verify.Single_Tolerance,
        Ricemath_Verify.Single_Vector);
   function Wrong_D is new
     Wrong
       (Long_Float,
        Ricemath_Verify.Double,
        Ricemath_Verify.Double_Tolerance,
        Ricemath_Verify.Double_Vector);

   function Wrong_Inputs_Float return Natural
   is (Wrong_F);
   function Wrong_Inputs_Long_Float return Natural
   is (Wrong_D);

end Tv_Checks;
