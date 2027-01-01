# Given generated reference rows, when the R wrappers run, then values and errors agree.
unescape_text <- function(text) {
  chars <- strsplit(text, "", fixed = TRUE)[[1]]
  out <- character(0)
  i <- 1L
  while (i <= length(chars)) {
    ch <- chars[i]
    if (ch == "\\" && i < length(chars)) {
      i <- i + 1L
      ch <- switch(chars[i], t = "\t", n = "\n", r = "\r", chars[i])
    }
    out <- c(out, ch)
    i <- i + 1L
  }
  paste0(out, collapse = "")
}

tolerance_arg <- function(text) {
  p <- strsplit(text, ":", fixed = TRUE)[[1]]
  if (p[1] == "ulps") list(kind = 1L, ulps = p[2]) else
    list(kind = 0L, abs = hex_to_double(p[2]), rel = hex_to_double(p[3]))
}

score_arg <- function(text) {
  p <- strsplit(text, "|", fixed = TRUE)[[1]]
  a <- strsplit(p[2], ",", fixed = TRUE)[[1]]
  rows <- if (p[3] == "-") list() else strsplit(strsplit(p[3], ",", fixed = TRUE)[[1]], ":", fixed = TRUE)
  column <- function(i, bits = TRUE) vapply(rows, function(r) {
    if (bits) hex_to_double(r[i]) else as.numeric(r[i]) + 1
  }, numeric(1))
  list(tiers = lapply(strsplit(p[1], ",", fixed = TRUE)[[1]], tolerance_arg),
       axis = list(kind = if (a[1] == "linear") 0L else 1L,
                   lo = hex_to_double(a[2]), hi = hex_to_double(a[3])),
       cases = list(index = column(1, FALSE), input = column(2),
                    expected = column(3), got = column(4)))
}

test_that("check and first_passing replay the tolerance fixtures", {
  skip_if(is.na(fixture_dir()), "reference fixtures are in the repository")
  for (name in c("check", "first_passing")) {
    args <- function(text) {
      p <- strsplit(text, ",", fixed = TRUE)[[1]]
      n <- length(p)
      tiers <- lapply(p[seq_len(n - 2)], tolerance_arg)
      list(if (name == "check") tiers[[1]] else tiers,
           hex_to_double(p[n - 1]), hex_to_double(p[n]))
    }
    check <- function(row, y) {
      if (name == "check") identical(y, row[5] == "true") else
        if (row[5] == "none") is.na(y) else y == as.numeric(row[5]) + 1
    }
    replay("exact.tsv", name, "f64", args, get(paste0("rm_", name)), check)
  }
})

test_that("x_bin and error_bin replay the histogram fixtures", {
  skip_if(is.na(fixture_dir()), "reference fixtures are in the repository")
  replay("exact.tsv", "x_bin", "-", function(text) {
    p <- strsplit(text, ",", fixed = TRUE)[[1]]
    list(list(kind = if (p[1] == "linear") 0L else 1L,
              lo = hex_to_double(p[2]), hi = hex_to_double(p[3])),
         as.numeric(p[4]), hex_to_double(p[5]))
  }, rm_x_bin, function(row, y) {
    if (startsWith(row[5], "bin:")) y$kind == "bin" && y$index == as.numeric(sub("bin:", "", row[5])) + 1 else
      y$kind == row[5] && is.na(y$index)
  })
  replay("exact.tsv", "error_bin", "-", function(text) {
    p <- strsplit(text, ",", fixed = TRUE)[[1]]
    list(as.numeric(p[1]), if (p[2] == "none") NA_character_ else p[2])
  }, rm_error_bin, function(row, y) y == as.numeric(row[5]) + 1)
})

test_that("parse_expect and parse_table replay the text fixtures", {
  skip_if(is.na(fixture_dir()), "reference fixtures are in the repository")
  args <- function(text) list(unescape_text(text))
  replay("exact.tsv", "parse_expect", "-", args, rm_parse_expect, function(row, y) {
    p <- strsplit(row[5], ":", fixed = TRUE)[[1]]
    y$kind == p[1] && (p[1] != "InvalidInput" || y$name == p[2]) &&
      (p[1] != "Format" || y$line == as.numeric(p[2]))
  })
  # The C ABI exposes counts, while fixture rows also describe the borrowed record text.
  rows <- Filter(function(r) r[1] == "parse_table", read_rows("exact.tsv"))
  expect_gt(length(rows), 0)
  for (r in rows) {
    if (r[4] != "-") {
      expect_error(rm_parse_table(unescape_text(r[3])), "format", ignore.case = TRUE)
    } else {
      counts <- as.numeric(sub("^[^=]+=", "", strsplit(r[5], ";", fixed = TRUE)[[1]][1:3]))
      expect_equal(unname(rm_parse_table(unescape_text(r[3]))), counts)
    }
  }
})

test_that("read_file and write_repr_f64 replay their fixtures", {
  skip_if(is.na(fixture_dir()), "reference fixtures are in the repository")
  root <- normalizePath(file.path(fixture_dir(), "..", ".."))
  rows <- Filter(function(r) r[1] == "read_file", read_rows("exact.tsv"))
  expect_gt(length(rows), 0)
  for (r in rows) {
    path <- file.path(root, unescape_text(r[3]))
    if (r[4] != "-") {
      expect_error(rm_read_file(path))
    } else {
      text <- rm_read_file(path)
      value <- sprintf("bytes=%d;lines=%d", nchar(text, type = "bytes"),
                       sum(charToRaw(text) == as.raw(10)))
      expect_identical(value, r[5])
    }
  }
  replay("exact.tsv", "write_repr_f64", "-", function(text) list(hex_to_double(text)),
         rm_write_repr_f64, function(row, y) identical(y, unescape_text(row[5])))
})

test_that("write_summary and write_markdown replay the score fixtures", {
  skip_if(is.na(fixture_dir()), "reference fixtures are in the repository")
  for (name in c("write_summary", "write_markdown")) {
    args <- function(text) {
      if (name == "write_summary") return(list(score_arg(text)))
      split <- regexpr("|", text, fixed = TRUE)[1]
      list(unescape_text(substr(text, 1, split - 1)), score_arg(substring(text, split + 1)))
    }
    replay("exact.tsv", name, "f64", args, get(paste0("rm_", name)),
           function(row, y) identical(y, unescape_text(row[5])))
  }
})

test_that("new wrappers reject invalid R shapes and keep the session usable", {
  expect_error(rm_check(list(kind = 2L), 1, 1))
  expect_error(rm_first_passing(1, 1, 1))
  expect_error(rm_parse_expect(NA_character_))
  expect_error(rm_parse_table(c("a", "b")))
  expect_error(rm_x_bin(list(kind = 0L, lo = 0, hi = 4), -1, 1))
  expect_error(rm_error_bin(8, "18446744073709551616"))
  expect_error(rm_write_summary(list()))
  expect_error(rm_write_repr_f64(1L))
  expect_identical(rm_write_repr_f64(1), "1.0")
})

# Given the public example data, when the supported text and bin examples run,
# then their results agree with the same reference rows used by the user pages.
test_that("text and bin examples replay tests/data/plain_api.tsv", {
  path <- file.path(fixture_dir(), "..", "data", "plain_api.tsv")
  skip_if(is.na(fixture_dir()) || !file.exists(path), "reference data is in the repository")
  rows <- strsplit(readLines(path, encoding = "UTF-8"), "\t", fixed = TRUE)
  seen <- 0L
  for (r in rows) {
    if (length(r) != 2) next
    if (startsWith(r[1], "error_bin(")) {
      p <- regmatches(r[1], gregexpr("[0-9]+", r[1]))[[1]]
      y <- rm_error_bin(as.numeric(p[1]), if (length(p) == 1) NA_character_ else p[2])
      want <- as.numeric(sub("^Ok\\(([0-9]+)\\)$", "\\1", r[2])) + 1
      expect_equal(y, want)
    } else if (startsWith(r[1], "parse_expect(")) {
      text <- sub('^parse_expect\\("(.*)"\\)$', '\\1', r[1])
      if (startsWith(r[2], "Err(")) {
        expect_error(rm_parse_expect(text), "text")
      } else {
        expect_identical(rm_parse_expect(text)$kind, sub("^Ok\\((.*)\\)$", "\\1", r[2]))
      }
    } else if (startsWith(r[1], "written(|w| write_repr_f64(w, ")) {
      # Only this fixed numeric expression grammar is accepted, never arbitrary R code.
      expression <- sub("^written\\(\\|w\\| write_repr_f64\\(w, (.*)\\)\\)$", "\\1", r[1])
      terms <- strsplit(expression, " + ", fixed = TRUE)[[1]]
      expect_true(all(grepl("^[0-9.e+-]+$", terms)))
      y <- rm_write_repr_f64(sum(as.numeric(terms)))
      expect_identical(y, sub('^"Ok\\(\\(\\)\\) (.*)"$', '\\1', r[2]))
    } else next
    seen <- seen + 1L
  }
  expect_equal(seen, 6L)
})
