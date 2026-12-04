/* Included by harness.c so the fixed gate links the replay into the host. */
#include <stdlib.h>
typedef XLOPER12 *(WINAPI *Slice)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *Closed)(double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Shift)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *Rotate)(XLOPER12 *, double);
static XLOPER12 *invoke(HMODULE module, size_t row, const double *args, size_t count)
{
    FARPROC proc = GetProcAddress(module, symbols[row]);
    XLOPER12 cells[512] = {0};
    const size_t offset = row == 5 ? 1u : 0u;
    if (proc == NULL || count < offset || count - offset > 512) { return NULL; }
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
static unsigned replay_row(HMODULE module, char **fields, unsigned *replayed, unsigned *skipped)
{
    size_t row = 0;
    for (; row < sizeof symbols / sizeof symbols[0]; ++row) { if (strcmp(fields[2], symbols[row] + 4) == 0) { break; } }
    if (row == sizeof symbols / sizeof symbols[0]) { ++*skipped; return 0; }
    double args[512] = {0};
    double expected[512] = {0};
    size_t count = 0;
    size_t outputs = 0;
    ++*replayed;
    if (strlen(fields[5]) != 1 || fields[5][0] < '0' || fields[5][0] > '7') { return 1; }
    if (decode(fields[4], args, &count) == 0 || decode(fields[6], expected, &outputs) == 0) { return 1; }
    const unsigned failed = matches(invoke(module, row, args, count), (int)(fields[5][0] - '0'), expected, outputs) == 0 ? 1u : 0u;
    return failed;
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
        if (strcmp(fields[1], "f32") == 0) { continue; }
        if (strcmp(fields[1], "f64") != 0) { ++differences; continue; }
        const unsigned failed = replay_row(module, fields, &replayed, &skipped);
        report_difference(fields, failed, differences);
        differences += failed;
    }
    if (ferror(file) != 0 || end != rows || replayed == 0) { ++differences; }
    (void)fclose(file);
    (void)printf("XLL replay: %u f64 rows, %u unregistered rows, %u total rows; differences=%u\n", replayed, skipped, rows, differences);
    return differences;
}
