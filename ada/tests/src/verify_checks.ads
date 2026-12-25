--  The checks of the tests. Each returns the number of failed checks and prints each failure.
--  They need no test framework: the AUnit routines call them.

package Verify_Checks is

   --  Every error text of src/error.rs, the class names and the version.
   function Error_Texts return Natural;

   --  Replay of the rows of exact.tsv and values.tsv for the seven functions.
   function Replay_Float return Natural;
   function Replay_Long_Float return Natural;

   --  Zero, infinity, NaN and the smallest numbers.
   function Edges_Float return Natural;
   function Edges_Long_Float return Natural;

end Verify_Checks;
