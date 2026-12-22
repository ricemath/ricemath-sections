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
