/* Included by harness.c so the fixed gate links the replay into the host. */
#include <stdlib.h>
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
static unsigned replay_row(HMODULE module, char **fields, unsigned *replayed, unsigned *skipped)
{
    size_t row = 0;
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
    (void)printf("XLL replay: %u f64/f32 rows, %u unregistered rows, %u total rows; differences=%u\n", replayed, skipped, rows, differences);
    return differences;
}
