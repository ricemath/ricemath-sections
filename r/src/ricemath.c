/* .Call wrappers for the C interface in capi/include/ricemath_sections.h (double precision). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>
#include "ricemath_sections.h"
#include "ricemath_sections_uncertain.h"

static const double EMPTY[1] = {0.0};

/* Build list(status, field, reason, values) from one call result. */
static SEXP finish(int32_t st, const rm_sections_error_detail *d, const double *v, int n) {
    SEXP res = PROTECT(allocVector(VECSXP, 4));
    SEXP nm = PROTECT(allocVector(STRSXP, 4));
    SET_STRING_ELT(nm, 0, mkChar("status"));
    SET_STRING_ELT(nm, 1, mkChar("field"));
    SET_STRING_ELT(nm, 2, mkChar("reason"));
    SET_STRING_ELT(nm, 3, mkChar("values"));
    setAttrib(res, R_NamesSymbol, nm);
    SET_VECTOR_ELT(res, 0, ScalarInteger((int)st));
    char field[33], reason[129];
    memcpy(field, d->field, 32);
    field[32] = 0;
    memcpy(reason, d->reason, 128);
    reason[128] = 0;
    SET_VECTOR_ELT(res, 1, mkString(field));
    SET_VECTOR_ELT(res, 2, mkString(reason));
    SEXP vals = PROTECT(allocVector(REALSXP, st == 0 ? n : 0));
    if (st == 0 && n > 0) memcpy(REAL(vals), v, sizeof(double) * (size_t)n);
    SET_VECTOR_ELT(res, 3, vals);
    UNPROTECT(3);
    return res;
}

static const double *dbl(SEXP x, R_xlen_t need, const char *what) {
    if (TYPEOF(x) != REALSXP) error("%s must be a numeric vector", what);
    if (need >= 0 && XLENGTH(x) != need) error("%s must have %ld values", what, (long)need);
    return XLENGTH(x) == 0 ? EMPTY : REAL(x);
}

/* A value that is not a whole number in range becomes 0, which the C library rejects. */
static uint32_t to_u32(double v) {
    if (!(v >= 0.0) || v > 4294967295.0 || floor(v) != v) return 0;
    return (uint32_t)v;
}

static const int SHAPE_ARITY[26] = {2, 1, 2, 3, 2, 4, 3, 3, 2, 2, 2, 1, 6, 4, 4, 4, 3, 2, 4, 5, 5, 4, 5, 5, 4, 5};

SEXP rm_r_shape(SEXP id, SEXP args) {
    int k = asInteger(id);
    if (k < 0 || k > 25) error("unknown shape");
    const double *p = dbl(args, SHAPE_ARITY[k], "args");
    rm_sections_section s;
    rm_sections_error_detail d;
    memset(&s, 0, sizeof s);
    memset(&d, 0, sizeof d);
    int32_t st;
    switch (k) {
    case 0: st = rm_sections_rectangle(p[0], p[1], &s, &d); break;
    case 1: st = rm_sections_circle(p[0], &s, &d); break;
    case 2: st = rm_sections_hollow_circle(p[0], p[1], &s, &d); break;
    case 3: st = rm_sections_hollow_rectangle(p[0], p[1], p[2], &s, &d); break;
    case 4: st = rm_sections_ellipse(p[0], p[1], &s, &d); break;
    case 5: st = rm_sections_hollow_ellipse(p[0], p[1], p[2], p[3], &s, &d); break;
    case 6: st = rm_sections_triangle(p[0], p[1], p[2], &s, &d); break;
    case 7: st = rm_sections_trapezoid(p[0], p[1], p[2], &s, &d); break;
    case 8: st = rm_sections_regular_polygon(to_u32(p[0]), p[1], &s, &d); break;
    case 9: st = rm_sections_circular_sector(p[0], p[1], &s, &d); break;
    case 10: st = rm_sections_circular_segment(p[0], p[1], &s, &d); break;
    case 11: st = rm_sections_semicircle(p[0], &s, &d); break;
    case 12: st = rm_sections_i_shape(p[0], p[1], p[2], p[3], p[4], p[5], &s, &d); break;
    case 13: st = rm_sections_i_shape_symmetric(p[0], p[1], p[2], p[3], &s, &d); break;
    case 14: st = rm_sections_channel(p[0], p[1], p[2], p[3], &s, &d); break;
    case 15: st = rm_sections_tee(p[0], p[1], p[2], p[3], &s, &d); break;
    case 16: st = rm_sections_angle(p[0], p[1], p[2], &s, &d); break;
    case 17: st = rm_sections_angle_equal(p[0], p[1], &s, &d); break;
    case 18: st = rm_sections_z_shape(p[0], p[1], p[2], p[3], &s, &d); break;
    case 19: st = rm_sections_channel_filleted(p[0], p[1], p[2], p[3], p[4], &s, &d); break;
    case 20: st = rm_sections_tee_filleted(p[0], p[1], p[2], p[3], p[4], &s, &d); break;
    case 21: st = rm_sections_angle_filleted(p[0], p[1], p[2], p[3], &s, &d); break;
    case 22: st = rm_sections_i_shape_symmetric_tapered(p[0], p[1], p[2], p[3], p[4], &s, &d); break;
    case 23: st = rm_sections_channel_tapered(p[0], p[1], p[2], p[3], p[4], &s, &d); break;
    case 24: st = rm_sections_hollow_rectangle_rounded(p[0], p[1], p[2], p[3], &s, &d); break;
    case 25: st = rm_sections_i_shape_symmetric_filleted(p[0], p[1], p[2], p[3], p[4], &s, &d); break;
    default: error("unknown shape");
    }
    double v[24];
    memcpy(v, &s, sizeof v);
    return finish(st, &d, v, 24);
}

static const int TORSION_ARITY[5] = {1, 2, 2, 1, 2};

SEXP rm_r_torsion(SEXP id, SEXP args) {
    int k = asInteger(id);
    if (k < 0 || k > 4) error("unknown torsion function");
    const double *p = dbl(args, TORSION_ARITY[k], "args");
    double out = 0.0;
    rm_sections_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t st;
    switch (k) {
    case 0: st = rm_sections_torsion_circle(p[0], &out, &d); break;
    case 1: st = rm_sections_torsion_hollow_circle(p[0], p[1], &out, &d); break;
    case 2: st = rm_sections_torsion_ellipse(p[0], p[1], &out, &d); break;
    case 3: st = rm_sections_torsion_equilateral_triangle(p[0], &out, &d); break;
    default: st = rm_sections_torsion_rectangle(p[0], p[1], &out, &d); break;
    }
    return finish(st, &d, &out, 1);
}

/* kind 0: closed thin wall (area, flat segments); kind 1: open thin wall (flat segments). */
SEXP rm_r_thin_wall(SEXP kind, SEXP area, SEXP segs) {
    const double *p = dbl(segs, -1, "segments");
    if (XLENGTH(segs) % 2) error("segments must hold pairs");
    size_t n = (size_t)(XLENGTH(segs) / 2);
    double out = 0.0;
    rm_sections_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = asInteger(kind) == 0
        ? rm_sections_torsion_thin_wall_closed(asReal(area), p, n, &out, &d)
        : rm_sections_torsion_thin_wall_open_approx(p, n, &out, &d);
    return finish(st, &d, &out, 1);
}

/* kind 0: polygon section; kind 1: polygon plastic. xy is flat x, y pairs. */
SEXP rm_r_polygon(SEXP kind, SEXP xy) {
    const double *p = dbl(xy, -1, "xy");
    if (XLENGTH(xy) % 2) error("xy must hold pairs");
    size_t n = (size_t)(XLENGTH(xy) / 2);
    rm_sections_error_detail d;
    memset(&d, 0, sizeof d);
    if (asInteger(kind) == 0) {
        rm_sections_section s;
        memset(&s, 0, sizeof s);
        int32_t st = rm_sections_polygon(p, n, &s, &d);
        double v[24];
        memcpy(v, &s, sizeof v);
        return finish(st, &d, v, 24);
    }
    rm_sections_plastic pl;
    memset(&pl, 0, sizeof pl);
    int32_t st = rm_sections_polygon_plastic(p, n, &pl, &d);
    double v[4];
    memcpy(v, &pl, sizeof v);
    return finish(st, &d, v, 4);
}

/* parts: flat vector, 11 values per part: shape, params[6], dx, dy, angle, weight. */
SEXP rm_r_composite(SEXP parts) {
    const double *p = dbl(parts, -1, "parts");
    if (XLENGTH(parts) % 11) error("parts must hold 11 values per part");
    size_t n = (size_t)(XLENGTH(parts) / 11);
    rm_sections_part *arr = (rm_sections_part *)R_alloc(n ? n : 1, sizeof(rm_sections_part));
    for (size_t i = 0; i < n; i++) {
        const double *q = p + 11 * i;
        memset(&arr[i], 0, sizeof arr[i]);
        arr[i].shape = to_u32(q[0]);
        if (q[0] != (double)arr[i].shape) arr[i].shape = 4294967295u;
        for (int j = 0; j < 6; j++) arr[i].params[j] = q[1 + j];
        arr[i].dx = q[7];
        arr[i].dy = q[8];
        arr[i].angle = q[9];
        arr[i].weight = q[10];
    }
    rm_sections_section s;
    rm_sections_error_detail d;
    memset(&s, 0, sizeof s);
    memset(&d, 0, sizeof d);
    int32_t st = rm_sections_composite(arr, n, &s, &d);
    double v[24];
    memcpy(v, &s, sizeof v);
    return finish(st, &d, v, 24);
}

/* FEM: kind 0 torsion constant, 1 warping constant, 2 shear centre, 3 Pilkey, 4 Cowper. */
SEXP rm_r_fem(SEXP kind, SEXP nodes, SEXP tris, SEXP nu) {
    const double *p = dbl(nodes, -1, "nodes");
    if (XLENGTH(nodes) % 2) error("nodes must hold pairs");
    if (TYPEOF(tris) != INTSXP) error("triangles must be an integer vector");
    if (XLENGTH(tris) % 3) error("triangles must hold triples");
    size_t nn = (size_t)(XLENGTH(nodes) / 2), nt = (size_t)(XLENGTH(tris) / 3);
    size_t *t = (size_t *)R_alloc(XLENGTH(tris) ? (size_t)XLENGTH(tris) : 1, sizeof(size_t));
    for (R_xlen_t i = 0; i < XLENGTH(tris); i++) {
        int x = INTEGER(tris)[i];
        if (x == NA_INTEGER || x < 0) error("triangle indices must be zero-based and not negative");
        t[i] = (size_t)x;
    }
    double v[4] = {0, 0, 0, 0};
    int n = 1;
    rm_sections_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t st;
    switch (asInteger(kind)) {
    case 0: st = rm_sections_fem_torsion_constant(p, nn, t, nt, v, &d); break;
    case 1: st = rm_sections_fem_warping_constant(p, nn, t, nt, v, &d); break;
    case 2: st = rm_sections_fem_shear_centre(p, nn, t, nt, v, &d); n = 2; break;
    case 3: {
        rm_sections_shear_areas a;
        memset(&a, 0, sizeof a);
        st = rm_sections_fem_shear_areas_pilkey(p, nn, t, nt, asReal(nu), &a, &d);
        memcpy(v, &a, sizeof v);
        n = 4;
        break;
    }
    case 4: {
        rm_sections_shear_areas a;
        memset(&a, 0, sizeof a);
        st = rm_sections_fem_shear_areas_cowper(p, nn, t, nt, asReal(nu), &a, &d);
        memcpy(v, &a, sizeof v);
        n = 4;
        break;
    }
    default: error("unknown finite-element function");
    }
    return finish(st, &d, v, n);
}

/* kind 0: shift(ixx, iyy, ixy, area, dx, dy); 1: rotate(ixx, iyy, ixy, angle); 2: principal. */
SEXP rm_r_moments(SEXP kind, SEXP args) {
    int k = asInteger(kind);
    if (k < 0 || k > 2) error("unknown function");
    const double *p = dbl(args, k == 0 ? 6 : (k == 1 ? 4 : 3), "args");
    rm_sections_error_detail d;
    memset(&d, 0, sizeof d);
    double v[3] = {0, 0, 0};
    int32_t st;
    if (k == 0) {
        rm_sections_moments m;
        memset(&m, 0, sizeof m);
        st = rm_sections_shift(p[0], p[1], p[2], p[3], p[4], p[5], &m, &d);
        memcpy(v, &m, sizeof v);
    } else if (k == 1) {
        rm_sections_moments m;
        memset(&m, 0, sizeof m);
        st = rm_sections_rotate(p[0], p[1], p[2], p[3], &m, &d);
        memcpy(v, &m, sizeof v);
    } else {
        struct rm_sections_principal m;
        memset(&m, 0, sizeof m);
        st = rm_sections_principal(p[0], p[1], p[2], &m, &d);
        memcpy(v, &m, sizeof v);
    }
    return finish(st, &d, v, 3);
}

/* Uncertain inputs. id 0..4: torsion circle, hollow circle, ellipse, equilateral triangle,
   rectangle; 5: shift; 6: rotate. Returns list(status, field, reason, value, std_dev, note, grad);
   grad is outputs x inputs, row-major. */
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *,
                                int32_t *, double *, rm_sections_error_detail *);
static const propagate_fn PROPAGATE[7] = {
    rm_sections_torsion_circle_propagate, rm_sections_torsion_hollow_circle_propagate,
    rm_sections_torsion_ellipse_propagate, rm_sections_torsion_equilateral_triangle_propagate,
    rm_sections_torsion_rectangle_propagate, rm_sections_shift_propagate,
    rm_sections_rotate_propagate};
static const int PROPAGATE_IN[7] = {1, 2, 2, 1, 2, 6, 4};
static const int PROPAGATE_OUT[7] = {1, 1, 1, 1, 1, 3, 3};

SEXP rm_r_propagate(SEXP id, SEXP value, SEXP sd, SEXP corr) {
    int k = asInteger(id);
    if (k < 0 || k > 6) error("unknown function");
    int n = PROPAGATE_IN[k], m = PROPAGATE_OUT[k];
    const double *v = dbl(value, n, "value");
    const double *u = dbl(sd, n, "std_dev");
    const double *r = corr == R_NilValue ? NULL : dbl(corr, (R_xlen_t)n * n, "corr");
    double ov[3] = {0, 0, 0}, os[3] = {0, 0, 0}, grad[18];
    int32_t on[3] = {0, 0, 0};
    memset(grad, 0, sizeof grad);
    rm_sections_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = PROPAGATE[k](v, u, r, ov, os, on, grad, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 7));
    SEXP nm = PROTECT(allocVector(STRSXP, 7));
    const char *labels[7] = {"status", "field", "reason", "value", "std_dev", "note", "grad"};
    for (int i = 0; i < 7; i++) SET_STRING_ELT(nm, i, mkChar(labels[i]));
    setAttrib(res, R_NamesSymbol, nm);
    char field[33], reason[129];
    memcpy(field, d.field, 32);
    field[32] = 0;
    memcpy(reason, d.reason, 128);
    reason[128] = 0;
    SET_VECTOR_ELT(res, 0, ScalarInteger((int)st));
    SET_VECTOR_ELT(res, 1, mkString(field));
    SET_VECTOR_ELT(res, 2, mkString(reason));
    SEXP a = PROTECT(allocVector(REALSXP, m));
    SEXP b = PROTECT(allocVector(REALSXP, m));
    SEXP c = PROTECT(allocVector(INTSXP, m));
    SEXP g = PROTECT(allocVector(REALSXP, m * n));
    for (int i = 0; i < m; i++) {
        REAL(a)[i] = ov[i];
        REAL(b)[i] = os[i];
        INTEGER(c)[i] = (int)on[i];
    }
    for (int i = 0; i < m * n; i++) REAL(g)[i] = grad[i];
    SET_VECTOR_ELT(res, 3, a);
    SET_VECTOR_ELT(res, 4, b);
    SET_VECTOR_ELT(res, 5, c);
    SET_VECTOR_ELT(res, 6, g);
    UNPROTECT(6);
    return res;
}

SEXP rm_r_version(void) { return mkString(rm_sections_version()); }

SEXP rm_r_kind_name(SEXP code) {
    return mkString(rm_sections_error_kind_name((int32_t)asInteger(code)));
}

static const R_CallMethodDef CALLS[] = {
    {"rm_r_shape", (DL_FUNC)&rm_r_shape, 2},
    {"rm_r_torsion", (DL_FUNC)&rm_r_torsion, 2},
    {"rm_r_thin_wall", (DL_FUNC)&rm_r_thin_wall, 3},
    {"rm_r_polygon", (DL_FUNC)&rm_r_polygon, 2},
    {"rm_r_composite", (DL_FUNC)&rm_r_composite, 1},
    {"rm_r_fem", (DL_FUNC)&rm_r_fem, 4},
    {"rm_r_moments", (DL_FUNC)&rm_r_moments, 2},
    {"rm_r_propagate", (DL_FUNC)&rm_r_propagate, 4},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {"rm_r_kind_name", (DL_FUNC)&rm_r_kind_name, 1},
    {NULL, NULL, 0}};

void R_init_ricemathsections(DllInfo *info) {
    R_registerRoutines(info, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
