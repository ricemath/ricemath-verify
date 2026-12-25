--  The checks for the field functions. Each returns the number of failed checks and prints each
--  failure. The AUnit routines call them.

package Field_Checks is

   --  Replay of the parse_f64, parse_f32, parse_expect, list and write_repr_f64 rows of exact.tsv.
   function Replay return Natural;

   --  One wrong input for each function.
   function Wrong_Inputs return Natural;

end Field_Checks;
