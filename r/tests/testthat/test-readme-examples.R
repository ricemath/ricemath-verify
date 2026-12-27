# Runs the R examples of r/README.md in order, in one new environment.
# Installation commands are not R code blocks, and blocks with a "..." placeholder are skipped.

readme_r_blocks <- function(path) {
  lines <- readLines(path, encoding = "UTF-8")
  starts <- which(lines == "```r")
  blocks <- list()
  for (start in starts) {
    end <- start + which(lines[(start + 1):length(lines)] == "```")[1]
    code <- lines[(start + 1):(end - 1)]
    if (!any(grepl("...", code, fixed = TRUE))) {
      blocks[[length(blocks) + 1]] <- code
    }
  }
  blocks
}

test_that("the examples of r/README.md run in order", {
  readme <- file.path("..", "..", "README.md")
  expect_true(file.exists(readme), info = "r/README.md is missing")

  blocks <- readme_r_blocks(readme)
  expect_gt(length(blocks), 0)

  env <- new.env()
  for (block in blocks) {
    for (expr in parse(text = block, keep.source = FALSE)) {
      eval(expr, envir = env)
    }
  }
  expect_true(exists("rm_abs_error", envir = env))
})
