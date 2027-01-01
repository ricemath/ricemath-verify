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
# An axis is list(kind = 0L, lo = 0, hi = 4). Cases are list(x = numeric, ulps = character):
# ulps are decimal integer texts that keep all 64 bits, and NA means no distance.
rm_merge_histograms <- function(axis, cases, from, from_cases) {
  .Call(rm_c_merge_histograms, axis$kind, axis$lo, axis$hi, cases$x, cases$ulps,
        from$kind, from$lo, from$hi, from_cases$x, from_cases$ulps)
}
rm_histogram_total <- function(axis, cases) {
  .Call(rm_c_histogram_total, axis$kind, axis$lo, axis$hi, cases$x, cases$ulps)
}
rm_error_quantile <- function(axis, cases, num, den) {
  .Call(rm_c_error_quantile, axis$kind, axis$lo, axis$hi, cases$x, cases$ulps, num, den)
}
rm_version <- function() .Call(rm_c_version)

rm_check <- function(tolerance, expected, got) .Call(rm_c_check, tolerance, expected, got)
rm_first_passing <- function(tiers, expected, got) .Call(rm_c_first_passing, tiers, expected, got)
rm_x_bin <- function(axis, bins, x) .Call(rm_c_x_bin, axis$kind, axis$lo, axis$hi, bins, x)
rm_error_bin <- function(bins, ulps) .Call(rm_c_error_bin, bins, ulps)
rm_parse_expect <- function(text) .Call(rm_c_parse_expect, text)
rm_parse_table <- function(text) .Call(rm_c_parse_table, text)
rm_read_file <- function(path) .Call(rm_c_read_file, path)
rm_write_repr_f64 <- function(x) .Call(rm_c_write, 0L, x, "")
rm_write_summary <- function(score) .Call(rm_c_write, 1L, score, "")
rm_write_markdown <- function(title, score) .Call(rm_c_write, 2L, score, title)
