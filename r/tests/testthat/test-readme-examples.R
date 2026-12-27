# Given the R page r/README.md, when its examples run in order in one new environment, then each
# example runs without an error. The installation commands (sh blocks) and the text blocks are
# left out. Where a text block follows an example, its lines are the output of the example.

readme_path <- file.path("..", "..", "README.md")

# The fenced blocks of the page, as a list of list(lang, code), in the order of the page.
readme_blocks <- function(path) {
  lines <- readLines(path, warn = FALSE)
  fences <- grep("^```", lines)
  blocks <- list()
  i <- 1L
  while (i <= length(fences) - 1L) {
    open <- fences[i]
    close <- fences[i + 1L]
    lang <- trimws(sub("^```", "", lines[open]))
    code <- if (close > open + 1L) lines[(open + 1L):(close - 1L)] else character(0)
    blocks[[length(blocks) + 1L]] <- list(lang = lang, code = code)
    i <- i + 2L
  }
  blocks
}

test_that("the R page is present", {
  expect_true(file.exists(readme_path))
})

test_that("the examples of the R page run in order in one new environment", {
  blocks <- readme_blocks(readme_path)
  r_blocks <- Filter(function(b) b$lang == "r", blocks)
  expect_gt(length(r_blocks), 0L)

  # A new R session has an empty global environment, and the S3 methods of the page must be
  # found there. The objects of the page go into the global environment and are removed after.
  # The page redefines names that the test helpers set in the global env (nominal, std_dev), so
  # the global env is restored exactly after the run: removed names are dropped and every
  # saved name gets its earlier value back.
  saved <- as.list(globalenv(), all.names = TRUE)
  on.exit({
    now <- ls(globalenv(), all.names = TRUE)
    rm(list = setdiff(now, names(saved)), envir = globalenv())
    for (nm in names(saved)) assign(nm, saved[[nm]], envir = globalenv())
  }, add = TRUE)
  env <- globalenv()
  for (k in seq_along(blocks)) {
    b <- blocks[[k]]
    if (b$lang != "r") next
    out <- character(0)
    ok <- tryCatch({
      out <- utils::capture.output(eval(parse(text = b$code), envir = env))
      TRUE
    }, error = function(e) {
      fail(paste0("example ", k, " of the R page stopped: ", conditionMessage(e)))
      FALSE
    })
    if (!ok) next

    # A text block that directly follows the example shows its output.
    following <- if (k < length(blocks)) blocks[[k + 1L]] else NULL
    if (!is.null(following) && following$lang == "text") {
      expected <- trimws(following$code)
      actual <- trimws(out)
      expect_equal(actual[nzchar(actual)], expected[nzchar(expected)],
                   info = paste("output of example", k))
    }
  }
})
