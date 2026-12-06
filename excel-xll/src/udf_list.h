/* C name, Excel id, call shape, function help (including result units). */
UDF(class, CLASS, unary_tag, "Classify a double by its bit pattern. Unitless class number 0..8.")
UDF(class_match, CLASS_MATCH, binary_tag, "Test whether the computed value meets the expected class rules. Unitless 0 or 1; signed zeros must match signs.")
UDF(abs_error, ABS_ERROR, binary_num, "Compute the absolute error rounded once to double precision. Nonnegative error in the input units; NUM if the result overflows.")
UDF(rel_error, REL_ERROR, binary_num, "Compute the absolute difference divided by the magnitude of the expected value. Nonnegative unitless relative error; NUM if the result overflows.")
