# Given the result file made from the repository fixtures, when each f64 case is replayed
# through the R functions, then every result is bit for bit equal and every error agrees.
results_path <- Sys.getenv("RICEMATH_SECTIONS_RESULTS")

from_bits <- function(hex) {
  vapply(strsplit(hex, ",", fixed = TRUE)[[1]], function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(bytes, "double", endian = "big")
  }, numeric(1), USE.NAMES = FALSE)
}

to_hex <- function(x) {
  vapply(x, function(v) paste(rev(as.character(writeBin(v, raw(), endian = "little"))),
                              collapse = ""), character(1))
}

same_bits <- function(got, want_hex) {
  want <- from_bits(want_hex)
  length(got) == length(want) &&
    all(to_hex(got) == to_hex(want) | (is.nan(got) & is.nan(want)))
}

pairs <- function(v) matrix(v, ncol = 2L, byrow = TRUE)

call_item <- function(item, args) {
  fn <- get(item, envir = asNamespace("ricemathsections"))
  switch(item,
    polygon = , polygon_plastic = , torsion_thin_wall_open_approx = fn(pairs(args)),
    torsion_thin_wall_closed = fn(args[1], pairs(args[-1])),
    composite = {
      m <- matrix(args, ncol = 11L, byrow = TRUE)
      fn(lapply(seq_len(nrow(m)), function(i) {
        list(shape = m[i, 1], params = m[i, 2:7], dx = m[i, 8], dy = m[i, 9],
             angle = m[i, 10], weight = m[i, 11])
      }))
    },
    do.call(fn, as.list(args))
  )
}

test_that("fixture results replay through the R functions", {
  skip_if(!nzchar(results_path), "RICEMATH_SECTIONS_RESULTS is not set")
  lines <- readLines(results_path)
  end <- grep("^END ", lines)
  expect_length(end, 1L)
  rows <- strsplit(lines[seq_len(end - 1L)], "\t", fixed = TRUE)
  checked <- 0L
  for (row in rows) {
    expect_length(row, 8L)
    if (row[2] != "f64") next
    item <- row[3]
    args <- if (row[5] == "-") numeric(0) else from_bits(row[5])
    status <- as.integer(row[6])
    label <- paste(item, row[4])
    if (status != 0L) {
      err <- tryCatch(call_item(item, args), ricemath_sections_error = function(e) e)
      expect_s3_class(err, "ricemath_sections_error")
      expect_equal(err$kind, status, label = label)
      expect_equal(err$field, if (row[8] == "-") "" else row[8], label = label)
    } else {
      got <- unlist(call_item(item, args), use.names = FALSE)
      expect_true(same_bits(got, row[7]), label = label)
    }
    checked <- checked + 1L
  }
  expect_gt(checked, 100L)
})
