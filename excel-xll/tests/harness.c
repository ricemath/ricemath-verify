/* Given the DLL, exercise registration, direct C parity, and callback failures. */
#include "xll_abi.h"
#include "ricemath_verify.h"
#include "replay.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <wchar.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>

static unsigned failures;
static unsigned freed;
static unsigned calls;
static int reject;
static const struct { const char *procedure, *name, *type, *help; } rows[] = {
#define EXPECT_unary_tag "QB$"
#define EXPECT_binary_tag "QBB$"
#define EXPECT_binary_num "QBB$"
#define EXPECT_unary_num "QB$"
#define EXPECT_binary_distance "QBB$"
#define EXPECT_text_f64 "QQ$"
#define EXPECT_text_f32 "QQ$"
#define EXPECT_text_table "QQ$"
#define EXPECT_text_file "QQ$"
#define EXPECT_pair_ulp "QQQ$"
#define EXPECT_pair_abs "QQQ$"
#define EXPECT_pair_growth "QQQ$"
#define EXPECT_pair_distance "QQQ$"
#define EXPECT_pair_num "QQQ$"
#define EXPECT_vector_num "QQ$"
#define EXPECT_tier_check "QQBB$"
#define EXPECT_tier_first "QQBB$"
#define EXPECT_summary "QQ$"
#define EXPECT_markdown "QQQ$"
#define UDF(name, id, shape, help) {"xll_" #name, "VERIFY." #id, EXPECT_##shape, help},
#include "udf_list.h"
#undef UDF
};
static unsigned seen[sizeof(rows) / sizeof(rows[0])];
static void check(int ok) { if (ok == 0) { ++failures; } }
static int equal_text(const XLOPER12 *value, const char *ascii) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    size_t len = strlen(ascii);
    if (len != value->val.str[0]) { return 0; }
    for (size_t i = 0; i < len; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)ascii[i]) { return 0; }
    }
    return 1;
}
XLL_EXPORT int __cdecl MdCallBack12(int function, XLOPER12 *out, int count, XLOPER12 **args);
int __cdecl MdCallBack12(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    static XCHAR path[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && out != NULL) {
        *out = (XLOPER12){.val.str = path, .xltype = xltypeStr}; return xlretSuccess;
    }
    if (function == xlFree && count == 1 && args != NULL && args[0] != NULL) { ++freed; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && args[0] != NULL && out != NULL) {
        *out = *args[0];
        if (out->xltype == xltypeInt) { out->val.num = (double)args[0]->val.w; out->xltype = xltypeNum; }
        return xlretSuccess;
    }
    if (function != xlfRegister || count != 10 || args == NULL || out == NULL) { ++failures; return 1; }
    ++calls;
    check(equal_text(args[0], "test") && equal_text(args[6], "ricemath verify"));
    check(args[5] != NULL && args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    size_t i = 0;
    while (i < sizeof(rows) / sizeof(rows[0])) {
        if (equal_text(args[1], rows[i].procedure)) { break; }
        ++i;
    }
    if (i == sizeof(rows) / sizeof(rows[0])) { ++failures; return 1; }
    ++seen[i];
    check(equal_text(args[2], rows[i].type) && equal_text(args[3], rows[i].name) && equal_text(args[9], rows[i].help));
    *out = (XLOPER12){.val.num = (double)(i + 1), .xltype = xltypeNum};
    if (reject != 0) { out->xltype = xltypeErr; }
    return xlretSuccess;
}
static void numeric(const XLOPER12 *value, double expected) {
    if (value == NULL) { ++failures; return; }
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    memcpy(&actual_bits, &value->val.num, sizeof(actual_bits));
    memcpy(&expected_bits, &expected, sizeof(expected_bits));
    check(value->xltype == xltypeNum && actual_bits == expected_bits);
}
static void num_error(const XLOPER12 *value) {
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
}
/* memcpy preserves function-pointer representation without incompatible casts. */
static void load(HMODULE module, const char *symbol, void *destination, size_t size) {
    FARPROC address = GetProcAddress(module, symbol);
    if (address == NULL || size != sizeof(address)) { exit(EXIT_FAILURE); }
    memcpy(destination, (const void *)&address, size);
}
#define LOAD(variable, symbol) load(module, symbol, (void *)&(variable), sizeof(variable))
unsigned docs_check(HMODULE module, const char *path, const char *const *names, size_t count);
static unsigned docs_run(HMODULE module, const char *path) {
    const char *names[sizeof(rows) / sizeof(rows[0])];
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { names[i] = rows[i].name; }
    return docs_check(module, path, names, sizeof(rows) / sizeof(rows[0]));
}
static void coverage(HMODULE module) {
    for (size_t i = 0; i <= 28; ++i) {
        if (i == 26 || i == 27) { continue; }
        char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", replay_name(i));
        size_t row = 0; while (row < sizeof(rows) / sizeof(rows[0]) && strcmp(rows[row].procedure, symbol) != 0) { ++row; }
        if (row == sizeof(rows) / sizeof(rows[0]) || GetProcAddress(module, symbol) == NULL) { fprintf(stderr, "missing UDF: rm_verify_%s\n", replay_name(i)); ++failures; }
    }
}
int main(int argc, char **argv) {
    if (argc < 4) { return EXIT_FAILURE; }
    wchar_t path[32768];
    size_t length = mbstowcs(path, argv[1], sizeof(path) / sizeof(path[0]));
    if (length >= sizeof(path) / sizeof(path[0])) { return EXIT_FAILURE; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return EXIT_FAILURE; }
    int (WINAPI *open_addin)(void);
    int (WINAPI *close_addin)(void);
    XLOPER12 *(WINAPI *info)(XLOPER12 *);
    XLOPER12 *(WINAPI *unary)(double);
    XLOPER12 *(WINAPI *binary)(double, double);
    LOAD(open_addin, "xlAutoOpen"); LOAD(close_addin, "xlAutoClose"); LOAD(info, "xlAddInManagerInfo12");
    check(open_addin() == 1);
    check(calls == sizeof(rows) / sizeof(rows[0]) && freed == calls + 1);
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { check(seen[i] == 1); }
    if (strcmp(argv[2], "--docs") == 0) {
        failures += docs_run(module, argv[3]);
        check(FreeLibrary(module) != 0);
        return failures == 0 ? EXIT_SUCCESS : EXIT_FAILURE;
    }
    failures += docs_run(module, "docs/excel-xll.md");
    coverage(module); failures += replay(module, argv[2]);
    LOAD(unary, "xll_class");
    const double values[] = {1.25, -0.0, 0.0, NAN, INFINITY, -INFINITY, DBL_MIN / 2};
    for (size_t i = 0; i < sizeof(values) / sizeof(values[0]); ++i) {
        int32_t expected = 0; check(rm_verify_class(values[i], &expected, NULL) == 0); numeric(unary(values[i]), (double)expected);
    }
    LOAD(binary, "xll_class_match");
    for (size_t i = 0; i < sizeof(values) / sizeof(values[0]); ++i) {
        int32_t expected = 0; check(rm_verify_class_match(values[i], -values[i], &expected, NULL) == 0);
        numeric(binary(values[i], -values[i]), (double)expected);
    }
#define TEST_ERROR(name, invalid) do { double expected = 0; LOAD(binary, "xll_" #name); \
    check(rm_verify_##name(2, 3, &expected, NULL) == 0); numeric(binary(2, 3), expected); \
    num_error(binary(invalid, 1)); } while (0)
    TEST_ERROR(abs_error, NAN); num_error(binary(DBL_MAX, -DBL_MAX));
    TEST_ERROR(rel_error, 0); num_error(binary(DBL_MIN, DBL_MAX));
#undef TEST_ERROR
    XLOPER12 action = {.val.w = 1, .xltype = xltypeInt};
    check(equal_text(info(&action), "ricemath verify"));
    const XLOPER12 *bad = info(NULL);
    check(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrValue);
    action.val.w = 0; bad = info(&action);
    check(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrValue);
    reject = 1; check(open_addin() == 0);
    check(close_addin() == 1); check(FreeLibrary(module) != 0);
    printf("XLL: %u UDFs; registration, C parity, errors, callbacks: %u failures\n", (unsigned)(sizeof(rows) / sizeof(rows[0])), failures);
    return failures == 0 ? EXIT_SUCCESS : EXIT_FAILURE;
}
