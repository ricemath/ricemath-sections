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
#include <string.h>
#include "xll_abi.h"
#include "ricemath_sections.h"

static unsigned seen[25];
static unsigned failures;
static unsigned frees;
static int fail_registration;
static int fail_name;
static const char *const names[] = {"TORSION_CIRCLE", "TORSION_HOLLOW_CIRCLE", "TORSION_ELLIPSE", "TORSION_EQUILATERAL_TRIANGLE", "TORSION_RECTANGLE", "TORSION_THIN_WALL_CLOSED", "TORSION_THIN_WALL_OPEN_APPROX", "SHIFT", "ROTATE", "PRINCIPAL", "POLYGON_PLASTIC", "POLYGON", "FEM_TORSION_CONSTANT", "FEM_WARPING_CONSTANT", "FEM_SHEAR_CENTRE", "FEM_SHEAR_AREAS_PILKEY", "FEM_SHEAR_AREAS_COWPER", "HOLLOW_RECTANGLE_ROUNDED", "I_SHAPE_SYMMETRIC_FILLETED", "CIRCULAR_SECTOR", "CIRCULAR_SEGMENT", "HOLLOW_RECTANGLE", "I_SHAPE", "SEMICIRCLE", "TEE"};
static const char *const types[] = {"QB$", "QBB$", "QBB$", "QB$", "QBB$", "QBQ$", "QQ$", "QQBBB$", "QQB$", "QQ$", "QQ$", "QQ$", "QQQ$", "QQQ$", "QQQ$", "QQQB$", "QQQB$", "QBBBB$", "QBBBBB$", "QBB$", "QBB$", "QBBB$", "QBBBBBB$", "QB$", "QBBBB$"};
static const char *const symbols[] = {"xll_torsion_circle", "xll_torsion_hollow_circle", "xll_torsion_ellipse", "xll_torsion_equilateral_triangle", "xll_torsion_rectangle", "xll_torsion_thin_wall_closed", "xll_torsion_thin_wall_open_approx", "xll_shift", "xll_rotate", "xll_principal", "xll_polygon_plastic", "xll_polygon", "xll_fem_torsion_constant", "xll_fem_warping_constant", "xll_fem_shear_centre", "xll_fem_shear_areas_pilkey", "xll_fem_shear_areas_cowper", "xll_hollow_rectangle_rounded", "xll_i_shape_symmetric_filleted", "xll_circular_sector", "xll_circular_segment", "xll_hollow_rectangle", "xll_i_shape", "xll_semicircle", "xll_tee"};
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
        if (i >= 19) {
            static const char *const arguments[] = {
                "radius,half_angle", "radius,half_angle", "width,height,thickness",
                "depth,top_width,top_thickness,bottom_width,bottom_thickness,web_thickness",
                "diameter", "depth,flange_width,flange_thickness,web_thickness"
            };
            check(equal(args[4], arguments[i - 19]));
        }
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1.0);
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
    }
    check(matched); result->xltype = xltypeNum; result->val.num = 1.0; return xlretSuccess;
}
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 *(WINAPI *Unary)(double);
typedef XLOPER12 *(WINAPI *Binary)(double, double);
typedef XLOPER12 *(WINAPI *Info)(XLOPER12 *);
#include "replay.c"
#include "docs.c"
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
    check_added(module);
    check_large_slice(module);
    check_fem(module);
    failures += check_docs(module);
    failures += replay(module, argv[2]);
    XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
    check(equal(info(&action), "ricemath sections"));
    action.val.num = 2.0; check(info(&action)->val.err == xlerrValue);
    check(info(NULL)->val.err == xlerrValue); check(close_xll() == 1);
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: 25 registrations, 25 exact results plus invalid input checks; failures=%u\n", failures);
    return failures != 0 ? 1 : 0;
}
