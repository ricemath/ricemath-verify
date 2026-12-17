# Helpers that read the fixture files of the repository and replay their rows.

fixture_dir <- function() {
  from_env <- Sys.getenv("RICEMATH_VERIFY_FIXTURES", "")
  candidates <- c(from_env, file.path("..", "..", "..", "tests", "fixtures"))
  for (path in candidates) {
    if (nzchar(path) && file.exists(file.path(path, "exact.tsv"))) {
      return(path)
    }
  }
  NA_character_
}

# Read the rows of a fixture file as a list of character vectors (comment lines left out).
read_rows <- function(name) {
  lines <- readLines(file.path(fixture_dir(), name), encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  rows <- strsplit(lines, "\t", fixed = TRUE)
  rows[-1]
}

hex_to_double <- function(hex) {
  digits <- substring(sub("^0x", "", hex), seq(1, 15, by = 2), seq(2, 16, by = 2))
  readBin(as.raw(strtoi(digits, 16L)), "double", endian = "big")
}

double_to_hex <- function(x) {
  paste0("0x", paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = ""))
}

# A vector argument: "-" is empty, else a "," list of bit patterns.
vector_arg <- function(text) {
  if (identical(text, "-")) numeric(0) else vapply(strsplit(text, ",", fixed = TRUE)[[1]], hex_to_double, 0, USE.NAMES = FALSE)
}

# True when both numbers are NaN or both are equal.
same_number <- function(a, b) (is.nan(a) && is.nan(b)) || identical(a, b)

# Replay the rows of a function: call fn(args) and check the result or the error.
# check(row, result) must return TRUE for an agreeing result.
replay <- function(file, name, type, make_args, fn, check) {
  rows <- Filter(function(r) r[1] == name && r[2] == type, read_rows(file))
  expect_gt(length(rows), 0)
  for (row in rows) {
    args <- make_args(row[3])
    error <- row[4]
    if (error != "-") {
      field <- sub("^[A-Za-z]+:?", "", error)
      message <- tryCatch({ do.call(fn, args); "" }, error = function(e) conditionMessage(e))
      expect_true(nzchar(message), info = paste(name, row[3]))
      if (nzchar(field)) {
        expect_match(message, paste0("(", field, ":"), fixed = TRUE, info = paste(name, row[3]))
      }
    } else {
      expect_true(check(row, do.call(fn, args)), info = paste(name, row[3]))
    }
  }
  length(rows)
}

pair_args <- function(text) {
  parts <- strsplit(text, "[|,]", fixed = FALSE)[[1]]
  if (grepl("|", text, fixed = TRUE)) {
    sides <- strsplit(text, "|", fixed = TRUE)[[1]]
    return(list(vector_arg(sides[1]), vector_arg(sides[2])))
  }
  list(hex_to_double(parts[1]), hex_to_double(parts[2]))
}

# Check a float row of values.tsv: |y - o| <= k * (eps * |o| + tiny).
within_bound <- function(row, y) {
  o <- as.numeric(row[5])
  k <- as.numeric(row[6])
  if (is.nan(o)) {
    return(is.nan(y))
  }
  abs(y - o) <= k * (2^-52 * abs(o) + 2^-1022)
}
