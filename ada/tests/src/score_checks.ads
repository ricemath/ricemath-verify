--  The checks for the score and report functions. Each returns the number of failed checks and
--  prints each failure. The AUnit routines call them.

package Score_Checks is

   --  Replay of the write_summary rows of exact.tsv: the text is equal to the text of Rust.
   function Replay_Float return Natural;
   function Replay_Long_Float return Natural;

   --  One wrong input for each function.
   function Wrong_Inputs return Natural;

end Score_Checks;
