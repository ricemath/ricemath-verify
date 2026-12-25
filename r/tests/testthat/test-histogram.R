# Given tests/data/histogram_merge.tsv, when each row runs, then the result equals the value
# column, or the R error names the argument of the error column.

histogram_cases <- function(text) {
  if (text == "-") {
    return(list(x = numeric(0), ulps = character(0)))
  }
  pairs <- strsplit(strsplit(text, ",", fixed = TRUE)[[1]], ":", fixed = TRUE)
  list(x = vapply(pairs, function(p) as.numeric(p[1]), numeric(1)),
       ulps = vapply(pairs, function(p) if (p[2] == "none") NA_character_ else p[2], character(1)))
}

test_that("the histogram functions agree with the reference rows", {
  path <- file.path(fixture_dir(), "..", "data", "histogram_merge.tsv")
  skip_if(!file.exists(path), "the reference data is in the repository only")
  lines <- readLines(path, encoding = "UTF-8")
  rows <- strsplit(lines[!startsWith(lines, "#") & !startsWith(lines, "function")], "\t", fixed = TRUE)
  rows <- lapply(rows, function(r) c(r, rep("", 6 - length(r))))
  seen <- 0L
  failures <- 0L
  for (r in rows) {
    parts <- strsplit(r[3], "|", fixed = TRUE)[[1]]
    a <- parts[1]
    b <- if (length(parts) > 1) parts[2] else ""
    axis <- list(kind = 0L, lo = 0, hi = 4)
    if (r[1] == "merge_histograms") {
      from <- list(kind = 0L, lo = 0, hi = if (r[4] == "-") 4 else 8)
      call <- function() rm_merge_histograms(axis, histogram_cases(a), from, histogram_cases(b))
    } else if (r[1] == "histogram_total") {
      call <- function() rm_histogram_total(axis, histogram_cases(a))
    } else {
      q <- strsplit(b, "/", fixed = TRUE)[[1]]
      call <- function() rm_error_quantile(axis, histogram_cases(a), q[1], q[2])
    }
    if (r[4] == "-") {
      got <- call()
      text <- switch(r[1],
        merge_histograms = paste(format(got, scientific = FALSE, trim = TRUE), collapse = ","),
        histogram_total = got,
        if (is.na(got)) "none" else as.character(got))
      expect_identical(text, r[5], info = r[3])
    } else {
      field <- strsplit(r[4], ":", fixed = TRUE)[[1]][2]
      expect_error(call(), field, info = r[3])
      failures <- failures + 1L
    }
    seen <- seen + 1L
  }
  expect_identical(seen, 38L)
  expect_identical(failures, 4L)
})

test_that("a text that is not an unsigned integer raises an R error", {
  axis <- list(kind = 0L, lo = 0, hi = 4)
  none <- list(x = numeric(0), ulps = character(0))
  expect_error(rm_error_quantile(axis, none, "-1", "2"), "unsigned integer")
  expect_error(rm_error_quantile(axis, none, 1, 2), "integer text")
  expect_error(rm_histogram_total(axis, list(x = 1, ulps = "x")), "unsigned integer")
  expect_equal(rm_histogram_total(axis, none), "0")
})
