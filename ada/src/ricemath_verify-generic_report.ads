with Ricemath_Verify.Generic_Score;
with Ricemath_Verify.Generic_Tolerance;
with Ricemath_Verify.Generic_Verify;

--  The function of src/report.rs: write_markdown.

generic
   type Real is digits <>;
   with package V is new Ricemath_Verify.Generic_Verify (Real, others => <>);
   with package T is new Ricemath_Verify.Generic_Tolerance (Real, V);
   with package S is new Ricemath_Verify.Generic_Score (Real, V, T);
package Ricemath_Verify.Generic_Report is

   --  The markdown report of a score. The title is written as given; each line ends with a
   --  line feed.
   function Write_Markdown (Title : String; Item : S.Score) return String;

end Ricemath_Verify.Generic_Report;
