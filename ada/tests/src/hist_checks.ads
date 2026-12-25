--  The checks for the histogram functions. Each returns the number of failed checks and prints
--  each failure. The AUnit routines call them.

package Hist_Checks is

   --  Replay of the x_bin and error_bin rows of exact.tsv.
   function Replay return Natural;

   --  One wrong input for each function, and the counts of a histogram.
   function Wrong_Inputs return Natural;

   --  Replay of tests/data/histogram_merge.tsv: merge_histograms, histogram_total, error_quantile.
   function Merge_Replay return Natural;

   --  One wrong input for each of the three functions, and saturation.
   function Merge_Wrong_Inputs return Natural;

end Hist_Checks;
