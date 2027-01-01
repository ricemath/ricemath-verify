with AUnit.Assertions;
with Field_Checks;
with Gap_Checks;
with Hist_Checks;
with Score_Checks;
with Table_Checks;
with Tv_Checks;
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

   procedure Tv_Replay_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Tv_Checks.Replay_Float = 0, "tolerance and vector replay, Float");
   end Tv_Replay_Float;

   procedure Tv_Replay_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Tv_Checks.Replay_Long_Float = 0, "tolerance and vector replay, Long_Float");
   end Tv_Replay_Long_Float;

   procedure Tv_Wrong_Inputs_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Tv_Checks.Wrong_Inputs_Float = 0, "wrong inputs, tolerance and vector, Float");
   end Tv_Wrong_Inputs_Float;

   procedure Tv_Wrong_Inputs_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Tv_Checks.Wrong_Inputs_Long_Float = 0, "wrong inputs, tolerance and vector, Long_Float");
   end Tv_Wrong_Inputs_Long_Float;

   procedure Hist_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Hist_Checks.Replay = 0, "histogram replay of the reference file");
   end Hist_Replay;

   procedure Hist_Wrong_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Hist_Checks.Wrong_Inputs = 0, "histogram wrong inputs and counts");
   end Hist_Wrong_Inputs;

   procedure Hist_Merge_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Hist_Checks.Merge_Replay = 0, "merge_histograms, histogram_total, error_quantile replay");
   end Hist_Merge_Replay;

   procedure Hist_Merge_Wrong_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Hist_Checks.Merge_Wrong_Inputs = 0, "merge, total and quantile wrong inputs");
   end Hist_Merge_Wrong_Inputs;

   procedure Score_Replay_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Score_Checks.Replay_Float = 0, "score summary replay, Float");
   end Score_Replay_Float;

   procedure Score_Replay_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Score_Checks.Replay_Long_Float = 0, "score summary replay, Long_Float");
   end Score_Replay_Long_Float;

   procedure Score_Wrong_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Score_Checks.Wrong_Inputs = 0, "score wrong inputs");
   end Score_Wrong_Inputs;

   procedure Field_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Field_Checks.Replay = 0, "field replay of the reference file");
   end Field_Replay;

   procedure Field_Wrong_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Field_Checks.Wrong_Inputs = 0, "field wrong inputs");
   end Field_Wrong_Inputs;

   procedure Table_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Table_Checks.Replay = 0, "table replay of the reference file");
   end Table_Replay;

   procedure Table_Wrong_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Table_Checks.Wrong_Inputs = 0, "table wrong inputs");
   end Table_Wrong_Inputs;

   procedure Gap_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Gap_Checks.Replay = 0, "eight gap functions replay");
   end Gap_Replay;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Gap_Replay'Access, "eight gap functions replay");
      Register_Routine (T, Error_Texts'Access, "each error text");
      Register_Routine (T, Replay_Float'Access, "replay of the reference files, Float");
      Register_Routine (T, Replay_Long_Float'Access, "replay of the reference files, Long_Float");
      Register_Routine (T, Edges_Float'Access, "zero, infinity, NaN, smallest, Float");
      Register_Routine (T, Edges_Long_Float'Access, "zero, infinity, NaN, smallest, Long_Float");
      Register_Routine (T, Tv_Replay_Float'Access, "tolerance and vector replay, Float");
      Register_Routine (T, Tv_Replay_Long_Float'Access, "tolerance and vector replay, Long_Float");
      Register_Routine
        (T, Tv_Wrong_Inputs_Float'Access, "wrong inputs, tolerance and vector, Float");
      Register_Routine
        (T, Tv_Wrong_Inputs_Long_Float'Access, "wrong inputs, tolerance and vector, Long_Float");
      Register_Routine (T, Hist_Replay'Access, "histogram replay of the reference file");
      Register_Routine (T, Hist_Wrong_Inputs'Access, "histogram wrong inputs and counts");
      Register_Routine
        (T, Hist_Merge_Replay'Access, "merge_histograms, histogram_total, error_quantile replay");
      Register_Routine
        (T, Hist_Merge_Wrong_Inputs'Access, "merge, total and quantile wrong inputs");
      Register_Routine (T, Score_Replay_Float'Access, "score summary replay, Float");
      Register_Routine (T, Score_Replay_Long_Float'Access, "score summary replay, Long_Float");
      Register_Routine (T, Score_Wrong_Inputs'Access, "score wrong inputs");
      Register_Routine (T, Field_Replay'Access, "field replay of the reference file");
      Register_Routine (T, Field_Wrong_Inputs'Access, "field wrong inputs");
      Register_Routine (T, Table_Replay'Access, "table replay of the reference file");
      Register_Routine (T, Table_Wrong_Inputs'Access, "table wrong inputs");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_verify");
   end Name;

end Ricemath_Verify_Tests;
