# Given input the C library rejects, when a function is called, then the caller gets an R error
# and the R process goes on.

test_that("a number the library rejects raises an R error naming the argument", {
  expect_error(rm_abs_error(1, Inf), "got")
  expect_error(rm_abs_error(NaN, 1), "expected")
  expect_error(rm_l2_norm(c(1, NaN)), "x")
})

test_that("a wrong R type raises an R error", {
  expect_error(rm_abs_error("a", 1), "single number")
  expect_error(rm_abs_error(c(1, 2), 1), "single number")
  expect_error(rm_l2_norm("a"), "numeric vector")
  expect_error(rm_parse_f64(1), "single text")
  expect_error(rm_parse_f64(NA_character_), "single text")
})

test_that("vectors of different length raise an R error", {
  expect_error(rm_rel_l2_error(c(1, 2), 1))
  expect_error(rm_max_abs_error(c(1, 2), c(1)))
})

test_that("the process goes on after an error", {
  expect_error(rm_abs_error(1, Inf))
  expect_equal(rm_abs_error(1, 1.25), 0.25)
  expect_error(rm_parse_f64("not a number"))
  expect_equal(rm_parse_f64("2.5"), 2.5)
})

test_that("the example of the page gives its output", {
  expect_equal(rm_abs_error(1, 1.25), 0.25)
  expect_equal(rm_l2_norm(c(3, 4)), 5)
})
