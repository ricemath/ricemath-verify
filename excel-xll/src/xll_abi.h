/* Own interface declarations from the public Excel C API reference; Windows x64 only. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#if defined(_WIN32) && !defined(_WIN64)
#error Windows x64 is required
#endif
#ifndef _WIN32
#define __cdecl /* header-only syntax check on non-Windows hosts */
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
} XLOPER12;
/* The reference's flow variant needs an 8-byte sheet id, two 4-byte coordinates
 * and a byte, rounded to 24 at alignment 8. The 4-byte tag follows at 24;
 * trailing alignment gives 32. Unused reference/flow members stay opaque. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers");
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code units");
_Static_assert(sizeof(XLOPER12) == 32, "Excel12 ABI size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel12 ABI tag");
enum {
    xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeRef = 8,
    xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128,
    xltypeNil = 256, xltypeSRef = 1024, xltypeInt = 2048,
    xlbitXLFree = 4096, xlbitDLLFree = 16384,
    xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
    xlSpecial = 0x4000, xlFree = xlSpecial,
    xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149
};
typedef int (__cdecl *Excel12vFn)(int, XLOPER12 *, int, XLOPER12 **);
#define XLL_EXPORT __declspec(dllexport)
#endif
