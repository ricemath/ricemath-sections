# Given the functions that the fixtures do not reach (finite elements, moments), when they are
# called, then the result agrees with a known value or with a function the fixtures do reach.

mesh_nodes <- matrix(c(0, 0, 1, 0, 1, 1, 0, 1, 0.5, 0.5), ncol = 2L, byrow = TRUE)
mesh_tris <- matrix(c(0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4), ncol = 3L, byrow = TRUE)

test_that("the library reports its version", {
  expect_match(version(), "^[0-9]+\\.[0-9]+")
})

test_that("a rectangle has the known area and moment", {
  s <- rectangle(2, 3)
  expect_equal(s$area, 6)
  expect_equal(s$ixx, 2 * 3^3 / 12)
  expect_equal(names(s)[1:3], c("area", "cx", "cy"))
})

test_that("the finite-element torsion constant of a square agrees with the closed form", {
  j <- fem_torsion_constant(mesh_nodes, mesh_tris)
  expect_equal(j, torsion_rectangle(1, 1), tolerance = 0.2)
  expect_gt(fem_warping_constant(mesh_nodes, mesh_tris), -1e-9)
  sc <- fem_shear_centre(mesh_nodes, mesh_tris)
  expect_named(sc, c("x", "y"))
  expect_equal(sc$x, 0.5, tolerance = 1e-6)
  expect_equal(sc$y, 0.5, tolerance = 1e-6)
  p <- fem_shear_areas_pilkey(mesh_nodes, mesh_tris, 0.3)
  expect_named(p, c("asy", "asz", "ky", "kz"))
  expect_true(all(is.finite(unlist(fem_shear_areas_cowper(mesh_nodes, mesh_tris, 0.3)))))
})

test_that("shift, rotate and principal agree with each other", {
  m <- list(ixx = 4, iyy = 2, ixy = 1)
  s <- shift(m, 6, 1, 2)
  expect_equal(s$ixx, 4 + 6 * 2^2)
  expect_equal(s$iyy, 2 + 6 * 1^2)
  expect_equal(rotate(m, 0)$ixx, 4)
  p <- principal(m)
  expect_equal(p$i1 + p$i2, 6)
  r <- rotate(m, p$theta)
  expect_equal(r$ixy, 0, tolerance = 1e-12)
})

test_that("polygon and composite agree with the rectangle", {
  sq <- polygon(rbind(c(0, 0), c(2, 0), c(2, 3), c(0, 3)))
  expect_equal(sq$area, 6)
  expect_equal(sq$ixx, rectangle(2, 3)$ixx)
  c1 <- composite(list(list(shape = 0, params = c(2, 3))))
  expect_equal(c1$area, 6)
  expect_length(polygon_plastic(rbind(c(0, 0), c(2, 0), c(2, 3), c(0, 3))), 4L)
})

test_that("input the C library rejects gives an R error and the process goes on", {
  e <- tryCatch(rectangle(-1, 2), error = function(e) e)
  expect_s3_class(e, "ricemath_sections_error")
  expect_equal(e$kind, 4L - 3L + 0L * 1L, ignore_attr = TRUE)
  expect_equal(e$field, "width")
  expect_equal(e$position, 0L)
  expect_error(circle(NaN), class = "ricemath_sections_error")
  expect_error(regular_polygon(2.5, 1), class = "ricemath_sections_error")
  expect_error(regular_polygon(-3, 1), class = "ricemath_sections_error")
  expect_error(polygon(matrix(numeric(0), ncol = 2L)), class = "ricemath_sections_error")
  expect_error(polygon(rbind(c(0, 0), c(1, 0))), class = "ricemath_sections_error")
  expect_error(composite(list()), class = "ricemath_sections_error")
  expect_error(composite(list(list(shape = 99, params = 1))), class = "ricemath_sections_error")
  expect_error(torsion_thin_wall_open_approx(matrix(numeric(0), ncol = 2L)),
               class = "ricemath_sections_error")
  expect_error(fem_torsion_constant(mesh_nodes, matrix(c(0, 1, 9), ncol = 3L)),
               class = "ricemath_sections_error")
  expect_error(fem_torsion_constant(mesh_nodes, matrix(c(0, 1, -1), ncol = 3L)), "zero-based")
  expect_error(shift(list(ixx = 1, iyy = 1, ixy = 0), NaN, 0, 0),
               class = "ricemath_sections_error")
  expect_equal(rectangle(1, 1)$area, 1)
})

test_that("bad R input gives an R error and not a crash", {
  expect_error(rectangle("a", 1), "numbers")
  expect_error(rectangle(1), "values")
  expect_error(polygon(c(1, 2, 3)), "pairs")
  expect_error(rotate(list(ixx = 1), 0), "ixx, iyy")
})
