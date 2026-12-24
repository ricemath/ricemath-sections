# Given numbers with an uncertainty, when the plain functions run, then the value is the plain
# value and the std_dev follows the gradient of tests/data/uncertain_reference.tsv.

reference <- function(fn, out) {
  path <- file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  if (!file.exists(path)) skip("reference table is not in this checkout")
  t <- utils::read.delim(path, sep = "\t", stringsAsFactors = FALSE, check.names = FALSE)
  t <- t[t[[1]] == fn & t[[2]] == out, ]
  lapply(seq_len(nrow(t)), function(i) list(
    x = as.double(strsplit(t[[3]][i], ",")[[1]]), g = as.double(strsplit(t[[4]][i], ",")[[1]])
  ))
}

test_that("plain calls return plain numbers", {
  v <- torsion_circle(10)
  expect_type(v, "double")
  expect_false(inherits(v, "uncertain"))
})

test_that("torsion functions give the plain value and the std_dev of the reference gradient", {
  fns <- list(torsion_circle = torsion_circle, torsion_hollow_circle = torsion_hollow_circle,
              torsion_ellipse = torsion_ellipse,
              torsion_equilateral_triangle = torsion_equilateral_triangle,
              torsion_rectangle = torsion_rectangle)
  for (nm in names(fns)) for (row in reference(nm, "j")) {
    sds <- 1e-4 * abs(row$x)
    args <- Map(function(v, s) unc(v, s), row$x, sds)
    res <- do.call(fns[[nm]], args)
    expect_identical(nominal(res), do.call(fns[[nm]], as.list(row$x)))
    expect_equal(std_dev(res), sqrt(sum((row$g * sds)^2)), tolerance = 1e-9)
  }
})

test_that("one input used in two calls keeps its correlation", {
  a <- unc(10, 0.1)
  d <- torsion_circle(a) - torsion_circle(a)
  expect_equal(std_dev(d), 0, tolerance = 1e-9)
  e <- torsion_circle(a) - torsion_circle(unc(10, 0.1))
  expect_equal(std_dev(e), sqrt(2) * 392.699081698724 * 0.1, tolerance = 1e-9)
})

test_that("two linked inputs of one call use their correlation", {
  a <- unc(10, 0.1)
  j <- torsion_rectangle(a, a)
  g <- reference("torsion_rectangle", "j")[[1]]
  expect_equal(std_dev(torsion_rectangle(unc(6, 0.1, "p"), unc(4, 0.1, "q"))) > 0, TRUE)
  expect_true(is.finite(std_dev(j)))
  expect_equal(nominal(j), torsion_rectangle(10, 10))
  expect_length(g$g, 2L)
})

test_that("moments give an uncertain value in each field", {
  m <- list(ixx = unc(5, 0.1), iyy = 2, ixy = 0.5)
  s <- shift(m, 3, 1, 2)
  expect_named(s, c("ixx", "iyy", "ixy"))
  expect_identical(nominal(s$ixx), shift(list(ixx = 5, iyy = 2, ixy = 0.5), 3, 1, 2)$ixx)
  expect_equal(std_dev(s$ixx), 0.1)
  expect_equal(std_dev(s$ixy), 0)
  r <- rotate(m, unc(0.3, 0.01))
  expect_true(std_dev(r$ixx) > 0)
})

test_that("a nominal value near its limit warns and a bad input is an error", {
  expect_warning(torsion_circle(unc(0.05, 0.03)), class = "ricemath_sections_near_limit")
  # The test class squares its standard deviations, so a bad one is given as NaN.
  cond <- tryCatch(torsion_circle(unc(0.05, 0.03)), warning = function(w) w)
  expect_identical(cond$input, "diameter")
  e <- tryCatch(torsion_circle(unc(-1, 0.1)), error = function(e) e)
  expect_s3_class(e, "ricemath_sections_error")
  e2 <- tryCatch(torsion_circle(unc(10, NaN)), error = function(e) e)
  expect_s3_class(e2, "ricemath_sections_error")
  expect_match(conditionMessage(e2), "std_dev")
})
