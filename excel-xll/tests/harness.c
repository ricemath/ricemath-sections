/* Windows host for registration and bit-for-bit scalar UDF checks. */
#include <minwindef.h>
#include <libloaderapi.h>
/* MinGW's size_t provider varies with the clang include-cleaner version. */
#include <corecrt.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <float.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_sections.h"

static unsigned seen[87];
static unsigned failures;
static unsigned frees;
static int fail_registration;
static int fail_name;
static const char *const names[] = {"TORSION_CIRCLE", "TORSION_HOLLOW_CIRCLE", "TORSION_ELLIPSE", "TORSION_EQUILATERAL_TRIANGLE", "TORSION_RECTANGLE", "TORSION_THIN_WALL_CLOSED", "TORSION_THIN_WALL_OPEN_APPROX", "SHIFT", "ROTATE", "PRINCIPAL", "POLYGON_PLASTIC", "POLYGON", "FEM_TORSION_CONSTANT", "FEM_WARPING_CONSTANT", "FEM_SHEAR_CENTRE", "FEM_SHEAR_AREAS_PILKEY", "FEM_SHEAR_AREAS_COWPER", "HOLLOW_RECTANGLE_ROUNDED", "I_SHAPE_SYMMETRIC_FILLETED", "CIRCULAR_SECTOR", "CIRCULAR_SEGMENT", "HOLLOW_RECTANGLE", "I_SHAPE", "SEMICIRCLE", "TEE", "TORSION_CIRCLE_F32", "TORSION_HOLLOW_CIRCLE_F32", "TORSION_ELLIPSE_F32", "TORSION_EQUILATERAL_TRIANGLE_F32", "TORSION_RECTANGLE_F32", "TORSION_THIN_WALL_CLOSED_F32", "TORSION_THIN_WALL_OPEN_APPROX_F32", "SHIFT_F32", "ROTATE_F32", "PRINCIPAL_F32", "POLYGON_PLASTIC_F32", "CIRCULAR_SECTOR_F32", "CIRCULAR_SEGMENT_F32", "HOLLOW_RECTANGLE_F32", "I_SHAPE_F32", "SEMICIRCLE_F32", "TEE_F32", "CHANNEL_FILLETED", "CHANNEL_FILLETED_F32", "TEE_FILLETED", "TEE_FILLETED_F32", "ANGLE_FILLETED", "ANGLE_FILLETED_F32", "I_SHAPE_SYMMETRIC_TAPERED", "I_SHAPE_SYMMETRIC_TAPERED_F32", "CHANNEL_TAPERED", "CHANNEL_TAPERED_F32", "ANGLE_EQUAL", "ANGLE_EQUAL_F32", "COMPOSITE", "COMPOSITE_F32", "HOLLOW_ELLIPSE", "HOLLOW_ELLIPSE_F32", "REGULAR_POLYGON", "REGULAR_POLYGON_F32", "TRAPEZOID", "TRAPEZOID_F32", "TORSION_CIRCLE_U", "TORSION_HOLLOW_CIRCLE_U", "TORSION_ELLIPSE_U", "TORSION_EQUILATERAL_TRIANGLE_U", "TORSION_RECTANGLE_U", "SHIFT_U", "ROTATE_U", "RECTANGLE", "RECTANGLE_F32", "CIRCLE", "CIRCLE_F32", "ELLIPSE", "ELLIPSE_F32", "HOLLOW_CIRCLE", "HOLLOW_CIRCLE_F32", "CHANNEL", "CHANNEL_F32", "I_SHAPE_SYMMETRIC", "I_SHAPE_SYMMETRIC_F32", "Z_SHAPE", "Z_SHAPE_F32", "ANGLE", "ANGLE_F32", "TRIANGLE", "TRIANGLE_F32"};
static const char *const types[] = {"QB$", "QBB$", "QBB$", "QB$", "QBB$", "QBQ$", "QQ$", "QQBBB$", "QQB$", "QQ$", "QQ$", "QQ$", "QQQ$", "QQQ$", "QQQ$", "QQQB$", "QQQB$", "QBBBB$", "QBBBBB$", "QBB$", "QBB$", "QBBB$", "QBBBBBB$", "QB$", "QBBBB$", "QB$", "QBB$", "QBB$", "QB$", "QBB$", "QBQ$", "QQ$", "QQBBB$", "QQB$", "QQ$", "QQ$", "QBB$", "QBB$", "QBBB$", "QBBBBBB$", "QB$", "QBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBB$", "QBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBB$", "QBB$", "QQ$", "QQ$", "QBBBB$", "QBBBB$", "QBB$", "QBB$", "QBBB$", "QBBB$", "QBB$", "QBBBB$", "QBBBB$", "QBB$", "QBBBB$", "QQBBBQBBB$", "QQBQB$", "QBB$", "QBB$", "QB$", "QB$", "QBB$", "QBB$", "QBB$", "QBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBB$", "QBBB$"};
static const char *const symbols[] = {"xll_torsion_circle", "xll_torsion_hollow_circle", "xll_torsion_ellipse", "xll_torsion_equilateral_triangle", "xll_torsion_rectangle", "xll_torsion_thin_wall_closed", "xll_torsion_thin_wall_open_approx", "xll_shift", "xll_rotate", "xll_principal", "xll_polygon_plastic", "xll_polygon", "xll_fem_torsion_constant", "xll_fem_warping_constant", "xll_fem_shear_centre", "xll_fem_shear_areas_pilkey", "xll_fem_shear_areas_cowper", "xll_hollow_rectangle_rounded", "xll_i_shape_symmetric_filleted", "xll_circular_sector", "xll_circular_segment", "xll_hollow_rectangle", "xll_i_shape", "xll_semicircle", "xll_tee", "xll_torsion_circle_f32", "xll_torsion_hollow_circle_f32", "xll_torsion_ellipse_f32", "xll_torsion_equilateral_triangle_f32", "xll_torsion_rectangle_f32", "xll_torsion_thin_wall_closed_f32", "xll_torsion_thin_wall_open_approx_f32", "xll_shift_f32", "xll_rotate_f32", "xll_principal_f32", "xll_polygon_plastic_f32", "xll_circular_sector_f32", "xll_circular_segment_f32", "xll_hollow_rectangle_f32", "xll_i_shape_f32", "xll_semicircle_f32", "xll_tee_f32", "xll_channel_filleted", "xll_channel_filleted_f32", "xll_tee_filleted", "xll_tee_filleted_f32", "xll_angle_filleted", "xll_angle_filleted_f32", "xll_i_shape_symmetric_tapered", "xll_i_shape_symmetric_tapered_f32", "xll_channel_tapered", "xll_channel_tapered_f32", "xll_angle_equal", "xll_angle_equal_f32", "xll_composite", "xll_composite_f32", "xll_hollow_ellipse", "xll_hollow_ellipse_f32", "xll_regular_polygon", "xll_regular_polygon_f32", "xll_trapezoid", "xll_trapezoid_f32", "xll_torsion_circle_u", "xll_torsion_hollow_circle_u", "xll_torsion_ellipse_u", "xll_torsion_equilateral_triangle_u", "xll_torsion_rectangle_u", "xll_shift_u", "xll_rotate_u", "xll_rectangle", "xll_rectangle_f32", "xll_circle", "xll_circle_f32", "xll_ellipse", "xll_ellipse_f32", "xll_hollow_circle", "xll_hollow_circle_f32", "xll_channel", "xll_channel_f32", "xll_i_shape_symmetric", "xll_i_shape_symmetric_f32", "xll_z_shape", "xll_z_shape_f32", "xll_angle", "xll_angle_f32", "xll_triangle", "xll_triangle_f32"};
static void check(int ok)
{
    if (ok == 0) { ++failures; }
}
static int equal(const XLOPER12 *value, const char *text)
{
    const size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
static void check_shape_arguments(size_t row, const XLOPER12 *value)
{
    static const char *const arguments[] = {
        "radius,half_angle", "radius,half_angle", "width,height,thickness",
        "depth,top_width,top_thickness,bottom_width,bottom_thickness,web_thickness",
        "diameter", "depth,flange_width,flange_thickness,web_thickness"
    };
    if (row >= 42) { return; }
    if (row >= 36) { row -= 17; }
    if (row >= 19 && row < 25) { check(equal(value, arguments[row - 19])); }
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result)
{
    static XCHAR path[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName && count == 0 && result != NULL) {
        if (fail_name != 0) { return 32; }
        result->xltype = xltypeStr; result->val.str = path; return xlretSuccess;
    }
    if (function == xlFree && count == 1 && args != NULL) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && result != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count != 10 || args == NULL || result == NULL) { return 32; }
    if (fail_registration != 0) { return 32; }
    int matched = 0;
    for (size_t i = 0; i < sizeof symbols / sizeof symbols[0]; ++i) {
        char name[80];
        (void)snprintf(name, sizeof name, "SECTIONS.%s", names[i]);
        if (equal(args[3], name) == 0) { continue; }
        ++seen[i]; matched = 1;
        check(equal(args[0], "test.xll")); check(equal(args[1], symbols[i]));
        check(equal(args[2], types[i])); check(equal(args[6], "ricemath sections"));
        check_shape_arguments(i, args[4]);
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1.0);
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
    }
    check(matched); result->xltype = xltypeNum; result->val.num = 1.0; return xlretSuccess;
}
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 *(WINAPI *Unary)(double);
typedef XLOPER12 *(WINAPI *Binary)(double, double);
typedef XLOPER12 *(WINAPI *Info)(XLOPER12 *);
/* Fixture replay checks, mirrored in replay.c. */
typedef XLOPER12 *(WINAPI *Slice)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *Closed)(double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Shift)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *Rotate)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Triple)(double, double, double);
typedef XLOPER12 *(WINAPI *Quad)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Six)(double, double, double, double, double, double);
static XLOPER12 *invoke_shape(FARPROC proc, size_t row, const double *args, size_t count)
{
    static const size_t counts[] = {2, 2, 3, 6, 1, 4};
    if (count != counts[row - 19]) { return NULL; }
    switch (row) {
    case 19: case 20: return ((Binary)(void (*)(void))proc)(args[0], args[1]);
    case 21: return ((Triple)(void (*)(void))proc)(args[0], args[1], args[2]);
    case 22: return ((Six)(void (*)(void))proc)(args[0], args[1], args[2], args[3], args[4], args[5]);
    case 23: return ((Unary)(void (*)(void))proc)(args[0]);
    case 24: return ((Quad)(void (*)(void))proc)(args[0], args[1], args[2], args[3]);
    default: return NULL;
    }
}
static size_t base_row(size_t row)
{
    if (row >= 36) { return row - 17; }
    return row >= 25 ? row - 25 : row;
}
static XLOPER12 *invoke(HMODULE module, size_t row, const double *args, size_t count)
{
    FARPROC proc = GetProcAddress(module, symbols[row]);
    row = base_row(row);
    XLOPER12 cells[512] = {0};
    const size_t offset = row == 5 ? 1u : 0u;
    if (proc == NULL || count < offset || count - offset > 512) { return NULL; }
    if (row >= 19) { return invoke_shape(proc, row, args, count); }
    for (size_t i = offset; i < count; ++i) { cells[i - offset].xltype = xltypeNum; cells[i - offset].val.num = args[i]; }
    XLOPER12 range = {.xltype = xltypeMulti};
    range.val.array.lparray = cells;
    range.val.array.columns = row >= 7 && row <= 9 ? 3 : 2;
    range.val.array.rows = (int32_t)((count - offset) / (size_t)range.val.array.columns);
    switch (row) {
    case 0: case 3: return count == 1 ? ((Unary)(void (*)(void))proc)(args[0]) : NULL;
    case 1: case 2: case 4: return count == 2 ? ((Binary)(void (*)(void))proc)(args[0], args[1]) : NULL;
    default: break;
    }
    if (row == 5) { return ((Closed)(void (*)(void))proc)(args[0], &range); }
    if (row == 7) { range.val.array.rows = 1; return count == 6 ? ((Shift)(void (*)(void))proc)(&range, args[3], args[4], args[5]) : NULL; }
    if (row == 8) { range.val.array.rows = 1; return count == 4 ? ((Rotate)(void (*)(void))proc)(&range, args[3]) : NULL; }
    return ((Slice)(void (*)(void))proc)(&range);
}
static int decode(char *text, double *values, size_t *count)
{
    *count = 0;
    if (strcmp(text, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        if (*count == 512 || strlen(part) != 16 || strspn(part, "0123456789abcdef") != 16) { return 0; }
        const uint64_t bits = strtoull(part, NULL, 16);
        (void)memcpy(&values[*count], &bits, sizeof bits); ++*count;
    }
    return *count != 0;
}
static int matches(const XLOPER12 *value, int status, const double *expected, size_t count)
{
    if (value == NULL) { return 0; }
    if (status != 0) { return value->xltype == xltypeErr && value->val.err == (status >= 1 && status <= 4 ? xlerrNum : xlerrValue); }
    if (count != 1) {
        if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)count || value->val.array.lparray == NULL) { return 0; }
        value = value->val.array.lparray;
    }
    for (size_t i = 0; i < count; ++i) {
        uint64_t actual = 0;
        uint64_t wanted = 0;
        (void)memcpy(&actual, &value[i].val.num, sizeof actual);
        (void)memcpy(&wanted, &expected[i], sizeof wanted);
        if (value[i].xltype != xltypeNum || actual != wanted) { return 0; }
    }
    return count != 0;
}
static unsigned shape_success[6];
static unsigned shape_error[6];
static unsigned check_shape_row(HMODULE module, size_t row, const double *args, size_t count,
                                int status, const double *expected, size_t outputs)
{
    rm_sections_section section = {0};
    int32_t code = RM_SECTIONS_UNKNOWN_ERROR;
    switch (row) {
    case 19: if (count == 2) { code = rm_sections_circular_sector(args[0], args[1], &section, NULL); } break;
    case 20: if (count == 2) { code = rm_sections_circular_segment(args[0], args[1], &section, NULL); } break;
    case 21: if (count == 3) { code = rm_sections_hollow_rectangle(args[0], args[1], args[2], &section, NULL); } break;
    case 22: if (count == 6) { code = rm_sections_i_shape(args[0], args[1], args[2], args[3], args[4], args[5], &section, NULL); } break;
    case 23: if (count == 1) { code = rm_sections_semicircle(args[0], &section, NULL); } break;
    case 24: if (count == 4) { code = rm_sections_tee(args[0], args[1], args[2], args[3], &section, NULL); } break;
    default: return 1;
    }
    if (rm_sections_error_kind(code) != status) { return 1; }
    if (status != 0) { ++shape_error[row - 19]; return 0; }
    double data[24];
    (void)memcpy(data, &section, sizeof data);
    ++shape_success[row - 19];
    uint64_t actual_bits[24];
    uint64_t expected_bits[24];
    (void)memcpy(actual_bits, data, sizeof actual_bits);
    (void)memcpy(expected_bits, expected, sizeof expected_bits);
    if (outputs != 24 || memcmp(actual_bits, expected_bits, sizeof actual_bits) != 0) { return 1; }
    return matches(invoke(module, row, args, count), 0, data, 24) == 0 ? 1u : 0u;
}
/* Given worksheet doubles, when the f32 UDF runs, then every cell equals
 * the direct f32 C API result widened to double, including NaN payloads. */
static unsigned f32_success[17];
static unsigned f32_error[17];
static unsigned check_f32_row(HMODULE module, size_t row, const double *args, size_t count)
{
    float a[512] = {0};
    for (size_t i = 0; i < count; ++i) { a[i] = (float)args[i]; }
    float data[24] = {0};
    size_t outputs = 1;
    int32_t code = RM_SECTIONS_UNKNOWN_ERROR;
    rm_sections_section_f32 section = {0};
    rm_sections_moments_f32 moments = {0};
    struct rm_sections_principal_f32 principal = {0};
    rm_sections_plastic_f32 plastic = {0};
    switch (row) {
    case 25: code = rm_sections_torsion_circle_f32(a[0], data, NULL); break;
    case 26: code = rm_sections_torsion_hollow_circle_f32(a[0], a[1], data, NULL); break;
    case 27: code = rm_sections_torsion_ellipse_f32(a[0], a[1], data, NULL); break;
    case 28: code = rm_sections_torsion_equilateral_triangle_f32(a[0], data, NULL); break;
    case 29: code = rm_sections_torsion_rectangle_f32(a[0], a[1], data, NULL); break;
    case 30: code = rm_sections_torsion_thin_wall_closed_f32(a[0], a + 1, (count - 1) / 2, data, NULL); break;
    case 31: code = rm_sections_torsion_thin_wall_open_approx_f32(a, count / 2, data, NULL); break;
    case 32: code = rm_sections_shift_f32(a[0], a[1], a[2], a[3], a[4], a[5], &moments, NULL); outputs = 3; memcpy(data, &moments, sizeof moments); break;
    case 33: code = rm_sections_rotate_f32(a[0], a[1], a[2], a[3], &moments, NULL); outputs = 3; memcpy(data, &moments, sizeof moments); break;
    case 34: code = rm_sections_principal_f32(a[0], a[1], a[2], &principal, NULL); outputs = 3; memcpy(data, &principal, sizeof principal); break;
    case 35: code = rm_sections_polygon_plastic_f32(a, count / 2, &plastic, NULL); outputs = 4; memcpy(data, &plastic, sizeof plastic); break;
    case 36: code = rm_sections_circular_sector_f32(a[0], a[1], &section, NULL); break;
    case 37: code = rm_sections_circular_segment_f32(a[0], a[1], &section, NULL); break;
    case 38: code = rm_sections_hollow_rectangle_f32(a[0], a[1], a[2], &section, NULL); break;
    case 39: code = rm_sections_i_shape_f32(a[0], a[1], a[2], a[3], a[4], a[5], &section, NULL); break;
    case 40: code = rm_sections_semicircle_f32(a[0], &section, NULL); break;
    case 41: code = rm_sections_tee_f32(a[0], a[1], a[2], a[3], &section, NULL); break;
    default: return 1;
    }
    if (row >= 36) { outputs = 24; memcpy(data, &section, sizeof section); }
    double expected[24] = {0};
    for (size_t i = 0; i < outputs; ++i) { expected[i] = (double)data[i]; }
    const int32_t status = rm_sections_error_kind(code);
    if (status == 0) { ++f32_success[row - 25]; }
    else { ++f32_error[row - 25]; }
    return matches(invoke(module, row, args, count), status, expected, outputs) == 0 ? 1u : 0u;
}
/* Given non-f32-exact inputs and bad inputs, when each export runs, then
 * conversion and the existing #NUM! / #VALUE! mappings are preserved. */
static void check_f32(HMODULE module)
{
    double inputs[17][8] = {
        {4}, {4, 0.2}, {4, 3}, {4}, {4, 3}, {12, 4, 0.2, 3, 0.2},
        {4, 0.2, 3, 0.2}, {72, 32, 4, 24, 2, 3}, {72, 32, 4, 0.2},
        {72, 32, 4}, {0, 0, 4, 0, 4, 6, 0, 6}, {4, 0.7}, {4, 0.7},
        {8, 10, 0.2}, {10, 8, 1, 6, 1, 0.5}, {4}, {10, 8, 1, 0.5}
    };
    const size_t counts[] = {1, 2, 2, 1, 2, 5, 4, 6, 4, 3, 8, 2, 2, 3, 6, 1, 4};
    for (size_t i = 0; i < 17; ++i) {
        for (size_t j = 0; j < counts[i]; ++j) { inputs[i][j] += 0.00000017; }
        check(check_f32_row(module, i + 25, inputs[i], counts[i]) == 0);
        check(f32_success[i] != 0);
        inputs[i][0] = -1;
        if (i == 6) { inputs[i][1] = -1; }
        if (i >= 7 && i <= 9) { continue; }
        check(check_f32_row(module, i + 25, inputs[i], i == 10 ? 2 : counts[i]) == 0);
        check(f32_error[i] != 0);
    }
    /* Narrowing can turn a valid double dimension into zero, infinity, or
     * a wall exactly half the depth; each must retain the f32 core error. */
    const double underflow[] = {0x1p-150};
    const double overflow[] = {0x1p128};
    const double touching_wall[] = {4, 4, 2 - 0x1p-25};
    check(check_f32_row(module, 25, underflow, 1) == 0);
    check(check_f32_row(module, 25, overflow, 1) == 0);
    check(check_f32_row(module, 38, touching_wall, 3) == 0);
    for (size_t row = 30; row <= 35; ++row) {
        FARPROC proc = GetProcAddress(module, symbols[row]);
        if (proc == NULL) { check(0); continue; }
        XLOPER12 bad = {.xltype = xltypeBool};
        const XLOPER12 *got = NULL;
        if (row == 30) { got = ((Closed)(void (*)(void))proc)(12, &bad); }
        else if (row == 32) { got = ((Shift)(void (*)(void))proc)(&bad, 24, 2, 3); }
        else if (row == 33) { got = ((Rotate)(void (*)(void))proc)(&bad, 0.2); }
        else { got = ((Slice)(void (*)(void))proc)(&bad); }
        check(matches(got, 7, NULL, 0));
    }
}
/* Given a fixture row of one of the five constructors (angle_equal, composite, hollow_ellipse,
 * regular_polygon, trapezoid), when its UDF runs, then the result equals the fixture result.
 * Returns 2 when the name is not one of the five, else 0 for a match and 1 for a difference. */
#define FIVE_COUNT 14
static const char *const five_names[FIVE_COUNT] = {"angle_equal", "composite", "hollow_ellipse", "regular_polygon", "trapezoid",
    "rectangle", "circle", "ellipse", "hollow_circle", "channel", "i_shape_symmetric", "z_shape", "angle", "triangle"};
static unsigned five_success[FIVE_COUNT];
static unsigned five_error[FIVE_COUNT];
static const XLOPER12 *invoke_five(FARPROC proc, size_t which, const double *args, size_t count)
{
    if (which == 1) {
        if (count % 11 != 0) { return NULL; }
        XLOPER12 cells[512] = {0};
        for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = args[i]; }
        XLOPER12 range = {.xltype = xltypeMulti};
        range.val.array.lparray = cells;
        range.val.array.columns = 11;
        range.val.array.rows = (int32_t)(count / 11);
        return ((Slice)(void (*)(void))proc)(&range);
    }
    if (which >= 5 && count == 1) { return ((Unary)(void (*)(void))proc)(args[0]); }
    switch (which) {
    case 0: case 3: return count == 2 ? ((Binary)(void (*)(void))proc)(args[0], args[1]) : NULL;
    case 4: return count == 3 ? ((Triple)(void (*)(void))proc)(args[0], args[1], args[2]) : NULL;
    case 2: return count == 4 ? ((Quad)(void (*)(void))proc)(args[0], args[1], args[2], args[3]) : NULL;
    case 5: case 7: case 8: return count == 2 ? ((Binary)(void (*)(void))proc)(args[0], args[1]) : NULL;
    case 12: case 13: return count == 3 ? ((Triple)(void (*)(void))proc)(args[0], args[1], args[2]) : NULL;
    case 9: case 10: case 11: return count == 4 ? ((Quad)(void (*)(void))proc)(args[0], args[1], args[2], args[3]) : NULL;
    default: return NULL;
    }
}
static unsigned replay_five(HMODULE module, char **fields, unsigned *replayed)
{
    size_t which = 0;
    for (; which < FIVE_COUNT; ++which) { if (strcmp(fields[2], five_names[which]) == 0) { break; } }
    if (which == FIVE_COUNT) { return 2; }
    char symbol[64];
    (void)snprintf(symbol, sizeof symbol, "xll_%s%s", five_names[which], strcmp(fields[1], "f32") == 0 ? "_f32" : "");
    FARPROC proc = GetProcAddress(module, symbol);
    double args[512] = {0};
    double expected[512] = {0};
    size_t count = 0;
    size_t outputs = 0;
    ++*replayed;
    if (strlen(fields[5]) != 1 || fields[5][0] < '0' || fields[5][0] > '7') { return 1; }
    if (proc == NULL || decode(fields[4], args, &count) == 0 || decode(fields[6], expected, &outputs) == 0) { return 1; }
    const int status = fields[5][0] - '0';
    const XLOPER12 *got = invoke_five(proc, which, args, count);
    if (got == NULL) { return 1; }
    if (status == 0) { ++five_success[which]; } else { ++five_error[which]; }
    return matches(got, status, expected, outputs) == 0 ? 1u : 0u;
}
static unsigned replay_row(HMODULE module, char **fields, unsigned *replayed, unsigned *skipped)
{
    size_t row = 0;
    const unsigned five = replay_five(module, fields, replayed);
    if (five != 2) { return five; }
    for (; row < 25; ++row) { if (strcmp(fields[2], symbols[row] + 4) == 0) { break; } }
    if (row == 25) { ++*skipped; return 0; }
    if (strcmp(fields[1], "f32") == 0) {
        if (row >= 11 && row < 19) { ++*skipped; return 0; }
        row += row < 11 ? 25 : 17;
    }
    double args[512] = {0};
    double expected[512] = {0};
    size_t count = 0;
    size_t outputs = 0;
    ++*replayed;
    if (strlen(fields[5]) != 1 || fields[5][0] < '0' || fields[5][0] > '7') { return 1; }
    if (decode(fields[4], args, &count) == 0 || decode(fields[6], expected, &outputs) == 0) { return 1; }
    const unsigned failed = matches(invoke(module, row, args, count), (int)(fields[5][0] - '0'), expected, outputs) == 0 ? 1u : 0u;
    return failed + (row >= 25 ? check_f32_row(module, row, args, count) : 0u) + (row >= 19 && row < 25 ? check_shape_row(module, row, args, count, (int)(fields[5][0] - '0'), expected, outputs) : 0u);
}
static int split_row(char *line, char **fields)
{
    char *context = NULL;
    size_t columns = 0;
    char *part = strtok_s(line, "\t\r\n", &context);
    while (part != NULL && columns < 8) { fields[columns++] = part; part = strtok_s(NULL, "\t\r\n", &context); }
    return columns == 8 && part == NULL && strcmp(fields[0], "R") == 0;
}
static void report_difference(char **fields, unsigned failed, unsigned differences)
{
    if (failed != 0 && differences < 10) { (void)printf("XLL difference: %s %s\n", fields[2], fields[3]); }
}
static unsigned report_f32_coverage(void)
{
    unsigned differences = 0;
    for (size_t i = 0; i < 17; ++i) {
        if (f32_success[i] == 0) { ++differences; }
        (void)printf("XLL f32 %s: %u exact rows, %u invalid rows\n", names[i + 25], f32_success[i], f32_error[i]);
    }
    return differences;
}
static unsigned report_five_coverage(void)
{
    unsigned differences = 0;
    for (size_t i = 0; i < FIVE_COUNT; ++i) {
        if (five_success[i] == 0 || five_error[i] == 0) { ++differences; }
        (void)printf("XLL five %s: %u exact rows, %u invalid rows\n", five_names[i], five_success[i], five_error[i]);
    }
    return differences;
}
static unsigned replay(HMODULE module, const char *path)
{
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)printf("XLL replay: missing results file %s\n", path); return 1; }
    char line[32768];
    unsigned rows = 0;
    unsigned replayed = 0;
    unsigned skipped = 0;
    unsigned differences = 0;
    unsigned end = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { differences += end != 0 ? 1u : 0u; end = (unsigned)strtoul(line + 4, NULL, 10); continue; }
        char *fields[8] = {0};
        if (split_row(line, fields) == 0 || end != 0) { ++differences; continue; }
        ++rows;
        if (strcmp(fields[1], "f32") != 0 && strcmp(fields[1], "f64") != 0) { ++differences; continue; }
        const unsigned failed = replay_row(module, fields, &replayed, &skipped);
        report_difference(fields, failed, differences);
        differences += failed;
    }
    if (ferror(file) != 0 || end != rows || replayed == 0) { ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < 6; ++i) {
        if (shape_success[i] == 0 || shape_error[i] == 0) { ++differences; }
        (void)printf("XLL shape %s: %u exact 24-cell rows, %u invalid rows\n", names[i + 19], shape_success[i], shape_error[i]);
    }
    differences += report_f32_coverage();
    differences += report_five_coverage();
    (void)printf("XLL replay: %u f64/f32 rows, %u unregistered rows, %u total rows; differences=%u\n", replayed, skipped, rows, differences);
    return differences;
}
/* Included by harness.c: check the user document against exported UDFs. */
static int docs_example(HMODULE module, char lines[4][256])
{
    const double circle[] = {4};
    const double moments[] = {72, 32, 4, 24, 2, 3};
    const double vertices[] = {0, 0, 4, 0, 4, 6, 0, 6};
    const double invalid[] = {-1};
    const XLOPER12 *value = invoke(module, 0, circle, 1);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[0], 256, "SECTIONS.TORSION_CIRCLE(4) = %.12g", value->val.num);
    value = invoke(module, 7, moments, 6);
    if (value == NULL || value->xltype != xltypeMulti || value->val.array.rows != 1 ||
        value->val.array.columns != 3 || value->val.array.lparray == NULL) { return 0; }
    const XLOPER12 *cells = value->val.array.lparray;
    for (size_t i = 0; i < 3; ++i) { if (cells[i].xltype != xltypeNum) { return 0; } }
    (void)snprintf(lines[1], 256, "SECTIONS.SHIFT({72,32,4},24,2,3) = %.12g, %.12g, %.12g",
                   cells[0].val.num, cells[1].val.num, cells[2].val.num);
    value = invoke(module, 10, vertices, 8);
    if (value == NULL || value->xltype != xltypeMulti || value->val.array.rows != 1 ||
        value->val.array.columns != 4 || value->val.array.lparray == NULL) { return 0; }
    cells = value->val.array.lparray;
    for (size_t i = 0; i < 4; ++i) { if (cells[i].xltype != xltypeNum) { return 0; } }
    (void)snprintf(lines[2], 256, "SECTIONS.POLYGON_PLASTIC({0,0;4,0;4,6;0,6}) = %.12g, %.12g, %.12g, %.12g",
                   cells[0].val.num, cells[1].val.num, cells[2].val.num, cells[3].val.num);
    value = invoke(module, 0, invalid, 1);
    if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], 256, "SECTIONS.TORSION_CIRCLE(-1) = #NUM!");
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    return 1;
}
static int docs_line(FILE *file, char *line, size_t capacity)
{
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    const size_t end = strcspn(line, "\r\n");
    if (end < capacity) { line[end] = '\0'; }
    return 1;
}
static int docs_compare(FILE *file, const char *const lines[4], size_t *line_number)
{
    char line[1024] = "";
    for (size_t i = 0; i < 6; ++i) {
        const char *expected = "```text";
        if (i == 5) { expected = "```"; }
        else if (i != 0) { expected = lines[i - 1]; }
        const int present = docs_line(file, line, sizeof line);
        ++*line_number;
        if (present == 0 || strcmp(line, expected) != 0) {
            (void)printf("docs/excel-xll.md:%llu: first differing line\n  document: %s\n  harness:  %s\n",
                         (unsigned long long)*line_number, present != 0 ? line : "<end of file>", expected);
            return 0;
        }
    }
    return 1;
}
static unsigned docs_shape_row(const char *line)
{
    static const char *const shape_rows[] = {
        "| `SECTIONS.CIRCULAR_SECTOR` | radius (L), half_angle (rad) | `rm_sections_circular_sector` |",
        "| `SECTIONS.CIRCULAR_SEGMENT` | radius (L), half_angle (rad) | `rm_sections_circular_segment` |",
        "| `SECTIONS.HOLLOW_RECTANGLE` | width, height, thickness (L) | `rm_sections_hollow_rectangle` |",
        "| `SECTIONS.I_SHAPE` | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness (L) | `rm_sections_i_shape` |",
        "| `SECTIONS.SEMICIRCLE` | diameter (L) | `rm_sections_semicircle` |",
        "| `SECTIONS.TEE` | depth, flange_width, flange_thickness, web_thickness (L) | `rm_sections_tee` |"
    };
    for (size_t i = 0; i < sizeof shape_rows / sizeof shape_rows[0]; ++i) {
        char prefix[80];
        (void)snprintf(prefix, sizeof prefix, "| `SECTIONS.%s` |", names[i + 19]);
        if (strstr(line, prefix) != NULL && strcmp(line, shape_rows[i]) != 0) {
            (void)printf("XLL document: incorrect inputs or units for %s\n", prefix);
            return 1;
        }
    }
    return 0;
}
static unsigned check_docs(HMODULE module)
{
    static const char *const ids[] = {
#define UDF(name, id, shape, help) "| `SECTIONS." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    unsigned found[sizeof ids / sizeof ids[0]] = {0};
    char lines[4][256] = {{0}};
    if (docs_example(module, lines) == 0) { (void)puts("XLL document example: invalid exported result"); return 1; }
    const char *const expected_lines[] = {lines[0], lines[1], lines[2], lines[3]};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("XLL document missing: docs/excel-xll.md"); return 1; }
    char line[1024];
    size_t line_number = 0;
    unsigned markers = 0;
    unsigned errors = 0;
    while (docs_line(file, line, sizeof line) != 0) {
        ++line_number;
        for (size_t i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
            if (strstr(line, ids[i]) != NULL) { ++found[i]; }
        }
        errors |= docs_shape_row(line);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers;
            if (docs_compare(file, expected_lines, &line_number) == 0) { errors = 1; break; }
        }
    }
    if (ferror(file) != 0) { errors = 1; }
    (void)fclose(file);
    if (markers != 1) { (void)puts("XLL document must contain exactly one example marker"); errors = 1; }
    for (size_t i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
        if (found[i] != 1) { (void)printf("XLL document: expected one function table row for %s\n", ids[i]); errors = 1; }
    }
    return errors;
}
static void check_udf(HMODULE module, size_t i)
{
    check(seen[i] == 1);
    FARPROC proc = GetProcAddress(module, symbols[i]);
    if (proc == NULL) { check(0); return; }
    double expected = 0.0;
    int32_t status = 0;
    const XLOPER12 *value = NULL;
    if (i == 0) { status = rm_sections_torsion_circle(4.0, &expected, NULL); }
    if (i == 1) { status = rm_sections_torsion_hollow_circle(4.0, 0.5, &expected, NULL); }
    if (i == 2) { status = rm_sections_torsion_ellipse(4.0, 0.5, &expected, NULL); }
    if (i == 3) { status = rm_sections_torsion_equilateral_triangle(4.0, &expected, NULL); }
    check(status == 0);
    if (i == 0 || i == 3) { value = ((Unary)(void (*)(void))proc)(4.0); }
    else { value = ((Binary)(void (*)(void))proc)(4.0, 0.5); }
    uint64_t expected_bits = 0;
    uint64_t actual_bits = 0;
    (void)memcpy(&expected_bits, &expected, sizeof expected_bits);
    if (value != NULL) { (void)memcpy(&actual_bits, &value->val.num, sizeof actual_bits); }
    check(value != NULL && value->xltype == xltypeNum && actual_bits == expected_bits);
    if (i == 0 || i == 3) { value = ((Unary)(void (*)(void))proc)(-1.0); }
    else { value = ((Binary)(void (*)(void))proc)(4.0, -1.0); }
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
}
/* Given one invalid input for each of the five new UDFs, when it is called, then the result is #NUM!. */
static int is_num_error(const XLOPER12 *value)
{
    return value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum;
}
static void check_five_invalid(HMODULE module)
{
    static const char *const symbols_five[] = {"xll_angle_equal", "xll_angle_equal_f32", "xll_hollow_ellipse", "xll_hollow_ellipse_f32",
                                               "xll_trapezoid", "xll_trapezoid_f32", "xll_regular_polygon", "xll_regular_polygon_f32"};
    FARPROC procs[8];
    for (size_t i = 0; i < 8; ++i) { procs[i] = GetProcAddress(module, symbols_five[i]); check(procs[i] != NULL); }
    for (size_t i = 0; i < 8; ++i) { if (procs[i] == NULL) { return; } }
    check(is_num_error(((Binary)(void (*)(void))procs[0])(-1.0, 1.0)));
    check(is_num_error(((Binary)(void (*)(void))procs[1])(-1.0, 1.0)));
    check(is_num_error(((Quad)(void (*)(void))procs[2])(1.0, 1.0, 2.0, 2.0)));
    check(is_num_error(((Quad)(void (*)(void))procs[3])(1.0, 1.0, 2.0, 2.0)));
    check(is_num_error(((Triple)(void (*)(void))procs[4])(0.0, 0.0, 1.0)));
    check(is_num_error(((Triple)(void (*)(void))procs[5])(0.0, 0.0, 1.0)));
    check(is_num_error(((Binary)(void (*)(void))procs[6])(2.5, 1.0)));
    check(is_num_error(((Binary)(void (*)(void))procs[7])(2.5, 1.0)));
    check(is_num_error(((Binary)(void (*)(void))procs[6])(2.0, 1.0)));
    for (size_t f = 0; f < 2; ++f) {
        FARPROC proc = GetProcAddress(module, f == 0 ? "xll_composite" : "xll_composite_f32");
        XLOPER12 cells[11] = {0};
        for (size_t i = 0; i < 11; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = 1.0; }
        cells[0].val.num = -1.0;
        XLOPER12 range = {.xltype = xltypeMulti};
        range.val.array.lparray = cells; range.val.array.columns = 11; range.val.array.rows = 1;
        check(proc != NULL && is_num_error(((Slice)(void (*)(void))proc)(&range)));
    }
}
static void check_added(HMODULE module)
{
    const double pairs[] = {4, 0.2, 3, 0.2};
    const double vertices[] = {0, 0, 4, 0, 4, 6, 0, 6};
    const double moments[] = {72, 32, 4, 24, 2, 3};
    double expected[24] = {0};
    rm_sections_moments shifted = {0};
    rm_sections_moments rotated = {0};
    struct rm_sections_principal principal = {0};
    rm_sections_plastic plastic = {0};
    rm_sections_section polygon = {0};
    check(rm_sections_torsion_rectangle(4, 0.5, expected, NULL) == 0);
    const double rectangle[] = {4, 0.5};
    check(matches(invoke(module, 4, rectangle, 2), 0, expected, 1));
    const double closed[] = {12, 4, 0.2, 3, 0.2};
    check(rm_sections_torsion_thin_wall_closed(12, pairs, 2, expected, NULL) == 0);
    check(matches(invoke(module, 5, closed, 5), 0, expected, 1));
    check(rm_sections_torsion_thin_wall_open_approx(pairs, 2, expected, NULL) == 0);
    check(matches(invoke(module, 6, pairs, 4), 0, expected, 1));
    check(rm_sections_shift(72, 32, 4, 24, 2, 3, &shifted, NULL) == 0);
    (void)memcpy(expected, &shifted, sizeof shifted);
    check(matches(invoke(module, 7, moments, 6), 0, expected, 3));
    check(rm_sections_rotate(72, 32, 4, 24, &rotated, NULL) == 0);
    (void)memcpy(expected, &rotated, sizeof rotated);
    check(matches(invoke(module, 8, moments, 4), 0, expected, 3));
    check(rm_sections_principal(72, 32, 4, &principal, NULL) == 0);
    (void)memcpy(expected, &principal, sizeof principal);
    check(matches(invoke(module, 9, moments, 3), 0, expected, 3));
    check(rm_sections_polygon_plastic(vertices, 4, &plastic, NULL) == 0);
    (void)memcpy(expected, &plastic, sizeof plastic);
    check(matches(invoke(module, 10, vertices, 8), 0, expected, 4));
    check(rm_sections_polygon(vertices, 4, &polygon, NULL) == 0);
    (void)memcpy(expected, &polygon, sizeof polygon);
    check(matches(invoke(module, 11, vertices, 8), 0, expected, 24));
    const double invalid[] = {-1, -1, NAN, -1, NAN, NAN};
    for (size_t i = 4; i < 12; ++i) {
        if (i >= 7 && i <= 9) { continue; }
        const size_t counts[] = {2, 5, 2, 6, 4, 3, 2, 2};
        const size_t count = counts[i - 4];
        check(matches(invoke(module, i, invalid, count), 1, expected, 0));
    }
    FARPROC proc = GetProcAddress(module, "xll_polygon");
    if (proc == NULL) { check(0); return; }
    Slice fn = (Slice)(void (*)(void))proc;
    XLOPER12 cell = {.xltype = xltypeBool};
    XLOPER12 range = {.xltype = xltypeMulti};
    range.val.array.lparray = &cell; range.val.array.rows = 1; range.val.array.columns = 1;
    check(matches(fn(NULL), 7, expected, 0));
    check(matches(fn(&range), 7, expected, 0));
    range.val.array.columns = 2; range.val.array.rows = 0;
    check(matches(fn(&range), 2, expected, 0));
    range.val.array.rows = 1; range.val.array.columns = 2;
    XLOPER12 cells[2] = {{.xltype = xltypeBool}, {.xltype = xltypeNum}};
    range.val.array.lparray = cells;
    check(matches(fn(&range), 7, expected, 0));
}
static void check_large_slice(HMODULE module)
{
    double pairs[600];
    XLOPER12 cells[600] = {0};
    for (size_t i = 0; i < 600; ++i) { pairs[i] = i % 2 == 0 ? 1.0 : 0.1; cells[i].xltype = xltypeNum; cells[i].val.num = pairs[i]; }
    XLOPER12 range = {.xltype = xltypeMulti};
    range.val.array.lparray = cells; range.val.array.rows = 300; range.val.array.columns = 2;
    FARPROC proc = GetProcAddress(module, "xll_torsion_thin_wall_open_approx");
    if (proc == NULL) { check(0); return; }
    double expected = 0;
    check(rm_sections_torsion_thin_wall_open_approx(pairs, 300, &expected, NULL) == 0);
    check(matches(((Slice)(void (*)(void))proc)(&range), 0, &expected, 1));
}
typedef XLOPER12 *(WINAPI *MeshUdf)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *ShearUdf)(XLOPER12 *, XLOPER12 *, double);
/* One square of two triangles: the UDFs against the C functions. */
static void check_fem(HMODULE module)
{
    const double nodes[] = {0, 0, 1, 0, 1, 1, 0, 1};
    const size_t triangles[] = {0, 1, 2, 0, 2, 3};
    XLOPER12 cells[14] = {0};
    for (int i = 0; i < 14; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = i < 8 ? nodes[i] : (double)triangles[i - 8] + 1; }
    XLOPER12 xy = {.val.array = {.lparray = cells, .rows = 4, .columns = 2}, .xltype = xltypeMulti};
    XLOPER12 tri = {.val.array = {.lparray = cells + 8, .rows = 2, .columns = 3}, .xltype = xltypeMulti};
    double expected[5][4] = {{0}};
    rm_sections_shear_areas areas[2] = {{0}};
    check(rm_sections_fem_torsion_constant(nodes, 4, triangles, 2, expected[0], NULL) == 0);
    check(rm_sections_fem_warping_constant(nodes, 4, triangles, 2, expected[1], NULL) == 0);
    check(rm_sections_fem_shear_centre(nodes, 4, triangles, 2, expected[2], NULL) == 0);
    check(rm_sections_fem_shear_areas_pilkey(nodes, 4, triangles, 2, 0.3, &areas[0], NULL) == 0);
    check(rm_sections_fem_shear_areas_cowper(nodes, 4, triangles, 2, 0.3, &areas[1], NULL) == 0);
    for (int i = 0; i < 2; ++i) { (void)memcpy(expected[3 + i], &areas[i], sizeof areas[i]); }
    const size_t counts[] = {1, 1, 2, 4, 4};
    for (size_t i = 0; i < 5; ++i) {
        FARPROC proc = GetProcAddress(module, symbols[12 + i]);
        if (proc == NULL) { check(0); return; }
        for (int bad = 0; bad < 2; ++bad) {
            cells[8].val.num = bad != 0 ? 0.0 : 1.0; /* node row 0 is invalid */
            const XLOPER12 *got = i >= 3 ? ((ShearUdf)(void (*)(void))proc)(&xy, &tri, 0.3)
                                         : ((MeshUdf)(void (*)(void))proc)(&xy, &tri);
            if (bad == 0) { check(matches(got, 0, expected[i], counts[i])); }
            else { check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum); }
        }
    }
}
typedef XLOPER12 *(WINAPI *Five)(double, double, double, double, double);
typedef struct {
    size_t id;
    int single;
    double values[11];
} FormedReference;
static size_t formed_index(size_t file, const char *shape)
{
    if (file != 0) { return strcmp(shape, "i") == 0 ? 3u : 4u; }
    if (strcmp(shape, "channel") == 0) { return 0; }
    return strcmp(shape, "tee") == 0 ? 1u : 2u;
}
static int formed_parse(char *line, size_t file, FormedReference *row)
{
    const char *delimiters = "\t \r\n";
    const char *precision = strtok(line, delimiters);
    const char *shape = strtok(NULL, delimiters);
    const char *case_name = strtok(NULL, delimiters);
    if (precision == NULL || shape == NULL || case_name == NULL) { return 0; }
    row->id = formed_index(file, shape);
    row->single = strcmp(precision, "f32") == 0;
    for (size_t i = 0; i < 11; ++i) {
        const char *token = strtok(NULL, delimiters);
        if (token == NULL) { return 0; }
        char *end = NULL;
        row->values[i] = strtod(token, &end);
        if (*end != '\0' || !(row->values[i] <= DBL_MAX && row->values[i] >= -DBL_MAX)) { return 0; }
    }
    return strtok(NULL, delimiters) == NULL;
}
static XLOPER12 *formed_call(FARPROC proc, size_t id, const double *p, double last)
{
    if (id == 2) { return ((Quad)(void (*)(void))proc)(p[1], p[0], p[2], last); }
    return ((Five)(void (*)(void))proc)(p[0], p[1], p[2], p[3], last);
}
static void formed_compare(const XLOPER12 *out, const FormedReference *row)
{
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.lparray == NULL) { check(0); return; }
    const XLOPER12 *cells = out->val.array.lparray;
    const double *expected = row->values + 5;
    double epsilon = row->single != 0 ? 0x1p-23 : 0x1p-52;
    for (size_t i = 0; i < 6; ++i) {
        double scale = i == 5 ? expected[3] + expected[4] : fabs(expected[i]);
        check(cells[i].xltype == xltypeNum && fabs(cells[i].val.num - expected[i]) <= 128 * epsilon * scale);
    }
}
static unsigned formed_row(HMODULE module, char *line, size_t file)
{
    FormedReference row = {0};
    if (formed_parse(line, file, &row) == 0) { check(0); return 0; }
    size_t offset = row.single != 0 ? 1u : 0u;
    FARPROC proc = GetProcAddress(module, symbols[42 + 2 * row.id + offset]);
    if (proc == NULL) { check(0); return 0; }
    formed_compare(formed_call(proc, row.id, row.values, row.values[4]), &row);
    const XLOPER12 *out = formed_call(proc, row.id, row.values, -1);
    check(out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum);
    return 1;
}
static void formed_references(HMODULE module)
{
    unsigned rows = 0;
    const char *paths[] = {"tests/data/fillets.tsv", "tests/data/tapered.tsv"};
    for (size_t file = 0; file < 2; ++file) {
        FILE *input = fopen(paths[file], "r");
        if (input == NULL) { check(0); continue; }
        char line[2048];
        while (fgets(line, sizeof line, input) != NULL) {
            if (line[0] != '#') { rows += formed_row(module, line, file); }
        }
        check(fclose(input) == 0);
    }
    check(rows == 70);
}
/* Given tests/data/uncertain_reference.tsv, when each _U UDF runs with a 1% standard deviation on
 * every input, then the value has the bits of the plain UDF and std_dev agrees with the gradient. */
typedef XLOPER12 *(WINAPI *ShiftU)(XLOPER12 *, double, double, double, XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *RotateU)(XLOPER12 *, double, XLOPER12 *, double);
static const XLOPER12 *u_cells(XLOPER12 *out, size_t rows)
{
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.rows != (int32_t)rows ||
        out->val.array.columns != 3 || out->val.array.lparray == NULL) { return NULL; }
    return out->val.array.lparray;
}
static XLOPER12 *u_call(HMODULE module, const char *name, const double *x, const double *u, size_t count)
{
    char symbol[96];
    (void)snprintf(symbol, sizeof symbol, "xll_%s_u", name);
    FARPROC proc = GetProcAddress(module, symbol);
    if (proc == NULL) { return NULL; }
    XLOPER12 values[3] = {0};
    XLOPER12 devs[3] = {0};
    for (size_t i = 0; i < 3 && count >= 4; ++i) {
        values[i].xltype = xltypeNum; values[i].val.num = x[i];
        devs[i].xltype = xltypeNum; devs[i].val.num = u[i];
    }
    XLOPER12 range = {.xltype = xltypeMulti};
    XLOPER12 sd_range = {.xltype = xltypeMulti};
    range.val.array.lparray = values; range.val.array.rows = 1; range.val.array.columns = 3;
    sd_range.val.array.lparray = devs; sd_range.val.array.rows = 1; sd_range.val.array.columns = 3;
    if (strcmp(name, "shift") == 0) { return count == 6 ? ((ShiftU)(void (*)(void))proc)(&range, x[3], x[4], x[5], &sd_range, u[3], u[4], u[5]) : NULL; }
    if (strcmp(name, "rotate") == 0) { return count == 4 ? ((RotateU)(void (*)(void))proc)(&range, x[3], &sd_range, u[3]) : NULL; }
    if (count == 1) { return ((Binary)(void (*)(void))proc)(x[0], u[0]); }
    return count == 2 ? ((Quad)(void (*)(void))proc)(x[0], x[1], u[0], u[1]) : NULL;
}
static size_t u_plain_row(const char *name)
{
    static const char *const known[] = {"torsion_circle", "torsion_hollow_circle", "torsion_ellipse", "torsion_equilateral_triangle", "torsion_rectangle"};
    for (size_t i = 0; i < 5; ++i) { if (strcmp(name, known[i]) == 0) { return i; } }
    return strcmp(name, "shift") == 0 ? 7u : 8u;
}
/* Row of the output name in the result: "j" is the only row, "ixx" 0, "iyy" 1, "ixy" 2. */
static size_t u_output_row(const char *output)
{
    if (strcmp(output, "j") == 0 || (output[1] == 'x' && output[2] == 'x')) { return 0u; }
    return output[1] == 'y' ? 1u : 2u;
}
/* Check one result row: value equal bit for bit, standard deviation within 1e-9, empty note. */
static unsigned u_row_matches(const XLOPER12 *cells, double wanted, double sd)
{
    uint64_t actual_bits = 0;
    uint64_t wanted_bits = 0;
    (void)memcpy(&actual_bits, &cells[0].val.num, sizeof actual_bits);
    (void)memcpy(&wanted_bits, &wanted, sizeof wanted_bits);
    const int ok = cells[0].xltype == xltypeNum && actual_bits == wanted_bits && cells[1].xltype == xltypeNum &&
                   fabs(cells[1].val.num - sd) <= 1e-9 * fmax(1.0, sd) && cells[2].xltype == xltypeStr && cells[2].val.str[0] == 0;
    return ok ? 0u : 1u;
}
static unsigned u_reference_row(HMODULE module, char *line)
{
    char *context = NULL;
    const char *name = strtok_s(line, "\t\r\n", &context);
    const char *output = strtok_s(NULL, "\t\r\n", &context);
    char *inputs = strtok_s(NULL, "\t\r\n", &context);
    char *gradient = strtok_s(NULL, "\t\r\n", &context);
    double x[8] = {0};
    double g[8] = {0};
    double u[8] = {0};
    size_t count = 0;
    size_t gcount = 0;
    if (name == NULL || output == NULL || inputs == NULL || gradient == NULL) { return 1; }
    char *rest = NULL;
    for (const char *part = strtok_s(inputs, ",", &rest); part != NULL && count < 8; part = strtok_s(NULL, ",", &rest)) { x[count++] = strtod(part, NULL); }
    for (const char *part = strtok_s(gradient, ",", &rest); part != NULL && gcount < 8; part = strtok_s(NULL, ",", &rest)) { g[gcount++] = strtod(part, NULL); }
    double variance = 0.0;
    for (size_t i = 0; i < count; ++i) { u[i] = fabs(x[i]) * 0.01; variance += g[i] * u[i] * g[i] * u[i]; }
    const size_t row = u_output_row(output);
    const int moments = strcmp(name, "shift") == 0 || strcmp(name, "rotate") == 0;
    const size_t rows = row == 0 && strcmp(output, "j") == 0 ? 1u : 3u;
    const XLOPER12 *cells = u_cells(u_call(module, name, x, u, count), moments ? 3u : rows);
    if (cells == NULL) { return 1; }
    cells += row * 3;
    const XLOPER12 *plain = invoke(module, u_plain_row(name), x, count);
    if (plain == NULL) { return 1; }
    const double wanted = moments ? plain->val.array.lparray[row].val.num : plain->val.num;
    return u_row_matches(cells, wanted, sqrt(variance));
}
static unsigned check_uncertain(HMODULE module)
{
    unsigned bad = 0;
    unsigned rows = 0;
    FILE *input = fopen("tests/data/uncertain_reference.tsv", "r");
    if (input == NULL) { (void)puts("XLL uncertain: missing tests/data/uncertain_reference.tsv"); return 1; }
    char line[2048];
    while (fgets(line, sizeof line, input) != NULL) {
        if (line[0] == '#') { continue; }
        bad += u_reference_row(module, line); ++rows;
    }
    check(fclose(input) == 0);
    if (rows < 20) { ++bad; }
    /* A refused call is #NUM!; an empty standard deviation counts as 0; near_limit names the input. */
    const double x[1] = {10.0};
    const double negative[1] = {-1.0};
    const double zero[1] = {0.0};
    const double near_zero[2] = {0.1, 0.06};
    const double wide[1] = {0.06};
    const XLOPER12 *refused = u_call(module, "torsion_circle", x, negative, 1);
    if (refused == NULL || refused->xltype != xltypeErr || refused->val.err != xlerrNum) { ++bad; }
    const XLOPER12 *exact = u_cells(u_call(module, "torsion_circle", x, zero, 1), 1);
    if (exact == NULL || exact[1].xltype != xltypeNum || exact[1].val.num != 0.0) { ++bad; }
    const XLOPER12 *warned = u_cells(u_call(module, "torsion_circle", near_zero, wide, 1), 1);
    if (warned == NULL || warned[0].xltype != xltypeNum || warned[2].val.str[0] < 10 || warned[2].val.str[1] != 'n') { ++bad; }
    if (bad != 0) { (void)printf("XLL uncertain: %u failures\n", bad); }
    return bad;
}
int main(int argc, char **argv)
{
    if (argc < 3) { return 1; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    Lifecycle open_xll = (Lifecycle)(void (*)(void))GetProcAddress(module, "xlAutoOpen");
    Lifecycle close_xll = (Lifecycle)(void (*)(void))GetProcAddress(module, "xlAutoClose");
    Info info = (Info)(void (*)(void))GetProcAddress(module, "xlAddInManagerInfo12");
    if (open_xll == NULL || close_xll == NULL || info == NULL) { return 1; }
    fail_name = 1; check(open_xll() == 0); fail_name = 0;
    fail_registration = 1; check(open_xll() == 0); fail_registration = 0;
    check(open_xll() == 1); check(frees == 2);
    for (size_t i = 0; i < sizeof symbols / sizeof symbols[0]; ++i) {
        if (seen[i] != 1 || GetProcAddress(module, symbols[i]) == NULL) {
            (void)printf("Missing C export UDF row: rm_sections_%s\n", symbols[i] + 4); check(0);
        }
        if (i < 4) { check_udf(module, i); }
    }
    check_f32(module);
    check_added(module);
    check_five_invalid(module);
    check_large_slice(module);
    check_fem(module);
    formed_references(module);
    failures += check_docs(module);
    failures += check_uncertain(module);
    failures += replay(module, argv[2]);
    XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
    check(equal(info(&action), "ricemath sections"));
    action.val.num = 2.0; check(info(&action)->val.err == xlerrValue);
    check(info(NULL)->val.err == xlerrValue); check(close_xll() == 1);
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: 59 registrations (7 uncertain), existing exact results, 70 formed references and the uncertain reference rows plus invalid input checks; failures=%u\n", failures);
    return failures != 0 ? 1 : 0;
}
