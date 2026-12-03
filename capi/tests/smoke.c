#include "ricemath_sections.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static unsigned checks;
static int failed;
static void check(const char *name, int condition) {
    ++checks;
    if (!condition) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(name, condition) check(name, (condition))
/* Compare initialized bytes to prove failed calls do not write any output. */
static int unchanged(const void *object, const unsigned char *marker, size_t size) {
    return memcmp(object, marker, size) == 0;
}
#define FIELD(label, field) CHECK(label " " #field, isfinite(s->field));
#define SECTION(suffix, label, px, py, call) \
    JOIN(check_section, suffix)(label " " #call, (call), &s, px, py)
#define SCALAR(label, call) do { \
    CHECK(label " " #call, (call) == RM_SECTIONS_OK); \
    CHECK(label " torsion finite", isfinite(j)); \
} while (0)
/* Expand the suffix before pasting it into each ABI name. */
#define JOIN_(a, b) a##b
#define JOIN(a, b) JOIN_(a, b)
#define FN(name, suffix) JOIN(rm_sections_##name, suffix)

/* One body exercises the same contract for both floating-point ABIs. */
#define PRECISION(T, suffix, label) \
static void JOIN(check_fields, suffix)(const JOIN(rm_sections_section, suffix) *s, int px, int py) { \
    if (s == NULL) { CHECK(label " section pointer", 0); return; } \
    FIELD(label, area) FIELD(label, cx) FIELD(label, cy) FIELD(label, ixx) FIELD(label, iyy) FIELD(label, ixy) \
    FIELD(label, polar) FIELD(label, i1) FIELD(label, i2) FIELD(label, theta) FIELD(label, rx) FIELD(label, ry) \
    FIELD(label, r1) FIELD(label, r2) FIELD(label, c_left) FIELD(label, c_right) FIELD(label, c_bottom) \
    FIELD(label, c_top) FIELD(label, zx_bottom) FIELD(label, zx_top) FIELD(label, zy_left) FIELD(label, zy_right) \
    CHECK(label " zpx", px ? isfinite(s->zpx) : isnan(s->zpx)); \
    CHECK(label " zpy", py ? isfinite(s->zpy) : isnan(s->zpy)); \
} \
static void JOIN(check_section, suffix)(const char *name, int32_t status, \
        const JOIN(rm_sections_section, suffix) *s, int px, int py) { \
    CHECK(name, status == RM_SECTIONS_OK); \
    JOIN(check_fields, suffix)(s, px, py); \
} \
static void JOIN(smoke, suffix)(void) { \
    JOIN(rm_sections_section, suffix) s = {0}; \
    unsigned char marker[sizeof s]; \
    JOIN(rm_sections_plastic, suffix) p = {0}; \
    JOIN(rm_sections_moments, suffix) m = {0}; \
    struct JOIN(rm_sections_principal, suffix) axes = {0}; \
    JOIN(rm_sections_part, suffix) part = {RM_SECTIONS_SHAPE_RECTANGLE, {2, 1}, 4, 0, 0, 1}; \
    const T xy[] = {0, 0, 4, 0, 4, 6, 0, 6}; \
    const T plastic_xy[] = {0, 0, 2, 0, 2, 4, 0, 4}; \
    const T segments[] = {8, (T)0.01}; \
    const T open_segments[] = {2, (T)0.01, 1, (T)0.02}; \
    T j = 0; const T bad_xy[] = {NAN, 0, 4, 0, 4, 6}; \
    SECTION(suffix, label, 1, 1, FN(rectangle, suffix)(4, 6, &s, NULL)); \
    CHECK(label " rectangle exact", s.area == 24 && s.cx == 2 && s.cy == 3 && s.ixx == 72 && s.iyy == 32 && s.ixy == 0); \
    SECTION(suffix, label, 1, 1, FN(circle, suffix)(2, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(hollow_circle, suffix)(1, (T)0.1, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(hollow_rectangle, suffix)(4, 6, 1, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(ellipse, suffix)(2, 4, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(hollow_ellipse, suffix)(4, 2, 2, 1, &s, NULL)); \
    SECTION(suffix, label, 1, 0, FN(triangle, suffix)(6, 6, 3, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(trapezoid, suffix)(2, 2, 6, &s, NULL)); \
    SECTION(suffix, label, 0, 0, FN(regular_polygon, suffix)(6, 1, &s, NULL)); \
    CHECK(label " regular polygon moduli", isnan(s.zpx) && isnan(s.zpy)); \
    SECTION(suffix, label, 0, 1, FN(circular_sector, suffix)(1, (T)1.5707963267948966, &s, NULL)); \
    SECTION(suffix, label, 0, 1, FN(circular_segment, suffix)(1, (T)1.5707963267948966, &s, NULL)); \
    SECTION(suffix, label, 0, 1, FN(semicircle, suffix)(2, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(i_shape, suffix)(10, 6, 1, 4, (T)0.5, (T)0.5, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(i_shape_symmetric, suffix)(10, 6, 1, (T)0.5, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(channel, suffix)(10, 4, 1, 1, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(tee, suffix)(10, 4, 1, 2, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(angle, suffix)(4, 3, 1, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(angle_equal, suffix)(3, 1, &s, NULL)); \
    SECTION(suffix, label, 1, 1, FN(z_shape, suffix)(6, 3, 1, (T)0.5, &s, NULL)); \
    SECTION(suffix, label, 0, 0, FN(polygon, suffix)(xy, 4, &s, NULL)); \
    CHECK(label " polygon exact", s.area == 24 && isnan(s.zpx) && isnan(s.zpy)); \
    CHECK(label " polygon plastic", FN(polygon_plastic, suffix)(plastic_xy, 4, &p, NULL) == 0); \
    CHECK(label " plastic exact", p.zpx == 8 && p.zpy == 4 && p.x_pna == 1 && p.y_pna == 2); \
    SECTION(suffix, label, 0, 0, FN(composite, suffix)(&part, 1, &s, NULL)); \
    CHECK(label " composite exact", s.cx == 5); \
    SCALAR(label, FN(torsion_circle, suffix)(1, &j, NULL)); \
    SCALAR(label, FN(torsion_hollow_circle, suffix)(100, 5, &j, NULL)); \
    SCALAR(label, FN(torsion_ellipse, suffix)(4, 2, &j, NULL)); \
    SCALAR(label, FN(torsion_equilateral_triangle, suffix)(3, &j, NULL)); \
    SCALAR(label, FN(torsion_rectangle, suffix)(4, 6, &j, NULL)); \
    SCALAR(label, FN(torsion_thin_wall_closed, suffix)(4, segments, 1, &j, NULL)); \
    SCALAR(label, FN(torsion_thin_wall_open_approx, suffix)(open_segments, 2, &j, NULL)); \
    CHECK(label " shift", FN(shift, suffix)((T)(2.0/12.0), (T)(8.0/12.0), 0, 2, 0, 3, &m, NULL) == 0); \
    CHECK(label " shift finite", isfinite(m.ixx) && isfinite(m.iyy) && isfinite(m.ixy)); \
    CHECK(label " rotate", FN(rotate, suffix)(4, 1, (T)0.5, (T)0.3, &m, NULL) == 0); \
    CHECK(label " rotate finite", isfinite(m.ixx) && isfinite(m.iyy) && isfinite(m.ixy)); \
    CHECK(label " principal", FN(principal, suffix)(4, 1, (T)0.5, &axes, NULL) == 0); \
    CHECK(label " principal finite", isfinite(axes.i1) && isfinite(axes.i2) && isfinite(axes.theta)); \
    { rm_sections_error_detail d; \
      memset(&d, 0x5a, sizeof d); \
      CHECK(label " detail error", FN(rectangle, suffix)(0, 6, &s, &d) == 257); \
      CHECK(label " detail text", strcmp(d.field, "width") == 0 && strcmp(d.reason, "must be finite and greater than 0") == 0); \
      CHECK(label " detail success", FN(rectangle, suffix)(4, 6, &s, &d) == 0); \
      const unsigned char *bytes = (const unsigned char *)&d; \
      for (size_t i = 0; i < sizeof d; ++i) { CHECK(label " detail cleared", bytes[i] == 0); } } \
    memset(&s, 0x5a, sizeof s); memcpy(marker, &s, sizeof s); \
    CHECK(label " invalid rectangle", FN(rectangle, suffix)(0, 6, &s, NULL) == 257); \
    CHECK(label " height code", FN(rectangle, suffix)(4, 0, &s, NULL) == 513); \
    CHECK(label " output preserved", unchanged(&s, marker, sizeof s)); \
    CHECK(label " too few vertices", FN(polygon, suffix)(xy, 2, &s, NULL) == 2); \
    CHECK(label " vertex code", FN(polygon, suffix)(bad_xy, 3, &s, NULL) == 257); \
    CHECK(label " polygon output preserved", unchanged(&s, marker, sizeof s)); \
    part.shape = 99; \
    CHECK(label " invalid shape", FN(composite, suffix)(&part, 1, &s, NULL) == 257); \
    CHECK(label " composite output preserved", unchanged(&s, marker, sizeof s)); \
    CHECK(label " null input", FN(polygon, suffix)(NULL, 0, &s, NULL) == 261); \
    j = 7; \
    CHECK(label " null segments", FN(torsion_thin_wall_closed, suffix)(4, NULL, 1, &j, NULL) == 517 && j == 7); \
    CHECK(label " shift null output", FN(shift, suffix)(1, 1, 0, 1, 0, 0, NULL, NULL) == 1797); \
    CHECK(label " null output", FN(rectangle, suffix)(4, 6, NULL, NULL) == 773); \
}

PRECISION(double, , "f64")
PRECISION(float, _f32, "f32")

int main(void) {
    const char *names[] = {"ok", "invalid_input", "too_few_vertices", "zero_area",
        "out_of_range", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    CHECK("error detail size", sizeof(rm_sections_error_detail) == 208);
    CHECK("error detail code offset", offsetof(rm_sections_error_detail, code) == 0);
    CHECK("error detail set offset", offsetof(rm_sections_error_detail, set) == 4);
    CHECK("error detail expected offset", offsetof(rm_sections_error_detail, expected) == 8);
    CHECK("error detail found offset", offsetof(rm_sections_error_detail, found) == 16);
    CHECK("error detail index offset", offsetof(rm_sections_error_detail, index) == 24);
    CHECK("error detail expected_value offset", offsetof(rm_sections_error_detail, expected_value) == 32);
    CHECK("error detail found_value offset", offsetof(rm_sections_error_detail, found_value) == 40);
    CHECK("error detail field offset", offsetof(rm_sections_error_detail, field) == 48);
    CHECK("error detail reason offset", offsetof(rm_sections_error_detail, reason) == 80);
    CHECK("section size", sizeof(rm_sections_section) == 192);
    CHECK("section zpx offset", offsetof(rm_sections_section, zpx) == 176);
    CHECK("section f32 size", sizeof(rm_sections_section_f32) == 96);
    CHECK("part size", sizeof(rm_sections_part) == 88);
    CHECK("part weight offset", offsetof(rm_sections_part, weight) == 80);
    CHECK("part f32 size", sizeof(rm_sections_part_f32) == 44);
    /* Stop before FFI writes if a header layout is wrong. */
    if (!failed) { smoke(); smoke_f32(); }
    for (i = 0; i < 8; ++i) { CHECK(names[i], strcmp(rm_sections_status_name(i), names[i]) == 0); }
    CHECK("decode height kind", rm_sections_error_kind(513) == 1);
    for (i = 0; i < 8; ++i) {
        CHECK(names[i], strcmp(rm_sections_error_kind_name(i), names[i]) == 0);
        CHECK(names[i], strcmp(rm_sections_error_kind_name(i + 256), names[i]) == 0);
    }
    CHECK("unknown kind", strcmp(rm_sections_error_kind_name(99), "unknown") == 0);
    CHECK("unknown status", strcmp(rm_sections_status_name(99), "unknown") == 0);
    CHECK("version", rm_sections_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
