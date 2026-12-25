with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Verify.Bit_Conv;

package body Ricemath_Verify.Fields is

   use Interfaces;

   function Image (N : Integer) return String
   is (Ada.Strings.Fixed.Trim (Integer'Image (N), Ada.Strings.Both));

   function Zeros (N : Natural) return String
   is (String'(1 .. N => '0'));

   function Is_Digit (C : Character) return Boolean
   is (C in '0' .. '9');

   --  A natural number in limbs of nine decimal digits, least significant first.
   Limb_Base : constant Unsigned_64 := 1_000_000_000;
   Max_Limbs : constant := 256;

   type Limb_Array is array (0 .. Max_Limbs - 1) of Unsigned_64;

   type Big is record
      Used  : Positive := 1;
      Limbs : Limb_Array := [others => 0];
   end record;

   procedure Multiply (B : in out Big; Factor : Unsigned_64) is
      Carry : Unsigned_64 := 0;
      Cell  : Unsigned_64;
   begin
      for I in 0 .. B.Used - 1 loop
         Cell := B.Limbs (I) * Factor + Carry;
         B.Limbs (I) := Cell mod Limb_Base;
         Carry := Cell / Limb_Base;
      end loop;
      while Carry > 0 loop
         B.Limbs (B.Used) := Carry mod Limb_Base;
         Carry := Carry / Limb_Base;
         B.Used := B.Used + 1;
      end loop;
   end Multiply;

   function Decimal_Digits (B : Big) return String is
      Text : String (1 .. 9 * Max_Limbs);
      Last : Natural := 0;
   begin
      for I in reverse 0 .. B.Used - 1 loop
         declare
            Part : String (1 .. 9);
            Rest : Unsigned_64 := B.Limbs (I);
         begin
            for K in reverse Part'Range loop
               Part (K) :=
                 Character'Val (Character'Pos ('0') + Natural (Rest mod 10));
               Rest := Rest / 10;
            end loop;
            Text (Last + 1 .. Last + 9) := Part;
            Last := Last + 9;
         end;
      end loop;
      declare
         First : Positive := 1;
      begin
         while First < Last and then Text (First) = '0' loop
            First := First + 1;
         end loop;
         return Text (First .. Last);
      end;
   end Decimal_Digits;

   procedure Add_Small (B : in out Big; Value : Unsigned_64) is
      Carry : Unsigned_64 := Value;
      I     : Natural := 0;
   begin
      while Carry > 0 loop
         if I >= B.Used then
            B.Limbs (I) := 0;
            B.Used := B.Used + 1;
         end if;
         Carry := Carry + B.Limbs (I);
         B.Limbs (I) := Carry mod Limb_Base;
         Carry := Carry / Limb_Base;
         I := I + 1;
      end loop;
   end Add_Small;

   --  Multiplies by Base ** N, where Base is 2 or 10.
   procedure Multiply_Power (B : in out Big; Base : Unsigned_64; N : Natural)
   is
      Chunk     : constant Natural := (if Base = 2 then 29 else 9);
      Remaining : Natural := N;
   begin
      while Remaining > 0 loop
         declare
            Step   : constant Natural := Natural'Min (Remaining, Chunk);
            Factor : Unsigned_64 := 1;
         begin
            for K in 1 .. Step loop
               Factor := Factor * Base;
            end loop;
            Multiply (B, Factor);
            Remaining := Remaining - Step;
         end;
      end loop;
   end Multiply_Power;

   function From_Unsigned (Value : Unsigned_64) return Big is
      B : Big;
   begin
      B.Limbs (0) := Value mod Limb_Base;
      B.Limbs (1) := (Value / Limb_Base) mod Limb_Base;
      B.Limbs (2) := Value / Limb_Base / Limb_Base;
      B.Used := 3;
      while B.Used > 1 and then B.Limbs (B.Used - 1) = 0 loop
         B.Used := B.Used - 1;
      end loop;
      return B;
   end From_Unsigned;

   function From_Digits (Text : String) return Big is
      B : Big;
      I : Natural := Text'First;
   begin
      while I <= Text'Last loop
         declare
            Length : constant Natural := Natural'Min (9, Text'Last - I + 1);
            Chunk  : Unsigned_64 := 0;
         begin
            for K in I .. I + Length - 1 loop
               Chunk :=
                 Chunk
                 * 10
                 + Unsigned_64
                     (Character'Pos (Text (K)) - Character'Pos ('0'));
            end loop;
            Multiply_Power (B, 10, Length);
            Add_Small (B, Chunk);
            I := I + Length;
         end;
      end loop;
      return B;
   end From_Digits;

   --  -1, 0 or 1 as Left is less than, equal to or greater than Right.
   function Compare (Left, Right : Big) return Integer is
   begin
      if Left.Used /= Right.Used then
         return (if Left.Used < Right.Used then -1 else 1);
      end if;
      for I in reverse 0 .. Left.Used - 1 loop
         if Left.Limbs (I) /= Right.Limbs (I) then
            return (if Left.Limbs (I) < Right.Limbs (I) then -1 else 1);
         end if;
      end loop;
      return 0;
   end Compare;

   ----------------------------------------------------------------------------------------------
   --  Parsing of decimal text
   ----------------------------------------------------------------------------------------------

   type Scan_Kind is (Bad, Zero, Infinite, Not_A_Number, Finite);

   type Scanned is record
      Kind        : Scan_Kind := Bad;
      Negative    : Boolean := False;
      --  The text D.DDDE<n> of a Finite value, and the exponent n of its first digit.
      Literal     : Ada.Strings.Unbounded.Unbounded_String;
      Sci_Exp     : Integer := 0;
      --  The digits of the number without leading and trailing zeros, and the exponent q with
      --  value = digits * 10 ** q.
      Digits_Text : Ada.Strings.Unbounded.Unbounded_String;
      Dec_Exp     : Integer := 0;
   end record;

   function Scan (Text : String) return Scanned is
      Result : Scanned;
      I      : Integer := Text'First;
      Last   : constant Integer := Text'Last;
   begin
      if I <= Last and then (Text (I) = '+' or else Text (I) = '-') then
         Result.Negative := Text (I) = '-';
         I := I + 1;
      end if;
      if I > Last then
         return Result;
      end if;
      declare
         Lower : constant String :=
           Ada.Characters.Handling.To_Lower (Text (I .. Last));
      begin
         if Lower = "inf" or else Lower = "infinity" then
            Result.Kind := Infinite;
            return Result;
         elsif Lower = "nan" then
            Result.Kind := Not_A_Number;
            return Result;
         end if;
      end;
      declare
         Int_First    : constant Integer := I;
         Int_Last     : Integer;
         Frac_First   : Integer;
         Frac_Last    : Integer;
         Exponent     : Integer := 0;
         Exp_Negative : Boolean := False;
      begin
         while I <= Last and then Is_Digit (Text (I)) loop
            I := I + 1;
         end loop;
         Int_Last := I - 1;
         Frac_First := I;
         Frac_Last := I - 1;
         if I <= Last and then Text (I) = '.' then
            I := I + 1;
            Frac_First := I;
            while I <= Last and then Is_Digit (Text (I)) loop
               I := I + 1;
            end loop;
            Frac_Last := I - 1;
         end if;
         if Int_Last < Int_First and then Frac_Last < Frac_First then
            return Result;
         end if;
         if I <= Last and then (Text (I) = 'e' or else Text (I) = 'E') then
            I := I + 1;
            if I <= Last and then (Text (I) = '+' or else Text (I) = '-') then
               Exp_Negative := Text (I) = '-';
               I := I + 1;
            end if;
            if I > Last or else not Is_Digit (Text (I)) then
               return Result;
            end if;
            while I <= Last and then Is_Digit (Text (I)) loop
               if Exponent < 100_000 then
                  Exponent :=
                    Exponent
                    * 10
                    + (Character'Pos (Text (I)) - Character'Pos ('0'));
               end if;
               I := I + 1;
            end loop;
            if Exp_Negative then
               Exponent := -Exponent;
            end if;
         end if;
         if I /= Last + 1 then
            return Result;
         end if;
         declare
            Whole   : constant String :=
              Text (Int_First .. Int_Last) & Text (Frac_First .. Frac_Last);
            Int_Len : constant Integer := Int_Last - Int_First + 1;
            Lead    : Natural := 0;
            Stop    : Natural := Whole'Last;
         begin
            while Lead < Whole'Length and then Whole (Whole'First + Lead) = '0'
            loop
               Lead := Lead + 1;
            end loop;
            if Lead = Whole'Length then
               Result.Kind := Zero;
               return Result;
            end if;
            while Whole (Stop) = '0' loop
               Stop := Stop - 1;
            end loop;
            declare
               Digits_Text : constant String :=
                 Whole (Whole'First + Lead .. Stop);
               Rest        : constant String :=
                 (if Digits_Text'Length > 1
                  then Digits_Text (Digits_Text'First + 1 .. Digits_Text'Last)
                  else "0");
            begin
               Result.Sci_Exp := Int_Len - 1 - Lead + Exponent;
               Result.Kind := Finite;
               Result.Digits_Text :=
                 Ada.Strings.Unbounded.To_Unbounded_String (Digits_Text);
               Result.Dec_Exp := Result.Sci_Exp - (Digits_Text'Length - 1);
               Result.Literal :=
                 Ada.Strings.Unbounded.To_Unbounded_String
                   (Digits_Text (Digits_Text'First)
                    & "."
                    & Rest
                    & "E"
                    & Image (Result.Sci_Exp));
               return Result;
            end;
         end;
      end;
   end Scan;

   Quiet_Nan_Bits : constant Unsigned_64 := 16#7FF8_0000_0000_0000#;
   Inf_Bits       : constant Unsigned_64 := 16#7FF0_0000_0000_0000#;
   Sign_Bit       : constant Unsigned_64 := 16#8000_0000_0000_0000#;

   function With_Sign
     (Bits : Unsigned_64; Negative : Boolean) return Long_Float
   is (Bit_Conv.From_Bits (if Negative then Bits or Sign_Bit else Bits));

   --  A number M * 2 ** E of a binary format with P bits of precision.
   type Quantity is record
      M : Unsigned_64 := 0;
      E : Integer := 0;
   end record;

   --  The compare of the decimal D * 10 ** Q with Num * 2 ** Exp2.
   function Compare_Decimal
     (D : Big; Q : Integer; Num : Unsigned_64; Exp2 : Integer) return Integer
   is
      Left  : Big := D;
      Right : Big := From_Unsigned (Num);
   begin
      Multiply_Power (Left, 10, Natural'Max (Q, 0));
      Multiply_Power (Left, 2, Natural'Max (-Exp2, 0));
      Multiply_Power (Right, 2, Natural'Max (Exp2, 0));
      Multiply_Power (Right, 10, Natural'Max (-Q, 0));
      return Compare (Left, Right);
   end Compare_Decimal;

   --  The exact rounding to nearest even: from a candidate near the value, to the number of the
   --  format that is nearest to D * 10 ** Q. Infinite is True when the value is too large.
   procedure Round_Exact
     (D        : Big;
      Q        : Integer;
      P        : Positive;
      E_Min    : Integer;
      E_Max    : Integer;
      Start    : Quantity;
      Result   : out Quantity;
      Infinite : out Boolean)
   is
      Hidden : constant Unsigned_64 := Shift_Left (Unsigned_64'(1), P - 1);
      Full   : constant Unsigned_64 := Shift_Left (Unsigned_64'(1), P);
      Cand   : Quantity := Start;
      Moved  : Boolean := True;
   begin
      Infinite := False;
      while Moved loop
         Moved := False;
         --  Up: the middle between the candidate and the next number.
         declare
            At_Top : constant Boolean :=
              Cand.M = Full - 1 and then Cand.E = E_Max;
            Order  : constant Integer :=
              Compare_Decimal (D, Q, 2 * Cand.M + 1, Cand.E - 1);
         begin
            if Order > 0 or else (Order = 0 and then Cand.M mod 2 = 1) then
               if At_Top then
                  Infinite := True;
                  return;
               end if;
               Cand.M := Cand.M + 1;
               if Cand.M = Full then
                  Cand.M := Hidden;
                  Cand.E := Cand.E + 1;
               end if;
               Moved := True;
            end if;
         end;
         --  Down: the middle between the previous number and the candidate.
         if not Moved and then Cand.M > 0 then
            declare
               Edge  : constant Boolean :=
                 Cand.M = Hidden and then Cand.E > E_Min;
               Order : constant Integer :=
                 (if Edge
                  then Compare_Decimal (D, Q, 4 * Cand.M - 1, Cand.E - 2)
                  else Compare_Decimal (D, Q, 2 * Cand.M - 1, Cand.E - 1));
            begin
               if Order < 0 or else (Order = 0 and then Cand.M mod 2 = 1) then
                  if Edge then
                     Cand.M := Full - 1;
                     Cand.E := Cand.E - 1;
                  else
                     Cand.M := Cand.M - 1;
                  end if;
                  Moved := True;
               end if;
            end;
         end if;
      end loop;
      Result := Cand;
   end Round_Exact;

   function Decode_64 (Value : Long_Float) return Quantity is
      Bits  : constant Unsigned_64 := Bit_Conv.To_Bits (abs Value);
      Field : constant Unsigned_64 := Shift_Right (Bits, 52) and 16#7FF#;
      Frac  : constant Unsigned_64 := Bits and 16#F_FFFF_FFFF_FFFF#;
   begin
      return
        (if Field = 0
         then (M => Frac, E => -1074)
         else
           (M => Frac + 16#10_0000_0000_0000#, E => Integer (Field) - 1075));
   end Decode_64;

   function Decode_32 (Value : Float) return Quantity is
      Field : constant Integer := Float'Exponent (abs Value) + 126;
   begin
      if Value = 0.0 then
         return (M => 0, E => -149);
      elsif Field <= 0 then
         --  A subnormal: a multiple of 2 ** -149.
         return
           (M =>
              Unsigned_64
                (Long_Float'Rounding (Long_Float (abs Value) * 2.0**149)),
            E => -149);
      else
         return
           (M =>
              Unsigned_64
                (Long_Float'Rounding
                   (Long_Float (abs Value)
                    * 2.0**(24 - Float'Exponent (abs Value)))),
            E => Float'Exponent (abs Value) - 24);
      end if;
   end Decode_32;

   function Encode_64 (Q : Quantity; Negative : Boolean) return Long_Float is
      Hidden : constant Unsigned_64 := 16#10_0000_0000_0000#;
      Bits   : constant Unsigned_64 :=
        (if Q.M < Hidden
         then Q.M
         else Shift_Left (Unsigned_64 (Q.E + 1075), 52) or (Q.M - Hidden));
   begin
      return With_Sign (Bits, Negative);
   end Encode_64;

   function Digits_Big (S : Scanned) return Big
   is (From_Digits (Ada.Strings.Unbounded.To_String (S.Digits_Text)));

   --  The binary64 of the scanned text, rounded to nearest even.
   function Convert (S : Scanned) return Long_Float is
   begin
      case S.Kind is
         when Bad | Zero   =>
            return With_Sign (0, S.Negative);

         when Infinite     =>
            return With_Sign (Inf_Bits, S.Negative);

         when Not_A_Number =>
            return With_Sign (Quiet_Nan_Bits, S.Negative);

         when Finite       =>
            if S.Sci_Exp > 309 then
               return With_Sign (Inf_Bits, S.Negative);
            elsif S.Sci_Exp < -325 then
               return With_Sign (0, S.Negative);
            end if;
            declare
               Guess    : Long_Float;
               Result   : Quantity;
               Infinite : Boolean;
            begin
               begin
                  Guess :=
                    Long_Float'Value
                      (Ada.Strings.Unbounded.To_String (S.Literal));
               exception
                  when Constraint_Error =>
                     Guess := Long_Float'Last;
               end;
               if not Bit_Conv.Is_Finite (Guess) then
                  Guess := Long_Float'Last;
               end if;
               Round_Exact
                 (Digits_Big (S),
                  S.Dec_Exp,
                  53,
                  -1074,
                  971,
                  Decode_64 (Guess),
                  Result,
                  Infinite);
               return
                 (if Infinite
                  then With_Sign (Inf_Bits, S.Negative)
                  else Encode_64 (Result, S.Negative));
            end;
      end case;
   end Convert;

   function Parse_F64 (Text : String) return F64_Result is
      S : constant Scanned := Scan (Text);
   begin
      if S.Kind = Bad then
         return (Ok => False, Failure => Invalid ("text", "invalid f64 text"));
      end if;
      return (Ok => True, Value => Convert (S));
   end Parse_F64;

   function Parse_F32 (Text : String) return F32_Result is
      S        : constant Scanned := Scan (Text);
      Infinity : constant Float := Bit_Conv.From_Bits (16#7F80_0000#);
      Quiet    : constant Float := Bit_Conv.From_Bits (16#7FC0_0000#);

      function Signed (Value : Float) return F32_Result
      is (Ok => True, Value => (if S.Negative then -Value else Value));
   begin
      case S.Kind is
         when Bad          =>
            return
              (Ok => False, Failure => Invalid ("text", "invalid f32 text"));

         when Zero         =>
            return Signed (0.0);

         when Infinite     =>
            return Signed (Infinity);

         when Not_A_Number =>
            return Signed (Quiet);

         when Finite       =>
            if S.Sci_Exp > 39 then
               return Signed (Infinity);
            elsif S.Sci_Exp < -47 then
               return Signed (0.0);
            end if;
            declare
               Wide     : constant Long_Float :=
                 Long_Float'Value
                   (Ada.Strings.Unbounded.To_String (S.Literal));
               Guess    : constant Float :=
                 (if Wide >= 3.4E38 then Float'Last else Float (Wide));
               Result   : Quantity;
               Infinite : Boolean;
            begin
               Round_Exact
                 (Digits_Big (S),
                  S.Dec_Exp,
                  24,
                  -149,
                  104,
                  Decode_32 (Guess),
                  Result,
                  Infinite);
               if Infinite then
                  return Signed (Infinity);
               end if;
               return
                 Signed
                   (Float
                      (Long_Float (Result.M)
                       * Long_Float'Scaling (1.0, Result.E)));
            end;
      end case;
   end Parse_F32;

   ----------------------------------------------------------------------------------------------
   --  Expectation tokens and lists
   ----------------------------------------------------------------------------------------------

   function Starts_With (Text, Prefix : String) return Boolean
   is (Text'Length >= Prefix'Length
       and then Text (Text'First .. Text'First + Prefix'Length - 1) = Prefix);

   function Parse_Expect (Text : String) return Expect_Result is
      Invalid_Token : constant Expect_Result :=
        (Ok      => False,
         Failure => Invalid ("text", "invalid expectation token"));
   begin
      if Text = "-" then
         return (Ok => True, Item => (Kind => Value));
      elsif Text = "NoValue" then
         return (Ok => True, Item => (Kind => No_Value));
      elsif Text = "Io" then
         return (Ok => True, Item => (Kind => Io));
      elsif Starts_With (Text, "InvalidInput:") then
         declare
            Name : constant String := Text (Text'First + 13 .. Text'Last);
         begin
            if Name'Length = 0 or else Name'Length > Max_Text then
               return Invalid_Token;
            end if;
            for C of Name loop
               if not (Is_Digit (C)
                       or else C in 'a' .. 'z'
                       or else C in 'A' .. 'Z'
                       or else C = '_')
               then
                  return Invalid_Token;
               end if;
            end loop;
            return
              (Ok   => True,
               Item => (Kind => Invalid_Input, Name => To_Text (Name)));
         end;
      elsif Starts_With (Text, "Format:") then
         declare
            Line : constant String := Text (Text'First + 7 .. Text'Last);
            Max  : constant String := "18446744073709551615";
         begin
            if Line'Length = 0
              or else Line (Line'First) = '0'
              or else Line'Length > Max'Length
              or else (Line'Length = Max'Length and then Line > Max)
            then
               return Invalid_Token;
            end if;
            for C of Line loop
               if not Is_Digit (C) then
                  return Invalid_Token;
               end if;
            end loop;
            return
              (Ok   => True,
               Item => (Kind => Format, Line => Unsigned_64'Value (Line)));
         end;
      end if;
      return Invalid_Token;
   end Parse_Expect;

   function List (Text : String; Separator : Character) return List_Result is
      N     : Natural := 1;
      Empty : Boolean := Text'Length = 0;
      Run   : Natural := 0;
   begin
      if Separator /= ',' and then Separator /= ';' then
         return
           (Ok      => False,
            Failure => Invalid ("separator", "must be comma or semicolon"));
      elsif Text = "-" then
         return (Ok => True, Count => 0);
      end if;
      for C of Text loop
         if C = Separator then
            N := N + 1;
            Empty := Empty or else Run = 0;
            Run := 0;
         else
            Run := Run + 1;
         end if;
      end loop;
      if Empty or else Run = 0 then
         return
           (Ok      => False,
            Failure => Invalid ("text", "list items must not be empty"));
      end if;
      return (Ok => True, Count => N);
   end List;

   function List_Item
     (Text : String; Separator : Character; N : Positive) return String
   is
      Start : Integer := Text'First;
      Seen  : Positive := 1;
   begin
      if Text = "-" then
         return "";
      end if;
      for I in Text'Range loop
         if Text (I) = Separator then
            if Seen = N then
               return Text (Start .. I - 1);
            end if;
            Seen := Seen + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Seen = N then Text (Start .. Text'Last) else "");
   end List_Item;

   ----------------------------------------------------------------------------------------------
   --  The shortest text of a binary64
   ----------------------------------------------------------------------------------------------

   --  The digits P of the number rounded to P digits (half to even), and the exponent shift.
   procedure Round_To
     (Exact : String; P : Positive; Result : out String; Carried : out Boolean)
   is
      Cut : String (1 .. P) := [others => '0'];
      Up  : Boolean := False;
   begin
      Carried := False;
      if Exact'Length <= P then
         Cut (1 .. Exact'Length) := Exact;
      else
         Cut := Exact (Exact'First .. Exact'First + P - 1);
         declare
            Rest           : constant String :=
              Exact (Exact'First + P .. Exact'Last);
            Others_Nonzero : Boolean := False;
         begin
            for K in Rest'First + 1 .. Rest'Last loop
               if Rest (K) /= '0' then
                  Others_Nonzero := True;
               end if;
            end loop;
            if Rest (Rest'First) > '5' then
               Up := True;
            elsif Rest (Rest'First) = '5' then
               Up :=
                 Others_Nonzero
                 or else (Character'Pos (Cut (P)) - Character'Pos ('0')) mod 2
                         = 1;
            end if;
         end;
      end if;
      if Up then
         declare
            K : Integer := P;
         begin
            while K >= 1 and then Cut (K) = '9' loop
               Cut (K) := '0';
               K := K - 1;
            end loop;
            if K >= 1 then
               Cut (K) := Character'Succ (Cut (K));
            else
               Cut (1) := '1';
               Carried := True;
            end if;
         end;
      end if;
      Result := Cut;
   end Round_To;

   function Write_Repr_F64 (X : Long_Float) return String is
      Bits     : constant Unsigned_64 := Bit_Conv.To_Bits (X);
      Negative : constant Boolean := (Bits and Sign_Bit) /= 0;
      Sign     : constant String := (if Negative then "-" else "");
      Field    : constant Unsigned_64 := Shift_Right (Bits, 52) and 16#7FF#;
      Fraction : constant Unsigned_64 := Bits and 16#F_FFFF_FFFF_FFFF#;
   begin
      if Field = 16#7FF# then
         return
           (if Fraction /= 0 then "nan" elsif Negative then "-inf" else "inf");
      elsif Field = 0 and then Fraction = 0 then
         return Sign & "0.0";
      end if;
      declare
         Mantissa  : constant Unsigned_64 :=
           (if Field = 0 then Fraction else Fraction + 16#10_0000_0000_0000#);
         Exponent  : constant Integer :=
           (if Field = 0 then 1 else Integer (Field)) - 1075;
         Value     : Big;
         Shift     : constant Natural :=
           (if Exponent < 0 then -Exponent else 0);
         Remaining : Integer := abs Exponent;
      begin
         Value.Limbs (0) := Mantissa mod Limb_Base;
         Value.Limbs (1) := Mantissa / Limb_Base;
         Value.Used := 2;
         while Remaining > 0 loop
            declare
               Step   : constant Natural :=
                 Natural'Min (Remaining, (if Exponent < 0 then 13 else 29));
               Factor : Unsigned_64 := 1;
            begin
               for K in 1 .. Step loop
                  Factor := Factor * (if Exponent < 0 then 5 else 2);
               end loop;
               Multiply (Value, Factor);
               Remaining := Remaining - Step;
            end;
         end loop;
         declare
            Exact : constant String := Decimal_Digits (Value);
            --  The exponent of the first digit of the exact text.
            Top   : constant Integer := Exact'Length - 1 - Shift;
            Mag   : constant Long_Float := abs X;
         begin
            for P in 1 .. 17 loop
               declare
                  Cut     : String (1 .. P);
                  Carried : Boolean;
               begin
                  Round_To (Exact, P, Cut, Carried);
                  declare
                     Ex   : constant Integer :=
                       Top + (if Carried then 1 else 0);
                     Text : constant String :=
                       Cut (1)
                       & "."
                       & (if P > 1 then Cut (2 .. P) else "0")
                       & "E"
                       & Image (Ex);
                     Back : constant F64_Result := Parse_F64 (Text);
                  begin
                     if (Back.Ok and then Back.Value = Mag) or else P = 17 then
                        declare
                           Last : Natural := P;
                        begin
                           while Last > 1 and then Cut (Last) = '0' loop
                              Last := Last - 1;
                           end loop;
                           declare
                              Dg : constant String := Cut (1 .. Last);
                           begin
                              if Ex >= -4 and then Ex < 16 then
                                 if Ex >= 0 then
                                    if Dg'Length <= Ex + 1 then
                                       return
                                         Sign
                                         & Dg
                                         & Zeros (Ex + 1 - Dg'Length)
                                         & ".0";
                                    end if;
                                    return
                                      Sign
                                      & Dg (1 .. Ex + 1)
                                      & "."
                                      & Dg (Ex + 2 .. Dg'Last);
                                 end if;
                                 return Sign & "0." & Zeros (-Ex - 1) & Dg;
                              end if;
                              declare
                                 Digits_Of_Exp : constant String :=
                                   Image (abs Ex);
                              begin
                                 return
                                   Sign
                                   & Dg (1)
                                   & (if Dg'Length > 1
                                      then "." & Dg (2 .. Dg'Last)
                                      else "")
                                   & "e"
                                   & (if Ex < 0 then "-" else "+")
                                   & (if Digits_Of_Exp'Length < 2
                                      then "0"
                                      else "")
                                   & Digits_Of_Exp;
                              end;
                           end;
                        end;
                     end if;
                  end;
               end;
            end loop;
         end;
      end;
      return Sign & "0.0";
   end Write_Repr_F64;

end Ricemath_Verify.Fields;
