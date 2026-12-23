test_that("root and taper references meet the Rust bound and reject invalid input", {
  count <- 0L
  for (file in c("fillets", "tapered")) {
    rows <- read.table(paste0("../../../tests/data/", file, ".tsv"), comment.char = "#")
    for (i in seq_len(nrow(rows))) {
      row <- rows[i, ]
      if (row[[1]] != "f64") next
      p <- as.numeric(row[4:8])
      if (file == "fillets") {
        name <- paste0(row[[2]], "_filleted")
        if (row[[2]] == "angle") p <- p[c(2, 1, 3, 5)]
      } else {
        name <- if (row[[2]] == "i") "i_shape_symmetric_tapered" else "channel_tapered"
      }
      fn <- getExportedValue("ricemathsections", name)
      result <- do.call(fn, as.list(p))
      expected <- as.numeric(row[9:14])
      actual <- unlist(result[c("area", "cx", "cy", "ixx", "iyy", "ixy")])
      scale <- abs(expected)
      scale[6] <- result$ixx + result$iyy
      expect_true(all(abs(actual - expected) <= 128 * .Machine$double.eps * scale))
      p[length(p)] <- -1
      expect_error(do.call(fn, as.list(p)), class = "ricemath_sections_error")
      count <- count + 1L
    }
  }
  expect_equal(count, 35L)
})
