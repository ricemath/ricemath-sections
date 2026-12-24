# Numbers with an uncertainty. The plain functions do not change. The code below runs only when
# an argument has the S3 class "uncertain". The package does not import another package: it knows
# the class name, the accessors nominal() and std_dev(), the operators of the class, and an
# optional covariance(a, b). They are looked up by name when they are needed.

unc_inputs <- list(
  c("diameter"), c("diameter", "thickness"), c("width", "height"), c("side"),
  c("width", "height"),
  c("ixx", "iyy", "ixy", "area", "dx", "dy"), c("ixx", "iyy", "ixy", "angle")
)
unc_outputs <- list("j", "j", "j", "j", "j", c("ixx", "iyy", "ixy"), c("ixx", "iyy", "ixy"))

is_uncertain <- function(x) inherits(x, "uncertain")

# One accessor of the caller's class, found by name on the search path.
unc_get <- function(name, x) {
  f <- get0(name, mode = "function")
  if (is.null(f)) stop("no function ", name, "() for the class uncertain", call. = FALSE)
  f(x)
}

unc_covariance <- function(a, b) {
  f <- get0("covariance", mode = "function")
  if (is.null(f)) return(0)
  v <- tryCatch(f(a, b), error = function(e) 0)
  if (length(v) != 1L || !is.numeric(v) || !is.finite(v)) 0 else as.double(v)
}

# The calls of the plain functions come here when an argument is uncertain.
# args: the inputs in the order of the plain function. Returns a list of outputs.
uncertain_call <- function(id, args, call) {
  n <- length(args)
  unc <- vapply(args, is_uncertain, NA)
  nom <- vapply(seq_len(n), function(i) {
    if (unc[i]) as.double(unc_get("nominal", args[[i]])) else as.double(args[[i]])
  }, 0)
  sd <- vapply(seq_len(n), function(i) {
    if (unc[i]) as.double(unc_get("std_dev", args[[i]])) else 0
  }, 0)
  corr <- NULL
  if (sum(unc) > 1L) {
    r <- diag(n)
    for (i in seq_len(n - 1L)) for (j in (i + 1L):n) {
      if (unc[i] && unc[j] && sd[i] > 0 && sd[j] > 0 && is.finite(sd[i]) && is.finite(sd[j])) {
        c_ij <- unc_covariance(args[[i]], args[[j]]) / (sd[i] * sd[j])
        r[i, j] <- r[j, i] <- max(-1, min(1, c_ij))
      }
    }
    if (any(r[upper.tri(r)] != 0)) corr <- as.double(t(r))
  }
  names_in <- unc_inputs[[id + 1L]]
  names_out <- unc_outputs[[id + 1L]]
  res <- .Call(C_rm_r_propagate, id, nom, sd, corr)
  if (res$status != 0L) {
    res$values <- numeric(0)
    finish(res, names_out, call)
  }
  m <- length(names_out)
  unavailable <- list()
  out <- vector("list", m)
  for (k in seq_len(m)) {
    note <- res$note[k]
    kind <- bitwAnd(note, 255L)
    where <- names_in[max(1L, bitwShiftR(note, 8L))]
    if (kind == 1L) {
      warning(structure(
        class = c("ricemath_sections_near_limit", "warning", "condition"),
        list(
          message = paste0("near_limit: ", where, " is within 2 standard deviations of its limit"),
          call = call, input = where, output = names_out[k]
        )
      ))
    }
    if (kind == 2L) {
      unavailable[[names_out[k]]] <- paste0("the output jumps across a formula change near ", where)
      out[k] <- list(NA_real_)
      next
    }
    acc <- res$value[k]
    for (j in seq_len(n)) {
      if (unc[j]) acc <- acc + res$grad[(k - 1L) * n + j] * (args[[j]] - nom[j])
    }
    out[[k]] <- acc
  }
  names(out) <- names_out
  if (length(unavailable) == m) {
    stop(structure(
      class = c("ricemath_sections_error", "error", "condition"),
      list(
        message = paste0("unavailable: ", unavailable[[1L]]), call = call, status = 10L,
        kind = 10L, kind_name = "unavailable", position = NA_integer_, field = names_out[1L],
        reason = unavailable[[1L]]
      )
    ))
  }
  if (m > 1L || length(unavailable) > 0L) {
    attr(out, "unavailable") <- unavailable
    class(out) <- c("ricemath_uncertain_result", "list")
  }
  out
}

#' @export
print.ricemath_uncertain_result <- function(x, ...) {
  un <- attr(x, "unavailable")
  y <- unclass(x)
  attr(y, "unavailable") <- NULL
  print(y, ...)
  if (length(un) > 0L) {
    cat("unavailable:\n")
    for (nm in names(un)) cat("  ", nm, ": ", un[[nm]], "\n", sep = "")
  }
  invisible(x)
}
