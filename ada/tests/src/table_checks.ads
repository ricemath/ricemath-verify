--  The checks for the table functions. Each returns the number of failed checks and prints each
--  failure. The AUnit routines call them.

package Table_Checks is

   --  Replay of the parse_table and read_file rows of exact.tsv.
   function Replay return Natural;

   --  One wrong input for each function.
   function Wrong_Inputs return Natural;

end Table_Checks;
