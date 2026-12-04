#include <windows.h> // NOLINT(misc-include-cleaner): Windows API umbrella establishes required platform types.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_sections.h"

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
/* Each shape supplies its C signature, arguments and registration text. */
#define PARAM_CIRCLE double diameter
#define PARAM_HOLLOW_CIRCLE double diameter, double thickness
#define PARAM_ELLIPSE double width, double height
#define PARAM_TRIANGLE double side
#define CALL_CIRCLE diameter
#define CALL_HOLLOW_CIRCLE diameter, thickness
#define CALL_ELLIPSE width, height
#define CALL_TRIANGLE side
#define TYPE_CIRCLE "QB$"
#define TYPE_HOLLOW_CIRCLE "QBB$"
#define TYPE_ELLIPSE "QBB$"
#define TYPE_TRIANGLE "QB$"
#define ARG_CIRCLE "diameter"
#define ARG_HOLLOW_CIRCLE "diameter,thickness"
#define ARG_ELLIPSE "width,height"
#define ARG_TRIANGLE "side"
#define UDF(name, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PARAM_##shape); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PARAM_##shape) { \
        double value = 0.0; \
        const int32_t status = rm_sections_##name(CALL_##shape, &value, NULL); \
        return scalar(status, value); \
    }
#include "udf_list.h"
#undef UDF
static const struct { const char *symbol, *type, *name, *args, *help; } entries[] = {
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
    for (size_t row = 0; ok != 0 && row < sizeof entries / sizeof entries[0]; ++row) {
        const char *texts[] = {entries[row].symbol, entries[row].type, entries[row].name,
                              entries[row].args, "", "ricemath sections", "", "", entries[row].help};
        XLOPER12 values[11] = {0};
        XLOPER12 registered = {0};
        XLOPER12 *args[11];
        XCHAR strings[9][256];
        values[0] = module;
        for (size_t i = 0; i < 9; ++i) { string_value(&values[i + 1], strings[i], texts[i]); }
        values[5].xltype = xltypeNum; values[5].val.num = 1.0;
        values[10] = values[9]; values[9].xltype = xltypeMissing;
        for (size_t i = 0; i < 11; ++i) { args[i] = &values[i]; }
        ok = Excel12v(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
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
