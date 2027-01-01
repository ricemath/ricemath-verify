# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### write_repr_f32

**In plain words:** Gives you a short written form of a number that can be read back without changing its value. Use it when saving calculation results as text for another program.

### signed_ulp_error

**In plain words:** Tells you how far a result lies above or below a trusted value, measured against the spacing of stored numbers near that value. Use it when checking whether a calculation tends to give answers that are too high or too low.

### max_ulp_error

**In plain words:** Finds the largest error in a list and its first position, measured against the spacing of stored numbers near each trusted value. Fractions of that spacing count too. Use it to locate the worst result in a calculation report.

### growth_fit

**In plain words:** Estimates how calculation errors change as the amount of work grows. Use it when comparing errors from calculations on shorter and longer lists.

### min_abs

**In plain words:** Finds the smallest allowed difference that lets a result pass a check against a trusted value. Use it when setting an error limit in the same units as a measurement.

### min_rel

**In plain words:** Finds the smallest allowed difference relative to a trusted value that lets a result pass a check. Use it when setting an error limit for measurements of different sizes; the trusted value must not be zero.

### l1_norm

**In plain words:** Gives you the total size of a list by adding the size of each entry without its sign. Use it when summarizing changes in a worksheet without letting increases and decreases cancel each other.

### rel_l1_error

**In plain words:** Tells you the total size of the differences between two lists relative to the total size of the trusted list, ignoring signs in both totals. Use it when comparing a worksheet of calculated results with trusted results.

### max_ulp_distance

**In plain words:** Counts the largest gap between matching entries in two lists in whole steps between stored numbers, and gives its first position. Use it to find which calculation result is furthest from its trusted result by this count.
