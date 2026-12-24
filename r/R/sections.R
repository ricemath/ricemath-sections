#' @useDynLib ricemathsections, .registration = TRUE
NULL

section_names <- c(
  "area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta", "rx", "ry", "r1", "r2",
  "c_left", "c_right", "c_bottom", "c_top", "zx_bottom", "zx_top", "zy_left", "zy_right",
  "zpx", "zpy"
)

# Turn one result of the C wrapper into a named list, or signal an error of class
# "ricemath_sections_error". The error has the fields status, kind, kind_name, position,
# field and reason. The status is the code of the C library: kind + 256 * (position + 1).
finish <- function(res, names, call = sys.call(-1)) {
  status <- res$status
  if (status != 0L) {
    kind <- bitwAnd(status, 255L)
    position <- bitwShiftR(status, 8L) - 1L
    kind_name <- .Call(C_rm_r_kind_name, kind)
    msg <- if (nzchar(res$reason)) res$reason else kind_name
    cond <- structure(
      class = c("ricemath_sections_error", "error", "condition"),
      list(
        message = paste0(kind_name, ": ", msg),
        call = call,
        status = status,
        kind = kind,
        kind_name = kind_name,
        position = if (position >= 0L) position else NA_integer_,
        field = res$field,
        reason = res$reason
      )
    )
    stop(cond)
  }
  out <- as.list(res$values)
  names(out) <- names
  out
}

num <- function(...) {
  x <- c(...)
  if (!is.numeric(x)) stop("inputs must be numbers", call. = FALSE)
  as.double(x)
}

shape <- function(id, ...) finish(.Call(C_rm_r_shape, id, num(...)), section_names, sys.call(-1))

torsion <- function(id, ...) {
  a <- list(...)
  if (any(vapply(a, is_uncertain, NA))) return(uncertain_call(id, a, sys.call(-1)))
  finish(.Call(C_rm_r_torsion, id, num(...)), "j", sys.call(-1))
}

#' Section properties of a shape
#'
#' Every function returns a named list of the properties of the section, or signals an error
#' of class `ricemath_sections_error`. All lengths use one unit chosen by the caller.
#' Angles are in radians.
#'
#' @param width,height,diameter,thickness,depth,base,sides,circumradius,radius,half_angle,
#'   apex_offset,bottom_width,top_width,inner_width,inner_height,top_thickness,bottom_thickness,
#'   bottom_width,web_thickness,flange_width,flange_thickness,leg_x,leg_y,leg Sizes of the shape.
#' @return A named list: area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2,
#'   c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy.
#' @name shapes
NULL

#' @rdname shapes
#' @export
rectangle <- function(width, height) shape(0L, width, height)
#' @rdname shapes
#' @export
circle <- function(diameter) shape(1L, diameter)
#' @rdname shapes
#' @export
hollow_circle <- function(diameter, thickness) shape(2L, diameter, thickness)
#' @rdname shapes
#' @export
hollow_rectangle <- function(width, height, thickness) shape(3L, width, height, thickness)
#' @rdname shapes
#' @export
ellipse <- function(width, height) shape(4L, width, height)
#' @rdname shapes
#' @export
hollow_ellipse <- function(width, height, inner_width, inner_height) {
  shape(5L, width, height, inner_width, inner_height)
}
#' @rdname shapes
#' @export
triangle <- function(base, height, apex_offset) shape(6L, base, height, apex_offset)
#' @rdname shapes
#' @export
trapezoid <- function(bottom_width, top_width, height) shape(7L, bottom_width, top_width, height)
#' @rdname shapes
#' @export
regular_polygon <- function(sides, circumradius) shape(8L, sides, circumradius)
#' @rdname shapes
#' @export
circular_sector <- function(radius, half_angle) shape(9L, radius, half_angle)
#' @rdname shapes
#' @export
circular_segment <- function(radius, half_angle) shape(10L, radius, half_angle)
#' @rdname shapes
#' @export
semicircle <- function(diameter) shape(11L, diameter)
#' @rdname shapes
#' @export
i_shape <- function(depth, top_width, top_thickness, bottom_width, bottom_thickness,
                    web_thickness) {
  shape(12L, depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)
}
#' @rdname shapes
#' @export
i_shape_symmetric <- function(depth, flange_width, flange_thickness, web_thickness) {
  shape(13L, depth, flange_width, flange_thickness, web_thickness)
}
#' @rdname shapes
#' @export
channel <- function(depth, flange_width, flange_thickness, web_thickness) {
  shape(14L, depth, flange_width, flange_thickness, web_thickness)
}
#' @rdname shapes
#' @export
tee <- function(depth, flange_width, flange_thickness, web_thickness) {
  shape(15L, depth, flange_width, flange_thickness, web_thickness)
}
#' @rdname shapes
#' @export
angle <- function(leg_x, leg_y, thickness) shape(16L, leg_x, leg_y, thickness)
#' @rdname shapes
#' @export
angle_equal <- function(leg, thickness) shape(17L, leg, thickness)
#' @rdname shapes
#' @export
z_shape <- function(depth, flange_width, flange_thickness, web_thickness) {
  shape(18L, depth, flange_width, flange_thickness, web_thickness)
}

#' Section of a polygon
#'
#' @param xy A matrix with two columns (x, y), one row per vertex. A vector of pairs also works.
#' @return For `polygon`, the list of section properties. For `polygon_plastic`, a list with
#'   zpx, zpy, x_pna and y_pna.
#' @name polygons
NULL

flat_pairs <- function(xy) {
  if (is.matrix(xy)) {
    if (ncol(xy) != 2L) stop("xy must have two columns", call. = FALSE)
    xy <- as.vector(t(xy))
  }
  num(xy)
}

#' @rdname polygons
#' @export
polygon <- function(xy) {
  finish(.Call(C_rm_r_polygon, 0L, flat_pairs(xy)), section_names, sys.call())
}
#' @rdname polygons
#' @export
polygon_plastic <- function(xy) {
  finish(.Call(C_rm_r_polygon, 1L, flat_pairs(xy)), c("zpx", "zpy", "x_pna", "y_pna"), sys.call())
}

#' Section made of weighted parts
#'
#' @param parts A list of parts. Each part is a list with `shape` (a number 0 to 18 in the order
#'   of the shape functions), `params` (the arguments of that shape function, at most six),
#'   and the optional `dx`, `dy`, `angle` and `weight` (default 0, 0, 0 and 1).
#' @return The list of section properties.
#' @export
composite <- function(parts) {
  flat <- unlist(lapply(parts, function(p) {
    params <- as.double(p$params)
    if (length(params) > 6L) stop("a part has at most six params", call. = FALSE)
    get <- function(name, default) if (is.null(p[[name]])) default else p[[name]]
    c(get("shape", NA_real_), params, rep(0, 6L - length(params)),
      get("dx", 0), get("dy", 0), get("angle", 0), get("weight", 1))
  }))
  if (is.null(flat)) flat <- double(0)
  finish(.Call(C_rm_r_composite, num(flat)), section_names, sys.call())
}

#' Torsion constants
#'
#' @param diameter,thickness,width,height,side Sizes of the shape.
#' @param enclosed_area Area enclosed by the middle line of a closed thin wall.
#' @param segments A matrix with two columns (length, thickness), one row per segment.
#' @return The torsion constant J (length^4) as a number.
#' @name torsion
NULL

#' @rdname torsion
#' @export
torsion_circle <- function(diameter) torsion(0L, diameter)$j
#' @rdname torsion
#' @export
torsion_hollow_circle <- function(diameter, thickness) torsion(1L, diameter, thickness)$j
#' @rdname torsion
#' @export
torsion_ellipse <- function(width, height) torsion(2L, width, height)$j
#' @rdname torsion
#' @export
torsion_equilateral_triangle <- function(side) torsion(3L, side)$j
#' @rdname torsion
#' @export
torsion_rectangle <- function(width, height) torsion(4L, width, height)$j
#' @rdname torsion
#' @export
torsion_thin_wall_closed <- function(enclosed_area, segments) {
  finish(.Call(C_rm_r_thin_wall, 0L, num(enclosed_area), flat_pairs(segments)), "j", sys.call())$j
}
#' @rdname torsion
#' @export
torsion_thin_wall_open_approx <- function(segments) {
  finish(.Call(C_rm_r_thin_wall, 1L, 0, flat_pairs(segments)), "j", sys.call())$j
}

#' Finite-element results for a triangle mesh
#'
#' @param nodes A matrix with two columns (x, y), one row per node.
#' @param triangles A matrix with three columns of zero-based node indices, one row per triangle.
#' @param poisson_ratio Poisson ratio of the material.
#' @return A number (torsion and warping constants), a list x, y (shear centre), or a list
#'   asy, asz, ky, kz (shear areas).
#' @name fem
NULL

fem <- function(kind, nodes, triangles, nu, names) {
  tri <- if (is.matrix(triangles)) as.vector(t(triangles)) else triangles
  if (!is.numeric(tri) || anyNA(tri) || any(tri != floor(tri))) {
    stop("triangles must hold whole node indices", call. = FALSE)
  }
  tri <- as.integer(tri)
  finish(.Call(C_rm_r_fem, kind, flat_pairs(nodes), tri, as.double(nu)), names, sys.call(-1))
}

#' @rdname fem
#' @export
fem_torsion_constant <- function(nodes, triangles) fem(0L, nodes, triangles, 0, "j")$j
#' @rdname fem
#' @export
fem_warping_constant <- function(nodes, triangles) fem(1L, nodes, triangles, 0, "cw")$cw
#' @rdname fem
#' @export
fem_shear_centre <- function(nodes, triangles) fem(2L, nodes, triangles, 0, c("x", "y"))
#' @rdname fem
#' @export
fem_shear_areas_pilkey <- function(nodes, triangles, poisson_ratio) {
  fem(3L, nodes, triangles, poisson_ratio, c("asy", "asz", "ky", "kz"))
}
#' @rdname fem
#' @export
fem_shear_areas_cowper <- function(nodes, triangles, poisson_ratio) {
  fem(4L, nodes, triangles, poisson_ratio, c("asy", "asz", "ky", "kz"))
}

#' Moments of area about moved or turned axes
#'
#' @param moments A list or named vector with `ixx`, `iyy` and `ixy`.
#' @param area Area of the section.
#' @param dx,dy Shift of the axes (same unit as the lengths).
#' @param angle Angle in radians.
#' @return A list with ixx, iyy, ixy (`shift`, `rotate`) or i1, i2, theta (`principal`).
#' @name moments
NULL

moment_values <- function(m) {
  v <- c(m[["ixx"]], m[["iyy"]], m[["ixy"]])
  if (length(v) != 3L) stop("moments needs ixx, iyy and ixy", call. = FALSE)
  v
}

#' @rdname moments
#' @export
shift <- function(moments, area, dx, dy) {
  a <- list(moments[["ixx"]], moments[["iyy"]], moments[["ixy"]], area, dx, dy)
  if (any(vapply(a, is_uncertain, NA))) return(uncertain_call(5L, a, sys.call()))
  finish(.Call(C_rm_r_moments, 0L, num(moment_values(moments), area, dx, dy)),
         c("ixx", "iyy", "ixy"), sys.call())
}
#' @rdname moments
#' @export
rotate <- function(moments, angle) {
  a <- list(moments[["ixx"]], moments[["iyy"]], moments[["ixy"]], angle)
  if (any(vapply(a, is_uncertain, NA))) return(uncertain_call(6L, a, sys.call()))
  finish(.Call(C_rm_r_moments, 1L, num(moment_values(moments), angle)),
         c("ixx", "iyy", "ixy"), sys.call())
}
#' @rdname moments
#' @export
principal <- function(moments) {
  finish(.Call(C_rm_r_moments, 2L, num(moment_values(moments))), c("i1", "i2", "theta"),
         sys.call())
}

#' Version of the C library
#' @return A string.
#' @export
version <- function() .Call(C_rm_r_version)

#' @rdname shapes
#' @export
channel_filleted <- function(depth, flange_width, flange_thickness, web_thickness, root_radius) {
  shape(19L, depth, flange_width, flange_thickness, web_thickness, root_radius)
}
#' @rdname shapes
#' @export
tee_filleted <- function(depth, flange_width, flange_thickness, web_thickness, root_radius) {
  shape(20L, depth, flange_width, flange_thickness, web_thickness, root_radius)
}
#' @rdname shapes
#' @export
angle_filleted <- function(leg_x, leg_y, thickness, root_radius) {
  shape(21L, leg_x, leg_y, thickness, root_radius)
}
#' @rdname shapes
#' @export
i_shape_symmetric_tapered <- function(depth, flange_width, flange_thickness, web_thickness, slope) {
  shape(22L, depth, flange_width, flange_thickness, web_thickness, slope)
}
#' @rdname shapes
#' @export
channel_tapered <- function(depth, flange_width, flange_thickness, web_thickness, slope) {
  shape(23L, depth, flange_width, flange_thickness, web_thickness, slope)
}
#' @rdname shapes
#' @export
hollow_rectangle_rounded <- function(width, height, thickness, outer_radius) {
  shape(24L, width, height, thickness, outer_radius)
}
#' @rdname shapes
#' @export
i_shape_symmetric_filleted <- function(depth, flange_width, flange_thickness, web_thickness, root_radius) {
  shape(25L, depth, flange_width, flange_thickness, web_thickness, root_radius)
}
