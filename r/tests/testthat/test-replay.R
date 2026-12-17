# Given each function of the header, when called from R, then its result agrees with the fixtures.

skip_if(is.na(fixture_dir()), "fixture directory not found")

one <- function(text) list(hex_to_double(text))
exact_value <- function(row, y) (row[5] == "nan" && is.nan(y)) || same_number(hex_to_double(row[5]), y) || identical(double_to_hex(y), row[5])

test_that("abs_error replays exact.tsv", {
  n <- replay("exact.tsv", "abs_error", "f64", pair_args, rm_abs_error, exact_value)
  expect_gt(n, 100)
})

test_that("ulp_size replays exact.tsv", {
  replay("exact.tsv", "ulp_size", "f64", one, rm_ulp_size, exact_value)
})

test_that("ulp_distance replays exact.tsv", {
  check <- function(row, y) if (row[5] == "none") is.na(y) else y == as.numeric(row[5])
  replay("exact.tsv", "ulp_distance", "f64", pair_args, rm_ulp_distance, check)
})

test_that("class replays exact.tsv", {
  replay("exact.tsv", "class", "f64", one, rm_class, function(row, y) identical(y, row[5]))
})

test_that("class_match replays exact.tsv", {
  check <- function(row, y) identical(y, row[5] == "true")
  replay("exact.tsv", "class_match", "f64", pair_args, rm_class_match, check)
})

test_that("parse_f64 replays exact.tsv", {
  text_arg <- function(text) list(gsub("\\\\t", "\t", gsub("\\\\\\\\", "\\\\", text)))
  replay("exact.tsv", "parse_f64", "f64", text_arg, rm_parse_f64, exact_value)
})

test_that("max_abs_error replays exact.tsv", {
  check <- function(row, y) {
    parts <- strsplit(row[5], "@", fixed = TRUE)[[1]]
    same_number(hex_to_double(parts[1]), y[1]) && y[2] == as.numeric(parts[2]) + 1
  }
  replay("exact.tsv", "max_abs_error", "f64", pair_args, rm_max_abs_error, check)
})

test_that("rel_error replays values.tsv", {
  replay("values.tsv", "rel_error", "f64", pair_args, rm_rel_error, within_bound)
})

test_that("ulp_error replays values.tsv", {
  replay("values.tsv", "ulp_error", "f64", pair_args, rm_ulp_error, within_bound)
})

test_that("l2_norm replays values.tsv", {
  replay("values.tsv", "l2_norm", "f64", function(t) list(vector_arg(t)), rm_l2_norm, within_bound)
})

test_that("rel_l2_error replays values.tsv", {
  replay("values.tsv", "rel_l2_error", "f64", pair_args, rm_rel_l2_error, within_bound)
})

test_that("rel_max_error replays values.tsv", {
  replay("values.tsv", "rel_max_error", "f64", pair_args, rm_rel_max_error, within_bound)
})

test_that("functions without a fixture agree with the C result", {
  expect_equal(rm_l1_norm(c(3, -4)), 7)
  expect_equal(rm_rel_l1_error(c(1, 2), c(1, 2)), 0)
  expect_equal(rm_signed_ulp_error(1, 1), 0)
  expect_equal(rm_min_abs(1, 1.25), 0.25)
  expect_equal(rm_max_ulp_distance(c(1, 2), c(1, 2)), c(0, 1))
  expect_equal(rm_max_ulp_error(c(1, 2), c(1, 2)), c(0, 1))
  expect_equal(rm_min_rel(2, 2.5), 0.25)
  expect_length(rm_growth_fit(c(10, 100, 1000), c(1e-15, 1e-14, 1e-13)), 2)
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+")
})
