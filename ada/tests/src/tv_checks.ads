--  The checks for the tolerance and vector functions. Each returns the number of failed checks and
--  prints each failure. The AUnit routines call them.

package Tv_Checks is

   --  Replay of the rows of exact.tsv and values.tsv for check, first_passing, l2_norm,
   --  rel_l2_error, rel_max_error and max_abs_error.
   function Replay_Float return Natural;
   function Replay_Long_Float return Natural;

   --  One wrong input for each function.
   function Wrong_Inputs_Float return Natural;
   function Wrong_Inputs_Long_Float return Natural;

end Tv_Checks;
