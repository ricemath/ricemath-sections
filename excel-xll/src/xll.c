#include <minwindef.h>
#include <libloaderapi.h>
/* MinGW's size_t provider varies with the clang include-cleaner version. */
#include <corecrt.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include "xll_abi.h"
#include "ricemath_sections.h"
#include "ricemath_sections_uncertain.h"

static XllCallback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *out, int count, XLOPER12 **args)
{
    return callback(function, count, args, out);
}
static XLOPER12 *scalar(int32_t status, double value)
{
    const int32_t kind = rm_sections_error_kind(status);
    result.xltype = status == 0 ? xltypeNum : xltypeErr;
    if (status == 0) { result.val.num = value; }
    else { result.val.err = kind >= RM_SECTIONS_INVALID_INPUT && kind <= RM_SECTIONS_OUT_OF_RANGE ? xlerrNum : xlerrValue; }
    return &result;
}
/* Coerce slices to row-major numeric arrays and release Excel's temporary. */
static int array_values_ex(XLOPER12 *input, double **values, size_t columns, size_t *count, int empty_is_zero)
{
    XLOPER12 converted = {0};
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || Excel12v(xlCoerce, &converted, 2, args) != xlretSuccess) { return 0; }
    int ok = converted.xltype == xltypeMulti && converted.val.array.rows >= 0 && converted.val.array.columns == (int32_t)columns;
    size_t length = 0;
    if (ok != 0) {
        length = (size_t)converted.val.array.rows * columns;
        ok = length == 0 || converted.val.array.lparray != NULL;
        if (ok != 0) { *values = malloc((length == 0 ? 1 : length) * sizeof **values); ok = *values != NULL; }
    }
    for (size_t i = 0; ok != 0 && i < length; ++i) {
        const XLOPER12 *cell = &converted.val.array.lparray[i];
        if (cell->xltype == xltypeNum) { (*values)[i] = cell->val.num; }
        else if (cell->xltype == xltypeInt) { (*values)[i] = (double)cell->val.w; }
        else if (empty_is_zero != 0 && (cell->xltype == xltypeNil || cell->xltype == xltypeMissing)) { (*values)[i] = 0.0; }
        else { ok = 0; }
    }
    XLOPER12 *free_args[] = {&converted};
    (void)Excel12v(xlFree, NULL, 1, free_args);
    if (ok == 0) { free(*values); *values = NULL; }
    *count = length; return ok;
}
static int array_values(XLOPER12 *input, double **values, size_t columns, size_t *count)
{
    return array_values_ex(input, values, columns, count, 0);
}
static XLOPER12 *vector(int32_t status, const double *values, size_t count)
{
    static _Thread_local XLOPER12 cells[24];
    if (status != 0) { return scalar(status, 0.0); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
/* A mesh: rows of x, y and rows of three node row numbers counted from 1. */
typedef struct { double *nodes; size_t *triangles; size_t node_count, triangle_count; } Mesh;
static void mesh_free(Mesh *mesh) { free(mesh->nodes); free(mesh->triangles); }
static int32_t mesh_read(XLOPER12 *nodes, XLOPER12 *triangles, Mesh *mesh)
{
    size_t length = 0;
    if (array_values(nodes, &mesh->nodes, 2, &length) == 0) { return RM_SECTIONS_UNKNOWN_ERROR; }
    mesh->node_count = length / 2;
    double *corners = NULL;
    if (array_values(triangles, &corners, 3, &length) == 0) { return RM_SECTIONS_UNKNOWN_ERROR; }
    mesh->triangle_count = length / 3;
    mesh->triangles = malloc((length == 0 ? 1 : length) * sizeof *mesh->triangles);
    int32_t status = mesh->triangles == NULL ? RM_SECTIONS_UNKNOWN_ERROR : 0;
    for (size_t i = 0; status == 0 && i < length; ++i) {
        const double v = corners[i];
        if (v >= 1.0 && v <= 4294967295.0 && v == (double)(uint32_t)v) { mesh->triangles[i] = (size_t)v - 1; }
        else { status = RM_SECTIONS_INVALID_INPUT; }
    }
    free(corners);
    return status;
}
/* Each shape supplies its checked C call and Excel signature. */
#define PARAM_CIRCLE double diameter
#define PARAM_HOLLOW_CIRCLE double diameter, double thickness
#define PARAM_ELLIPSE double width, double height
#define PARAM_TRIANGLE double side
#define PARAM_CLOSED double area, XLOPER12 *input
#define PARAM_OPEN XLOPER12 *input
#define PARAM_SHIFT XLOPER12 *input, double area, double dx, double dy
#define PARAM_ROTATE XLOPER12 *input, double angle
#define PARAM_PRINCIPAL XLOPER12 *input
#define PARAM_PLASTIC XLOPER12 *input
#define PARAM_POLYGON XLOPER12 *input
#define PARAM_HOLLOW_RECT_ROUNDED double width, double height, double thickness, double outer_radius
#define PARAM_I_SHAPE_FILLETED double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius
#define PARAM_FEM_J XLOPER12 *nodes, XLOPER12 *triangles
#define PARAM_FEM_CENTRE PARAM_FEM_J
#define PARAM_FEM_SHEAR XLOPER12 *nodes, XLOPER12 *triangles, double poisson_ratio
#define TYPE_FEM_J "QQQ$"
#define TYPE_FEM_CENTRE "QQQ$"
#define TYPE_FEM_SHEAR "QQQB$"
#define ARG_FEM_J "nodes,triangles"
#define ARG_FEM_CENTRE "nodes,triangles"
#define ARG_FEM_SHEAR "nodes,triangles,poisson_ratio"
#define TYPE_CIRCLE "QB$"
#define TYPE_HOLLOW_CIRCLE "QBB$"
#define TYPE_ELLIPSE "QBB$"
#define TYPE_TRIANGLE "QB$"
#define TYPE_CLOSED "QBQ$"
#define TYPE_OPEN "QQ$"
#define TYPE_SHIFT "QQBBB$"
#define TYPE_ROTATE "QQB$"
#define TYPE_PRINCIPAL "QQ$"
#define TYPE_PLASTIC "QQ$"
#define TYPE_POLYGON "QQ$"
#define TYPE_HOLLOW_RECT_ROUNDED "QBBBB$"
#define TYPE_I_SHAPE_FILLETED "QBBBBB$"
#define ARG_CIRCLE "diameter"
#define ARG_HOLLOW_CIRCLE "diameter,thickness"
#define ARG_ELLIPSE "width,height"
#define ARG_TRIANGLE "side"
#define ARG_CLOSED "enclosed_area,segments"
#define ARG_OPEN "segments"
#define ARG_SHIFT "m,area,dx,dy"
#define ARG_ROTATE "m,angle"
#define ARG_PRINCIPAL "m"
#define ARG_PLASTIC "vertices"
#define ARG_POLYGON "vertices"
#define ARG_HOLLOW_RECT_ROUNDED "width,height,thickness,outer_radius"
#define ARG_I_SHAPE_FILLETED "depth,flange_width,flange_thickness,web_thickness,root_radius"
#define PARAM_SECTOR double radius, double half_angle
#define TYPE_SECTOR TYPE_ELLIPSE
#define ARG_SECTOR "radius,half_angle"
#define PARAM_HOLLOW_RECT double width, double height, double thickness
#define TYPE_HOLLOW_RECT "QBBB$"
#define ARG_HOLLOW_RECT "width,height,thickness"
#define PARAM_I_SHAPE double depth, double top_width, double top_thickness, double bottom_width, double bottom_thickness, double web_thickness
#define TYPE_I_SHAPE "QBBBBBB$"
#define ARG_I_SHAPE "depth,top_width,top_thickness,bottom_width,bottom_thickness,web_thickness"
#define PARAM_SEMICIRCLE PARAM_CIRCLE
#define TYPE_SEMICIRCLE TYPE_CIRCLE
#define ARG_SEMICIRCLE ARG_CIRCLE
#define PARAM_TEE double depth, double flange_width, double flange_thickness, double web_thickness
#define TYPE_TEE TYPE_HOLLOW_RECT_ROUNDED
#define ARG_TEE "depth,flange_width,flange_thickness,web_thickness"
#define CALL_SECTOR(fn) rm_sections_section out = {0}; int32_t status = fn(radius, half_angle, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define CALL_HOLLOW_RECT(fn) rm_sections_section out = {0}; int32_t status = fn(width, height, thickness, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define CALL_I_SHAPE(fn) rm_sections_section out = {0}; int32_t status = fn(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define CALL_SEMICIRCLE(fn) rm_sections_section out = {0}; int32_t status = fn(diameter, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define CALL_TEE(fn) rm_sections_section out = {0}; int32_t status = fn(depth, flange_width, flange_thickness, web_thickness, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define CALL_CIRCLE(fn) double out = 0; int32_t status = fn(diameter, &out, NULL); return scalar(status, out)
#define CALL_HOLLOW_CIRCLE(fn) double out = 0; int32_t status = fn(diameter, thickness, &out, NULL); return scalar(status, out)
#define CALL_ELLIPSE(fn) double out = 0; int32_t status = fn(width, height, &out, NULL); return scalar(status, out)
#define CALL_TRIANGLE(fn) double out = 0; int32_t status = fn(side, &out, NULL); return scalar(status, out)
#define INPUT(cols) double *values = NULL; size_t count = 0; if (array_values(input, &values, cols, &count) == 0) { return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0); }
#define CALL_CLOSED(fn) INPUT(2) double out = 0; int32_t status = fn(area, values, count / 2, &out, NULL); free(values); return scalar(status, out)
#define CALL_OPEN(fn) INPUT(2) double out = 0; int32_t status = fn(values, count / 2, &out, NULL); free(values); return scalar(status, out)
#define MOMENTS_INPUT INPUT(3) if (count != 3) { free(values); return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0); }
#define CALL_SHIFT(fn) MOMENTS_INPUT rm_sections_moments out = {0}; int32_t status = fn(values[0], values[1], values[2], area, dx, dy, &out, NULL); double data[3]; memcpy(data, &out, sizeof data); free(values); return vector(status, data, 3)
#define CALL_ROTATE(fn) MOMENTS_INPUT rm_sections_moments out = {0}; int32_t status = fn(values[0], values[1], values[2], angle, &out, NULL); double data[3]; memcpy(data, &out, sizeof data); free(values); return vector(status, data, 3)
#define CALL_PRINCIPAL(fn) MOMENTS_INPUT struct rm_sections_principal out = {0}; int32_t status = fn(values[0], values[1], values[2], &out, NULL); double data[3]; memcpy(data, &out, sizeof data); free(values); return vector(status, data, 3)
#define CALL_PLASTIC(fn) INPUT(2) rm_sections_plastic out = {0}; int32_t status = fn(values, count / 2, &out, NULL); double data[4]; memcpy(data, &out, sizeof data); free(values); return vector(status, data, 4)
#define CALL_POLYGON(fn) INPUT(2) rm_sections_section out = {0}; int32_t status = fn(values, count / 2, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); free(values); return vector(status, data, 24)
#define CALL_HOLLOW_RECT_ROUNDED(fn) rm_sections_section out = {0}; int32_t status = fn(width, height, thickness, outer_radius, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define CALL_I_SHAPE_FILLETED(fn) rm_sections_section out = {0}; int32_t status = fn(depth, flange_width, flange_thickness, web_thickness, root_radius, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define MESH_INPUT Mesh mesh = {0}; int32_t status = mesh_read(nodes, triangles, &mesh);
#define MESH_ARGS mesh.nodes, mesh.node_count, mesh.triangles, mesh.triangle_count
#define CALL_FEM_J(fn) MESH_INPUT double out = 0; if (status == 0) { status = fn(MESH_ARGS, &out, NULL); } mesh_free(&mesh); return scalar(status, out)
#define CALL_FEM_CENTRE(fn) MESH_INPUT double data[2] = {0}; if (status == 0) { status = fn(MESH_ARGS, data, NULL); } mesh_free(&mesh); return vector(status, data, 2)
#define CALL_FEM_SHEAR(fn) MESH_INPUT rm_sections_shear_areas out = {0}; if (status == 0) { status = fn(MESH_ARGS, poisson_ratio, &out, NULL); } double data[4]; memcpy(data, &out, sizeof data); mesh_free(&mesh); return vector(status, data, 4)
/* Widen the library's f32 results exactly once for Excel's numeric cells.
 * memcpy avoids treating distinct C result structs as float arrays. */
static XLOPER12 *result_f32(int32_t status, const void *out, size_t count)
{
    float fields[24] = {0};
    double data[24] = {0};
    memcpy(fields, out, count * sizeof *fields);
    for (size_t i = 0; i < count; ++i) { data[i] = (double)fields[i]; }
    return count == 1 ? scalar(status, data[0]) : vector(status, data, count);
}
/* Reuse range coercion, then round each cell once before calling the f32 API. */
static int array_values_f32(XLOPER12 *input, float **values, size_t columns, size_t *count)
{
    double *wide = NULL;
    if (array_values(input, &wide, columns, count) == 0) { return 0; }
    *values = malloc((*count == 0 ? 1 : *count) * sizeof **values);
    if (*values != NULL) {
        for (size_t i = 0; i < *count; ++i) { (*values)[i] = (float)wide[i]; }
    }
    free(wide);
    return *values != NULL;
}
#define F32_CALL(type, n, cleanup, fn, ...) type out = {0}; int32_t status = fn(__VA_ARGS__, &out, NULL); free(cleanup); return result_f32(status, &out, n)
#define INPUT_F32(cols) float *values = NULL; size_t count = 0; if (array_values_f32(input, &values, cols, &count) == 0) { return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0); }
#define MOMENTS_F32 INPUT_F32(3) if (count != 3) { free(values); return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0); }
#define CALL_CIRCLE_F32(fn) F32_CALL(float, 1, NULL, fn, (float)diameter)
#define CALL_HOLLOW_CIRCLE_F32(fn) F32_CALL(float, 1, NULL, fn, (float)diameter, (float)thickness)
#define CALL_ELLIPSE_F32(fn) F32_CALL(float, 1, NULL, fn, (float)width, (float)height)
#define CALL_TRIANGLE_F32(fn) F32_CALL(float, 1, NULL, fn, (float)side)
#define CALL_CLOSED_F32(fn) INPUT_F32(2) F32_CALL(float, 1, values, fn, (float)area, values, count / 2)
#define CALL_OPEN_F32(fn) INPUT_F32(2) F32_CALL(float, 1, values, fn, values, count / 2)
#define CALL_SHIFT_F32(fn) MOMENTS_F32 F32_CALL(rm_sections_moments_f32, 3, values, fn, values[0], values[1], values[2], (float)area, (float)dx, (float)dy)
#define CALL_ROTATE_F32(fn) MOMENTS_F32 F32_CALL(rm_sections_moments_f32, 3, values, fn, values[0], values[1], values[2], (float)angle)
#define CALL_PRINCIPAL_F32(fn) MOMENTS_F32 F32_CALL(struct rm_sections_principal_f32, 3, values, fn, values[0], values[1], values[2])
#define CALL_PLASTIC_F32(fn) INPUT_F32(2) F32_CALL(rm_sections_plastic_f32, 4, values, fn, values, count / 2)
#define CALL_SECTOR_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)radius, (float)half_angle)
#define CALL_HOLLOW_RECT_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)width, (float)height, (float)thickness)
#define CALL_I_SHAPE_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)depth, (float)top_width, (float)top_thickness, (float)bottom_width, (float)bottom_thickness, (float)web_thickness)
#define CALL_SEMICIRCLE_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)diameter)
#define CALL_TEE_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)depth, (float)flange_width, (float)flange_thickness, (float)web_thickness)
#define PARAM_CIRCLE_F32 PARAM_CIRCLE
#define TYPE_CIRCLE_F32 TYPE_CIRCLE
#define ARG_CIRCLE_F32 ARG_CIRCLE
#define PARAM_HOLLOW_CIRCLE_F32 PARAM_HOLLOW_CIRCLE
#define TYPE_HOLLOW_CIRCLE_F32 TYPE_HOLLOW_CIRCLE
#define ARG_HOLLOW_CIRCLE_F32 ARG_HOLLOW_CIRCLE
#define PARAM_ELLIPSE_F32 PARAM_ELLIPSE
#define TYPE_ELLIPSE_F32 TYPE_ELLIPSE
#define ARG_ELLIPSE_F32 ARG_ELLIPSE
#define PARAM_TRIANGLE_F32 PARAM_TRIANGLE
#define TYPE_TRIANGLE_F32 TYPE_TRIANGLE
#define ARG_TRIANGLE_F32 ARG_TRIANGLE
#define PARAM_CLOSED_F32 PARAM_CLOSED
#define TYPE_CLOSED_F32 TYPE_CLOSED
#define ARG_CLOSED_F32 ARG_CLOSED
#define PARAM_OPEN_F32 PARAM_OPEN
#define TYPE_OPEN_F32 TYPE_OPEN
#define ARG_OPEN_F32 ARG_OPEN
#define PARAM_SHIFT_F32 PARAM_SHIFT
#define TYPE_SHIFT_F32 TYPE_SHIFT
#define ARG_SHIFT_F32 ARG_SHIFT
#define PARAM_ROTATE_F32 PARAM_ROTATE
#define TYPE_ROTATE_F32 TYPE_ROTATE
#define ARG_ROTATE_F32 ARG_ROTATE
#define PARAM_PRINCIPAL_F32 PARAM_PRINCIPAL
#define TYPE_PRINCIPAL_F32 TYPE_PRINCIPAL
#define ARG_PRINCIPAL_F32 ARG_PRINCIPAL
#define PARAM_PLASTIC_F32 PARAM_PLASTIC
#define TYPE_PLASTIC_F32 TYPE_PLASTIC
#define ARG_PLASTIC_F32 ARG_PLASTIC
#define PARAM_SECTOR_F32 PARAM_SECTOR
#define TYPE_SECTOR_F32 TYPE_SECTOR
#define ARG_SECTOR_F32 ARG_SECTOR
#define PARAM_HOLLOW_RECT_F32 PARAM_HOLLOW_RECT
#define TYPE_HOLLOW_RECT_F32 TYPE_HOLLOW_RECT
#define ARG_HOLLOW_RECT_F32 ARG_HOLLOW_RECT
#define PARAM_I_SHAPE_F32 PARAM_I_SHAPE
#define TYPE_I_SHAPE_F32 TYPE_I_SHAPE
#define ARG_I_SHAPE_F32 ARG_I_SHAPE
#define PARAM_SEMICIRCLE_F32 PARAM_SEMICIRCLE
#define TYPE_SEMICIRCLE_F32 TYPE_SEMICIRCLE
#define ARG_SEMICIRCLE_F32 ARG_SEMICIRCLE
#define PARAM_TEE_F32 PARAM_TEE
#define TYPE_TEE_F32 TYPE_TEE
#define ARG_TEE_F32 ARG_TEE
#define PARAM_I_SHAPE_FILLETED_F32 PARAM_I_SHAPE_FILLETED
#define TYPE_I_SHAPE_FILLETED_F32 TYPE_I_SHAPE_FILLETED
#define ARG_I_SHAPE_FILLETED_F32 ARG_I_SHAPE_FILLETED
#define CALL_I_SHAPE_FILLETED_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)depth, (float)flange_width, (float)flange_thickness, (float)web_thickness, (float)root_radius)
#define PARAM_ANGLE_FILLETED double leg_x, double leg_y, double thickness, double root_radius
#define TYPE_ANGLE_FILLETED "QBBBB$"
#define ARG_ANGLE_FILLETED "leg_x,leg_y,thickness,root_radius"
#define CALL_ANGLE_FILLETED(fn) rm_sections_section out = {0}; int32_t status = fn(leg_x, leg_y, thickness, root_radius, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_ANGLE_FILLETED_F32 PARAM_ANGLE_FILLETED
#define TYPE_ANGLE_FILLETED_F32 TYPE_ANGLE_FILLETED
#define ARG_ANGLE_FILLETED_F32 ARG_ANGLE_FILLETED
#define CALL_ANGLE_FILLETED_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)leg_x, (float)leg_y, (float)thickness, (float)root_radius)
#define PARAM_TAPERED double depth, double flange_width, double flange_thickness, double web_thickness, double slope
#define TYPE_TAPERED "QBBBBB$"
#define ARG_TAPERED "depth,flange_width,flange_thickness,web_thickness,slope"
#define CALL_TAPERED(fn) rm_sections_section out = {0}; int32_t status = fn(depth, flange_width, flange_thickness, web_thickness, slope, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_TAPERED_F32 PARAM_TAPERED
#define TYPE_TAPERED_F32 TYPE_TAPERED
#define ARG_TAPERED_F32 ARG_TAPERED
#define CALL_TAPERED_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)depth, (float)flange_width, (float)flange_thickness, (float)web_thickness, (float)slope)
/* Five more constructors: angle_equal, composite, hollow_ellipse, regular_polygon, trapezoid. */
#define PARAM_ANGLE_EQUAL double leg, double thickness
#define TYPE_ANGLE_EQUAL "QBB$"
#define ARG_ANGLE_EQUAL "leg,thickness"
#define CALL_ANGLE_EQUAL(fn) rm_sections_section out = {0}; int32_t status = fn(leg, thickness, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_HOLLOW_ELLIPSE double width, double height, double inner_width, double inner_height
#define TYPE_HOLLOW_ELLIPSE "QBBBB$"
#define ARG_HOLLOW_ELLIPSE "width,height,inner_width,inner_height"
#define CALL_HOLLOW_ELLIPSE(fn) rm_sections_section out = {0}; int32_t status = fn(width, height, inner_width, inner_height, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_TRAPEZOID double bottom_width, double top_width, double height
#define TYPE_TRAPEZOID "QBBB$"
#define ARG_TRAPEZOID "bottom_width,top_width,height"
#define CALL_TRAPEZOID(fn) rm_sections_section out = {0}; int32_t status = fn(bottom_width, top_width, height, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_REGULAR_POLYGON double sides, double circumradius
#define TYPE_REGULAR_POLYGON "QBB$"
#define ARG_REGULAR_POLYGON "sides,circumradius"
/* Excel passes sides as a double: only a whole number in the range of uint32_t is a valid count. */
static int whole_u32(double value, uint32_t *out)
{
    if (!(value >= 0.0 && value <= 4294967295.0) || value != (double)(uint32_t)value) { return 0; }
    *out = (uint32_t)value; return 1;
}
#define CALL_REGULAR_POLYGON(fn) uint32_t count = 0; if (whole_u32(sides, &count) == 0) { return scalar(RM_SECTIONS_INVALID_INPUT, 0); } \
    rm_sections_section out = {0}; int32_t status = fn(count, circumradius, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
/* Composite: one row for each part, 11 columns: shape, six shape parameters, dx, dy, angle, weight. */
#define PARAM_COMPOSITE XLOPER12 *input
#define TYPE_COMPOSITE "QQ$"
#define ARG_COMPOSITE "parts"
#define CALL_COMPOSITE(fn) INPUT(11) \
    rm_sections_part *parts = calloc(count / 11 + 1, sizeof *parts); \
    if (parts == NULL) { free(values); return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0); } \
    int32_t status = 0; \
    for (size_t i = 0; status == 0 && i < count / 11; ++i) { \
        const double *row = &values[i * 11]; \
        if (whole_u32(row[0], &parts[i].shape) == 0) { status = RM_SECTIONS_INVALID_INPUT; } \
        for (size_t k = 0; k < 6; ++k) { parts[i].params[k] = row[1 + k]; } \
        parts[i].dx = row[7]; parts[i].dy = row[8]; parts[i].angle = row[9]; parts[i].weight = row[10]; \
    } \
    rm_sections_section out = {0}; \
    if (status == 0) { status = fn(parts, count / 11, &out, NULL); } \
    double data[24]; memcpy(data, &out, sizeof data); free(parts); free(values); return vector(status, data, 24)
#define PARAM_ANGLE_EQUAL_F32 PARAM_ANGLE_EQUAL
#define TYPE_ANGLE_EQUAL_F32 TYPE_ANGLE_EQUAL
#define ARG_ANGLE_EQUAL_F32 ARG_ANGLE_EQUAL
#define CALL_ANGLE_EQUAL_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)leg, (float)thickness)
#define PARAM_HOLLOW_ELLIPSE_F32 PARAM_HOLLOW_ELLIPSE
#define TYPE_HOLLOW_ELLIPSE_F32 TYPE_HOLLOW_ELLIPSE
#define ARG_HOLLOW_ELLIPSE_F32 ARG_HOLLOW_ELLIPSE
#define CALL_HOLLOW_ELLIPSE_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)width, (float)height, (float)inner_width, (float)inner_height)
#define PARAM_TRAPEZOID_F32 PARAM_TRAPEZOID
#define TYPE_TRAPEZOID_F32 TYPE_TRAPEZOID
#define ARG_TRAPEZOID_F32 ARG_TRAPEZOID
#define CALL_TRAPEZOID_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)bottom_width, (float)top_width, (float)height)
#define PARAM_REGULAR_POLYGON_F32 PARAM_REGULAR_POLYGON
#define TYPE_REGULAR_POLYGON_F32 TYPE_REGULAR_POLYGON
#define ARG_REGULAR_POLYGON_F32 ARG_REGULAR_POLYGON
#define CALL_REGULAR_POLYGON_F32(fn) uint32_t count = 0; if (whole_u32(sides, &count) == 0) { return scalar(RM_SECTIONS_INVALID_INPUT, 0); } \
    F32_CALL(rm_sections_section_f32, 24, NULL, fn, count, (float)circumradius)
#define PARAM_COMPOSITE_F32 PARAM_COMPOSITE
#define TYPE_COMPOSITE_F32 TYPE_COMPOSITE
#define ARG_COMPOSITE_F32 ARG_COMPOSITE
#define CALL_COMPOSITE_F32(fn) INPUT_F32(11) \
    rm_sections_part_f32 *parts = calloc(count / 11 + 1, sizeof *parts); \
    if (parts == NULL) { free(values); return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0); } \
    int32_t status = 0; \
    for (size_t i = 0; status == 0 && i < count / 11; ++i) { \
        const float *row = &values[i * 11]; \
        if (whole_u32((double)row[0], &parts[i].shape) == 0) { status = RM_SECTIONS_INVALID_INPUT; } \
        for (size_t k = 0; k < 6; ++k) { parts[i].params[k] = row[1 + k]; } \
        parts[i].dx = row[7]; parts[i].dy = row[8]; parts[i].angle = row[9]; parts[i].weight = row[10]; \
    } \
    rm_sections_section_f32 out = {0}; \
    if (status == 0) { status = fn(parts, count / 11, &out, NULL); } \
    free(parts); free(values); return result_f32(status, &out, 24)
/* Nine plain shape constructors. circle uses the SEMICIRCLE form (one diameter);
 * channel, i_shape_symmetric and z_shape use the TEE form (four lengths). */
#define PARAM_PLAIN_WH double width, double height
#define TYPE_PLAIN_WH "QBB$"
#define ARG_PLAIN_WH "width,height"
#define CALL_PLAIN_WH(fn) rm_sections_section out = {0}; int32_t status = fn(width, height, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_PLAIN_HC double diameter, double thickness
#define TYPE_PLAIN_HC "QBB$"
#define ARG_PLAIN_HC "diameter,thickness"
#define CALL_PLAIN_HC(fn) rm_sections_section out = {0}; int32_t status = fn(diameter, thickness, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_PLAIN_TRI double base, double height, double apex_offset
#define TYPE_PLAIN_TRI "QBBB$"
#define ARG_PLAIN_TRI "base,height,apex_offset"
#define CALL_PLAIN_TRI(fn) rm_sections_section out = {0}; int32_t status = fn(base, height, apex_offset, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_PLAIN_ANGLE double leg_x, double leg_y, double thickness
#define TYPE_PLAIN_ANGLE "QBBB$"
#define ARG_PLAIN_ANGLE "leg_x,leg_y,thickness"
#define CALL_PLAIN_ANGLE(fn) rm_sections_section out = {0}; int32_t status = fn(leg_x, leg_y, thickness, &out, NULL); double data[24]; memcpy(data, &out, sizeof data); return vector(status, data, 24)
#define PARAM_PLAIN_WH_F32 PARAM_PLAIN_WH
#define TYPE_PLAIN_WH_F32 TYPE_PLAIN_WH
#define ARG_PLAIN_WH_F32 ARG_PLAIN_WH
#define CALL_PLAIN_WH_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)width, (float)height)
#define PARAM_PLAIN_HC_F32 PARAM_PLAIN_HC
#define TYPE_PLAIN_HC_F32 TYPE_PLAIN_HC
#define ARG_PLAIN_HC_F32 ARG_PLAIN_HC
#define CALL_PLAIN_HC_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)diameter, (float)thickness)
#define PARAM_PLAIN_TRI_F32 PARAM_PLAIN_TRI
#define TYPE_PLAIN_TRI_F32 TYPE_PLAIN_TRI
#define ARG_PLAIN_TRI_F32 ARG_PLAIN_TRI
#define CALL_PLAIN_TRI_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)base, (float)height, (float)apex_offset)
#define PARAM_PLAIN_ANGLE_F32 PARAM_PLAIN_ANGLE
#define TYPE_PLAIN_ANGLE_F32 TYPE_PLAIN_ANGLE
#define ARG_PLAIN_ANGLE_F32 ARG_PLAIN_ANGLE
#define CALL_PLAIN_ANGLE_F32(fn) F32_CALL(rm_sections_section_f32, 24, NULL, fn, (float)leg_x, (float)leg_y, (float)thickness)
#define UDF(name, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PARAM_##shape); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PARAM_##shape) { CALL_##shape(rm_sections_##name); }
#include "udf_list.h"
#undef UDF
typedef struct { const char *symbol, *type, *name, *args, *help; } Entry;
static const Entry entries[] = {
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "SECTIONS." #id, ARG_##shape, help},
#include "udf_list.h"
#undef UDF
};
static void string_value(XLOPER12 *value, XCHAR *buffer, const char *text)
{
    size_t len = strlen(text);
    if (len > 254) { len = 254; }
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)len; value->xltype = xltypeStr; value->val.str = buffer;
}
/* Uncertain forms (suffix _U): one standard deviation for each input, in the same order.
 * The result is a row for each output: value, std_dev, note. An empty standard deviation
 * counts as 0. An unavailable output has #N/A in two cells and the reason in the note. */
static XLOPER12 *u_error(int32_t status)
{
    const int32_t kind = rm_sections_error_kind(status);
    const int bad_input = (kind >= RM_SECTIONS_INVALID_INPUT && kind <= RM_SECTIONS_OUT_OF_RANGE) ||
                          kind == RM_SECTIONS_BAD_STD_DEV || kind == RM_SECTIONS_BAD_CORRELATION ||
                          kind == RM_SECTIONS_UNAVAILABLE;
    result.xltype = xltypeErr;
    result.val.err = bad_input ? xlerrNum : xlerrValue;
    return &result;
}
static XLOPER12 *u_result(int32_t status, const rm_measured_out *outs, size_t count, const char *const *inputs, size_t input_count)
{
    static _Thread_local XLOPER12 cells[9];
    static _Thread_local XCHAR notes[3][256];
    if (status != 0) { return u_error(status); }
    for (size_t r = 0; r < count; ++r) {
        XLOPER12 *row = &cells[r * 3];
        const int32_t kind = outs[r].note & 255;
        const size_t position = (size_t)(outs[r].note >> 8);
        char text[200] = "";
        if (kind == RM_NOTE_UNAVAILABLE) {
            row[0].xltype = xltypeErr; row[0].val.err = xlerrNA;
            row[1].xltype = xltypeErr; row[1].val.err = xlerrNA;
            (void)snprintf(text, sizeof text, "%s", rm_sections_note_text(outs[r].note));
        } else {
            row[0].xltype = xltypeNum; row[0].val.num = outs[r].value;
            row[1].xltype = xltypeNum; row[1].val.num = outs[r].std_dev;
            if (kind == RM_NOTE_NEAR_LIMIT) {
                (void)snprintf(text, sizeof text, "near_limit: %s is within 2 standard deviations of its limit or of a formula seam",
                               position >= 1 && position <= input_count ? inputs[position - 1] : "an input");
            }
        }
        string_value(&row[2], notes[r], text);
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)count; result.val.array.columns = 3;
    return &result;
}
#define MEASURED(v, s) ((rm_measured){(v), (s)})
/* The C parameters have fixed names; a and b are only turned into text for the note. */
#define UDF_U1(name, a) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double x, double x_sd); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double x, double x_sd) \
    { \
        static const char *const inputs[] = {#a}; \
        rm_measured_out out = {0}; \
        const int32_t status = rm_sections_##name##_u(MEASURED(x, x_sd), &out, NULL); \
        return u_result(status, &out, 1, inputs, 1); \
    }
#define UDF_U2(name, a, b) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double x, double y, double x_sd, double y_sd); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(double x, double y, double x_sd, double y_sd) \
    { \
        static const char *const inputs[] = {#a, #b}; \
        rm_measured_out out = {0}; \
        const int32_t status = rm_sections_##name##_u(MEASURED(x, x_sd), MEASURED(y, y_sd), &out, NULL); \
        return u_result(status, &out, 1, inputs, 2); \
    }
UDF_U1(torsion_circle, diameter)
UDF_U2(torsion_hollow_circle, diameter, thickness)
UDF_U2(torsion_ellipse, width, height)
UDF_U1(torsion_equilateral_triangle, side)
UDF_U2(torsion_rectangle, width, height)
/* Read the three moments and their three standard deviations; a missing range counts as 0. */
static int32_t u_moments(XLOPER12 *input, XLOPER12 *deviation, rm_measured *m)
{
    double *values = NULL;
    double *sd = NULL;
    size_t count = 0;
    size_t sd_count = 0;
    if (array_values(input, &values, 3, &count) == 0) { return RM_SECTIONS_UNKNOWN_ERROR; }
    int32_t status = count == 3 ? 0 : RM_SECTIONS_UNKNOWN_ERROR;
    if (status == 0 && deviation != NULL && deviation->xltype != xltypeMissing && deviation->xltype != xltypeNil) {
        if (array_values_ex(deviation, &sd, 3, &sd_count, 1) == 0 || sd_count != 3) { status = RM_SECTIONS_UNKNOWN_ERROR; }
    }
    for (size_t i = 0; status == 0 && i < 3; ++i) { m[i] = MEASURED(values[i], sd != NULL ? sd[i] : 0.0); }
    free(values); free(sd);
    return status;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_shift_u(XLOPER12 *input, double area, double dx, double dy, XLOPER12 *m_sd, double area_sd, double dx_sd, double dy_sd);
__declspec(dllexport) XLOPER12 *WINAPI xll_shift_u(XLOPER12 *input, double area, double dx, double dy, XLOPER12 *m_sd, double area_sd, double dx_sd, double dy_sd)
{
    static const char *const inputs[] = {"ixx", "iyy", "ixy", "area", "dx", "dy"};
    rm_measured m[3] = {{0, 0}, {0, 0}, {0, 0}};
    int32_t status = u_moments(input, m_sd, m);
    if (status != 0) { return scalar(status, 0.0); }
    rm_sections_moments_u out = {0};
    status = rm_sections_shift_u(m[0], m[1], m[2], MEASURED(area, area_sd), MEASURED(dx, dx_sd), MEASURED(dy, dy_sd), &out, NULL);
    rm_measured_out outs[3];
    (void)memcpy(outs, &out, sizeof outs);
    return u_result(status, outs, 3, inputs, 6);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_rotate_u(XLOPER12 *input, double angle, XLOPER12 *m_sd, double angle_sd);
__declspec(dllexport) XLOPER12 *WINAPI xll_rotate_u(XLOPER12 *input, double angle, XLOPER12 *m_sd, double angle_sd)
{
    static const char *const inputs[] = {"ixx", "iyy", "ixy", "angle"};
    rm_measured m[3] = {{0, 0}, {0, 0}, {0, 0}};
    int32_t status = u_moments(input, m_sd, m);
    if (status != 0) { return scalar(status, 0.0); }
    rm_sections_moments_u out = {0};
    status = rm_sections_rotate_u(m[0], m[1], m[2], MEASURED(angle, angle_sd), &out, NULL);
    rm_measured_out outs[3];
    (void)memcpy(outs, &out, sizeof outs);
    return u_result(status, outs, 3, inputs, 4);
}
static const Entry entries_u[] = {
    {"xll_torsion_circle_u", "QBB$", "SECTIONS.TORSION_CIRCLE_U", "diameter,diameter_sd", "Torsion constant of a solid circular shaft with a standard deviation. One row: value, std_dev, note. Empty standard deviation is 0."},
    {"xll_torsion_hollow_circle_u", "QBBBB$", "SECTIONS.TORSION_HOLLOW_CIRCLE_U", "diameter,thickness,diameter_sd,thickness_sd", "Torsion constant of a circular tube with standard deviations. One row: value, std_dev, note."},
    {"xll_torsion_ellipse_u", "QBBBB$", "SECTIONS.TORSION_ELLIPSE_U", "width,height,width_sd,height_sd", "Torsion constant of a solid ellipse with standard deviations. One row: value, std_dev, note."},
    {"xll_torsion_equilateral_triangle_u", "QBB$", "SECTIONS.TORSION_EQUILATERAL_TRIANGLE_U", "side,side_sd", "Torsion constant of a solid equilateral triangle with a standard deviation. One row: value, std_dev, note."},
    {"xll_torsion_rectangle_u", "QBBBB$", "SECTIONS.TORSION_RECTANGLE_U", "width,height,width_sd,height_sd", "Rectangle torsion with standard deviations. One row: value, std_dev, note."},
    {"xll_shift_u", "QQBBBQBBB$", "SECTIONS.SHIFT_U", "m,area,dx,dy,m_sd,area_sd,dx_sd,dy_sd", "Parallel axes with standard deviations. Three rows (ixx, iyy, ixy): value, std_dev, note."},
    {"xll_rotate_u", "QQBQB$", "SECTIONS.ROTATE_U", "m,angle,m_sd,angle_sd", "Rotate axes with standard deviations. Three rows (ixx, iyy, ixy): value, std_dev, note."},
};
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void)
{
    callback = (XllCallback)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = module.xltype == xltypeStr;
    const size_t plain_count = sizeof entries / sizeof entries[0];
    for (size_t row = 0; ok != 0 && row < plain_count + sizeof entries_u / sizeof entries_u[0]; ++row) {
        const Entry *entry = row < plain_count ? &entries[row] : &entries_u[row - plain_count];
        const char *texts[] = {entry->symbol, entry->type, entry->name,
                              entry->args, "", "ricemath sections", "", "", entry->help};
        XLOPER12 values[10] = {0};
        XLOPER12 registered = {0};
        XLOPER12 *args[10];
        XCHAR strings[9][256];
        values[0] = module;
        for (size_t i = 0; i < 9; ++i) { string_value(&values[i + 1], strings[i], texts[i]); }
        values[5].xltype = xltypeNum; values[5].val.num = 1.0;
        for (size_t i = 0; i < 10; ++i) { args[i] = &values[i]; }
        ok = Excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
    }
    XLOPER12 *free_args[] = {&module};
    (void)Excel12v(xlFree, NULL, 1, free_args);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action)
{
    XLOPER12 converted = {0};
    XLOPER12 type = {.val.w = xltypeInt, .xltype = xltypeInt};
    XLOPER12 *args[] = {action, &type};
    if (action == NULL || callback == NULL || Excel12v(xlCoerce, &converted, 2, args) != xlretSuccess) { return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0.0); }
    const int is_one = (converted.xltype == xltypeInt && converted.val.w == 1) || (converted.xltype == xltypeNum && converted.val.num == 1.0);
    XLOPER12 *free_args[] = {&converted};
    (void)Excel12v(xlFree, NULL, 1, free_args);
    if (is_one == 0) { return scalar(RM_SECTIONS_UNKNOWN_ERROR, 0.0); }
    static _Thread_local XCHAR name[256];
    string_value(&result, name, "ricemath sections"); return &result;
}
