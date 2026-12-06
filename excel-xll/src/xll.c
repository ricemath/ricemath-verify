#include "xll_abi.h"
#include "ricemath_verify.h"
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>

static Excel12vFn excel;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = code & 255;
    result = (XLOPER12){0};
    result.xltype = kind == RM_VERIFY_OK ? xltypeNum : xltypeErr;
    if (kind == RM_VERIFY_OK) { result.val.num = value; }
    else { result.val.err = kind == RM_VERIFY_INVALID_INPUT || kind == RM_VERIFY_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
#define unary_tag(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double x); \
    XLOPER12 *WINAPI xll_##name(double x) { int32_t v = 0; int32_t c = rm_verify_##name(x, &v, NULL); return finish(c, (double)v); }
#define binary_tag(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double expected, double got); \
    XLOPER12 *WINAPI xll_##name(double expected, double got) { int32_t v = 0; int32_t c = rm_verify_##name(expected, got, &v, NULL); return finish(c, (double)v); }
#define binary_num(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double expected, double got); \
    XLOPER12 *WINAPI xll_##name(double expected, double got) { double v = 0; int32_t c = rm_verify_##name(expected, got, &v, NULL); return finish(c, v); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_unary_tag "QB$"
#define TYPE_binary_tag "QBB$"
#define TYPE_binary_num "QBB$"
#define ARGS_unary_tag "x"
#define ARGS_binary_tag "expected,got"
#define ARGS_binary_num "expected,got"
static const struct { const char *procedure, *type, *name, *args, *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "VERIFY." #id, ARGS_##shape, help},
#include "udf_list.h"
#undef UDF
};
static int text(XLOPER12 *out, XCHAR *buffer, const char *ascii) {
    size_t n = strlen(ascii);
    if (n > 255) { return 0; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)n;
    out->xltype = xltypeStr;
    out->val.str = buffer;
    return 1;
}
XLL_EXPORT int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(address) == sizeof(excel), "callback pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = module.xltype == xltypeStr;
    for (size_t i = 0; ok != 0 && i < sizeof(rows) / sizeof(rows[0]); ++i) {
        XLOPER12 values[10] = {0};
        XLOPER12 registered = {0};
        XCHAR buffers[10][256] = {0};
        XLOPER12 *args[10];
        const char *strings[10] = {"", rows[i].procedure, rows[i].type, rows[i].name,
            rows[i].args, "", "ricemath verify", "", "", rows[i].help};
        for (size_t j = 0; j < 10; ++j) {
            if (text(&values[j], buffers[j], strings[j]) == 0) { ok = 0; }
            args[j] = &values[j];
        }
        args[0] = &module;
        XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum};
        args[5] = &macro_type;
        if (ok != 0 && (excel(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype != xltypeNum)) { ok = 0; }
        excel(xlFree, NULL, 1, (XLOPER12 *[]){&registered});
    }
    excel(xlFree, NULL, 1, (XLOPER12 *[]){&module});
    return ok;
}
XLL_EXPORT int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    XLOPER12 coerced = {0};
    XLOPER12 type = {.val.w = xltypeNum, .xltype = xltypeInt};
    if (action == NULL || excel == NULL) { return finish(RM_VERIFY_FORMAT, 0); }
    int status = excel(xlCoerce, &coerced, 2, (XLOPER12 *[]){action, &type});
    int ok = status == xlretSuccess && coerced.xltype == xltypeNum && coerced.val.num == 1;
    excel(xlFree, NULL, 1, (XLOPER12 *[]){&coerced});
    if (ok == 0) { return finish(RM_VERIFY_FORMAT, 0); }
    result = (XLOPER12){0};
    (void)text(&result, name, "ricemath verify");
    return &result;
}
