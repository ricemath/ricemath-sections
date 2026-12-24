/* Own interface declarations; 64-bit Windows only. No SDK header is used.
 * Reference: learn.microsoft.com/office/client-developer/excel/
 * data-types-used-by-excel, calling-into-excel-from-the-dll-or-xll,
 * excel4v-excel12v and xlfregister-form-1 (interface facts only).
 */
#ifndef RM_XLL_ABI_H
#define RM_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err, w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The single-reference variant contains a 2-byte count, 2-byte padding and
 * four 4-byte coordinates: 20 bytes, rounded to 24 by union alignment of 8. The type
 * follows at 24; 4 bytes of tail padding make the total 32. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers required");
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code units");
_Static_assert(sizeof(XLOPER12) == 32, "Excel 64-bit value size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048,
       xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000 };
enum { xlerrNA = 42, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
/* MdCallBack12 receives count and argument vector before its result. */
typedef int (__stdcall *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
