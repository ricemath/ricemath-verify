# Copyright (c) 2026 Kevin J. Rice. R functions over the C library of ricemath-verify.

class_names <- c("nan", "-inf", "-normal", "-subnormal", "-zero", "+zero",
                 "+subnormal", "+normal", "+inf")

# Each function checks nothing itself: the C library checks the input and an error
# of the library becomes an R error (a condition that the caller can catch).

rm_class <- function(x) class_names[.Call(rm_c_class, x) + 1L]
rm_class_match <- function(expected, got) .Call(rm_c_class_match, expected, got)
rm_abs_error <- function(expected, got) .Call(rm_c_abs_error, expected, got)
rm_rel_error <- function(expected, got) .Call(rm_c_rel_error, expected, got)
rm_ulp_distance <- function(a, b) .Call(rm_c_ulp_distance, a, b)
rm_ulp_size <- function(x) .Call(rm_c_ulp_size, x)
rm_ulp_error <- function(oracle, got) .Call(rm_c_ulp_error, oracle, got)
rm_signed_ulp_error <- function(oracle, got) .Call(rm_c_signed_ulp_error, oracle, got)
rm_parse_f64 <- function(text) .Call(rm_c_parse_f64, text)
rm_min_abs <- function(expected, got) .Call(rm_c_min_abs, expected, got)
rm_min_rel <- function(expected, got) .Call(rm_c_min_rel, expected, got)
rm_l2_norm <- function(x) .Call(rm_c_l2_norm, x)
rm_l1_norm <- function(x) .Call(rm_c_l1_norm, x)
rm_rel_l2_error <- function(expected, got) .Call(rm_c_rel_l2_error, expected, got)
rm_rel_max_error <- function(expected, got) .Call(rm_c_rel_max_error, expected, got)
rm_rel_l1_error <- function(expected, got) .Call(rm_c_rel_l1_error, expected, got)
rm_max_abs_error <- function(expected, got) .Call(rm_c_max_abs_error, expected, got)
rm_max_ulp_error <- function(oracle, got) .Call(rm_c_max_ulp_error, oracle, got)
rm_max_ulp_distance <- function(expected, got) .Call(rm_c_max_ulp_distance, expected, got)
rm_growth_fit <- function(sizes, errors) .Call(rm_c_growth_fit, sizes, errors)
rm_version <- function() .Call(rm_c_version)
