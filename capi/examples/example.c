/* Example of docs/c-api.md: the gate compares its output with the document. */
#include "ricemath_sections.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

static void check(int32_t status) {
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        exit(EXIT_FAILURE);
    }
}

int main(void) {
    const double xy[] = {0, 0, 4, 0, 4, 6, 0, 6};
    /* shape, params, dx, dy, angle, weight; a negative weight is a hole */
    const rm_sections_part parts[] = {
        {RM_SECTIONS_SHAPE_RECTANGLE, {4, 6}, 0, 0, 0, 1},
        {RM_SECTIONS_SHAPE_RECTANGLE, {2, 2}, 1, 2, 0, -1}};
    rm_sections_section s;
    rm_sections_section_f32 f;
    struct rm_sections_principal p;
    const char *arguments[] = {"width", "height", "out"};
    int32_t position;
    const char *name = "";
    double j;
    int32_t status;

    check(rm_sections_hollow_circle(100, 5, &s, NULL));
    printf("pipe: area=%.17g ixx=%.17g zx_top=%.17g zpx=%.17g\n", s.area, s.ixx, s.zx_top, s.zpx);
    check(rm_sections_i_shape_symmetric_f32(10, 6, 1, 0.5F, &f, NULL));
    printf("i_shape f32: area=%.9g ixx=%.9g zpx=%.9g\n", (double)f.area, (double)f.ixx, (double)f.zpx);
    check(rm_sections_polygon(xy, 4, &s, NULL));
    printf("polygon: area=%.17g cx=%.17g cy=%.17g zpx=", s.area, s.cx, s.cy);
    if (isnan(s.zpx)) {
        printf("none\n");
    } else {
        printf("%.17g\n", s.zpx);
    }
    check(rm_sections_composite(parts, 2, &s, NULL));
    printf("composite: area=%.17g cy=%.17g ixx=%.17g\n", s.area, s.cy, s.ixx);
    check(rm_sections_torsion_rectangle(4, 6, &j, NULL));
    printf("torsion rectangle: j=%.17g\n", j);
    check(rm_sections_principal(4, 1, 0.5, &p, NULL));
    printf("principal: i1=%.17g i2=%.17g theta=%.17g\n", p.i1, p.i2, p.theta);
    status = rm_sections_rectangle(0, 6, &s, NULL);
    position = (status >> 8) - 1;
    if (position >= 0 && (size_t)position < sizeof arguments / sizeof arguments[0]) {
        name = arguments[position];
    }
    printf("bad rectangle: status=%d %s name=%s\n", (int)rm_sections_error_kind(status), rm_sections_error_kind_name(status), name);
    return 0;
}
