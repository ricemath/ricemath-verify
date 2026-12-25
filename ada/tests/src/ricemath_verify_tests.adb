with AUnit.Assertions;
with Verify_Checks;

package body Ricemath_Verify_Tests is

   procedure Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Verify_Checks.Error_Texts = 0, "error texts");
   end Error_Texts;

   procedure Replay_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Verify_Checks.Replay_Float = 0, "replay Float");
   end Replay_Float;

   procedure Replay_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Verify_Checks.Replay_Long_Float = 0, "replay Long_Float");
   end Replay_Long_Float;

   procedure Edges_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Verify_Checks.Edges_Float = 0, "edges Float");
   end Edges_Float;

   procedure Edges_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Verify_Checks.Edges_Long_Float = 0, "edges Long_Float");
   end Edges_Long_Float;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Error_Texts'Access, "each error text");
      Register_Routine (T, Replay_Float'Access, "replay of the reference files, Float");
      Register_Routine (T, Replay_Long_Float'Access, "replay of the reference files, Long_Float");
      Register_Routine (T, Edges_Float'Access, "zero, infinity, NaN, smallest, Float");
      Register_Routine (T, Edges_Long_Float'Access, "zero, infinity, NaN, smallest, Long_Float");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_verify");
   end Name;

end Ricemath_Verify_Tests;
