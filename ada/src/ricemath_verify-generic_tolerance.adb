package body Ricemath_Verify.Generic_Tolerance is

   use type Interfaces.Unsigned_64;

   function Abs_Rel_Tier (Abs_Bound, Rel_Bound : Real) return Tolerance_Result
   is
   begin
      if not V.Is_Finite (Abs_Bound) or else Abs_Bound < 0.0 then
         return
           (Ok      => False,
            Failure => Invalid ("abs", "must be finite and not below 0"));
      elsif not V.Is_Finite (Rel_Bound) or else Rel_Bound < 0.0 then
         return
           (Ok      => False,
            Failure => Invalid ("rel", "must be finite and not below 0"));
      end if;
      return
        (Ok    => True,
         Value =>
           (Kind => Abs_Rel, Abs_Bound => Abs_Bound, Rel_Bound => Rel_Bound));
   end Abs_Rel_Tier;

   function Ulps_Tier (N : Interfaces.Unsigned_64) return Tolerance
   is (Kind => Ulps, Count => N);

   function Check (Tier : Tolerance; Expected, Got : Real) return Check_Result
   is
   begin
      if Tier.Kind = Abs_Rel then
         declare
            R : constant Tolerance_Result :=
              Abs_Rel_Tier (Tier.Abs_Bound, Tier.Rel_Bound);
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            end if;
         end;
      end if;
      if not V.Is_Finite (Expected) or else not V.Is_Finite (Got) then
         return (Ok => True, Passed => V.Class_Match (Expected, Got));
      end if;
      case Tier.Kind is
         when Ulps    =>
            declare
               D : constant V.Distance_Result :=
                 V.Ulp_Distance (Expected, Got);
            begin
               return
                 (Ok     => True,
                  Passed => D.Has_Value and then D.Value <= Tier.Count);
            end;

         when Abs_Rel =>
            if Expected = 0.0
              and then Tier.Abs_Bound = 0.0
              and then Tier.Rel_Bound > 0.0
            then
               return
                 (Ok      => False,
                  Failure =>
                    Invalid
                      ("expected", "is 0 and the tolerance is relative only"));
            end if;
            declare
               Diff  : constant Real := abs (Got - Expected);
               Bound : constant Real :=
                 Tier.Abs_Bound + Tier.Rel_Bound * abs Expected;
            begin
               return (Ok => True, Passed => Diff <= Bound);
            end;
      end case;
   end Check;

   function First_Passing
     (Tiers : Tier_Array; Expected, Got : Real) return Tier_Result is
   begin
      if Tiers'Length = 0 then
         return
           (Ok => False, Failure => Invalid ("tiers", "must not be empty"));
      end if;
      for I in Tiers'Range loop
         declare
            R : constant Check_Result := Check (Tiers (I), Expected, Got);
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            elsif R.Passed then
               return (Ok => True, Found => True, Index => I - Tiers'First);
            end if;
         end;
      end loop;
      return (Ok => True, Found => False, Index => 0);
   end First_Passing;

   function Min_Abs (Expected, Got : Real) return V.Real_Result
   is (V.Abs_Error (Expected, Got));

   function Min_Rel (Expected, Got : Real) return V.Real_Result is
      D    : constant V.Real_Result := Min_Abs (Expected, Got);
      Low  : Interfaces.Unsigned_64 := 0;
      High : Interfaces.Unsigned_64 := V.To_Bits (Real'Last);
      Mid  : Interfaces.Unsigned_64;
   begin
      --  Validate both arguments before the relative-only zero rule.
      if not V.Is_Finite (Expected) or else not V.Is_Finite (Got) then
         return D;
      elsif Expected = 0.0 then
         return
           (Ok      => False,
            Failure =>
              Invalid ("expected", "is 0 and the tolerance is relative only"));
      elsif not D.Ok then
         return D;
      elsif D.Value = 0.0 then
         return (Ok => True, Value => 0.0);
      elsif Real'Last * abs Expected < D.Value then
         return (Ok => False, Failure => Not_Finite_Value);
      end if;
      --  Positive IEEE bit patterns are ordered. Bisection finds the first
      --  passing rounded product, including long subnormal plateaus.
      while High - Low > 1 loop
         Mid := Low + (High - Low) / 2;
         if V.From_Bits (Mid) * abs Expected < D.Value then
            Low := Mid;
         else
            High := Mid;
         end if;
      end loop;
      return (Ok => True, Value => V.From_Bits (High));
   end Min_Rel;

end Ricemath_Verify.Generic_Tolerance;
