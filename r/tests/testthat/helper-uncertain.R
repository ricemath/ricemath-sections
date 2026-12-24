# A small test class of the S3 class "uncertain": a linear form of independent base variables.
# It has nominal(), std_dev(), covariance() and the operators + - *, like a real uncertainty type.
# The package finds the accessors by name on the search path, so they are set in the global env.

unc <- function(nominal, sd, id = paste0("v", sample.int(1e9, 1L))) {
  structure(list(nominal = nominal, coef = stats::setNames(1, id), sd = stats::setNames(sd, id)),
            class = "uncertain")
}

unc_parts <- function(x) {
  if (inherits(x, "uncertain")) x else list(nominal = x, coef = numeric(0), sd = numeric(0))
}

unc_combine <- function(a, b, nominal, ca, cb) {
  ids <- union(names(a$coef), names(b$coef))
  coef <- stats::setNames(numeric(length(ids)), ids)
  coef[names(a$coef)] <- coef[names(a$coef)] + ca * a$coef
  coef[names(b$coef)] <- coef[names(b$coef)] + cb * b$coef
  sd <- c(a$sd, b$sd)
  structure(list(nominal = nominal, coef = coef, sd = sd[!duplicated(names(sd))]),
            class = "uncertain")
}

Ops.uncertain <- function(e1, e2) {
  a <- unc_parts(e1)
  b <- unc_parts(e2)
  switch(.Generic,
    "+" = unc_combine(a, b, a$nominal + b$nominal, 1, 1),
    "-" = unc_combine(a, b, a$nominal - b$nominal, 1, -1),
    "*" = unc_combine(a, b, a$nominal * b$nominal, b$nominal, a$nominal),
    stop("operator not in the test class")
  )
}

# The package code calls the operators from its own namespace: register the class method so
# that S3 dispatch finds it there.
registerS3method("Ops", "uncertain", Ops.uncertain, envir = baseenv())

assign("nominal", function(x) x$nominal, envir = globalenv())
assign("std_dev", function(x) sqrt(sum((x$coef * x$sd[names(x$coef)])^2)), envir = globalenv())
assign("covariance", function(a, b) {
  ids <- intersect(names(a$coef), names(b$coef))
  sum(a$coef[ids] * b$coef[ids] * a$sd[ids]^2)
}, envir = globalenv())
