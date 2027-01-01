#include "xll_abi.h"
#include "ricemath_verify.h"
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <wchar.h>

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
/* Range storage and returned arrays belong to the calling thread. */
#define CAPACITY 1048576
static _Thread_local double inputs[2][CAPACITY];
static _Thread_local XLOPER12 output[CAPACITY];
static _Thread_local uint8_t bytes[2][CAPACITY];
static int integer(double x, uint64_t *out) {
    if (!(x >= 0 && x < 18446744073709551616.0)) { return 0; }
    *out = (uint64_t)x; return (double)*out == x;
}
static const double *slice(XLOPER12 *arg, unsigned slot, size_t *len) {
    XLOPER12 value = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    if (arg == NULL || excel == NULL || excel(xlCoerce, &value, 2, (XLOPER12 *[]){arg, &type}) != xlretSuccess) { return NULL; }
    int ok = value.xltype == xltypeMulti && value.val.array.rows >= 0 && value.val.array.columns >= 0;
    size_t n = ok != 0 ? (size_t)value.val.array.rows * (size_t)value.val.array.columns : 0;
    ok = ok != 0 && n <= CAPACITY && (n == 0 || value.val.array.lparray != NULL);
    for (size_t i = 0; ok != 0 && i < n; ++i) {
        const XLOPER12 *cell = &value.val.array.lparray[i];
        if (cell->xltype == xltypeNum) { inputs[slot][i] = cell->val.num; }
        else if (cell->xltype == xltypeInt) { inputs[slot][i] = (double)cell->val.w; }
        else { ok = 0; }
    }
    excel(xlFree, NULL, 1, (XLOPER12 *[]){&value}); *len = n;
    return ok != 0 ? inputs[slot] : NULL;
}
static const uint8_t *utf8(XLOPER12 *arg, unsigned slot, size_t *len) {
    if (arg != NULL && arg->xltype == xltypeStr && arg->val.str != NULL) {
        if (arg->val.str[0] == 0) { *len = 0; return bytes[slot]; }
        static _Thread_local wchar_t wide[65536];
        for (size_t i = 0; i < arg->val.str[0]; ++i) { wide[i] = (wchar_t)arg->val.str[i+1]; }
        int n = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide, (int)arg->val.str[0], (char *)bytes[slot], CAPACITY, NULL, NULL);
        if (n == 0) { return NULL; } *len = (size_t)n; return bytes[slot];
    }
    const double *a = slice(arg, slot, len); if (a == NULL) { return NULL; }
    for (size_t i = 0; i < *len; ++i) { uint64_t b = 0; if (integer(a[i], &b) == 0 || b > 255) { return NULL; } bytes[slot][i] = (uint8_t)b; }
    return bytes[slot];
}
static XLOPER12 *multiple(int32_t code, const double *values, size_t n) {
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < n; ++i) { output[i] = (XLOPER12){.val.num = values[i], .xltype = xltypeNum}; }
    result = (XLOPER12){.val.array = {output, 1, (int32_t)n}, .xltype = xltypeMulti}; return &result;
}
static XLOPER12 *byte_result(int32_t code, size_t n) {
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < n; ++i) { inputs[0][i] = (double)bytes[0][i]; }
    return multiple(0, inputs[0], n);
}
#define unary_num(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double x); \
    XLOPER12 *WINAPI xll_##name(double x) { double v = 0; int32_t c = rm_verify_##name(x, &v, NULL); return finish(c, v); }
#define binary_distance(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b); \
    XLOPER12 *WINAPI xll_##name(double a, double b) { uint64_t v = 0; int32_t present = 0; int32_t c = rm_verify_##name(a, b, &v, &present, NULL); return finish(c != 0 ? c : present == 0 ? RM_VERIFY_NO_VALUE : 0, (double)v); }
#define text_wrap(name, type, expression) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *arg); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *arg) { size_t n = 0; const uint8_t *a = utf8(arg, 1, &n); if (a == NULL) { return finish(RM_VERIFY_FORMAT, 0); } type v = {0}; int32_t c = (expression); return text_result_##type(c, v); }
static XLOPER12 *text_result_double(int32_t c, double v) { return finish(c, v); }
static XLOPER12 *text_result_float(int32_t c, float v) { return finish(c, (double)v); }
static XLOPER12 *text_result_RmVerifyTable(int32_t c, RmVerifyTable v) { return multiple(c, (double[]){(double)v.columns, (double)v.header, (double)v.records}, 3); }
static XLOPER12 *text_result_size_t(int32_t c, size_t v) { return byte_result(c, v); }
#define text_f64(name) text_wrap(name, double, rm_verify_##name(a, n, &v, NULL))
#define text_f32(name) text_wrap(name, float, rm_verify_##name(a, n, &v, NULL))
#define text_table(name) text_wrap(name, RmVerifyTable, rm_verify_##name(a, n, &v, NULL))
#define text_file(name) text_wrap(name, size_t, rm_verify_##name(a, n, bytes[0], CAPACITY, &v, NULL))
#define vector_num(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *arg); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *arg) { size_t n = 0; const double *a = slice(arg, 0, &n); double v = 0; if (a == NULL) { return finish(RM_VERIFY_FORMAT, 0); } int32_t c = rm_verify_##name(a, n, &v, NULL); return finish(c, v); }
#define pair_wrap(name, type, expression) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *left, XLOPER12 *right); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *left, XLOPER12 *right) { size_t n = 0; size_t m = 0; const double *a = slice(left, 0, &n); const double *b = slice(right, 1, &m); if (a == NULL || b == NULL) { return finish(RM_VERIFY_FORMAT, 0); } type v = {0}; int32_t c = rm_verify_##name(a, n, b, m, &v, NULL); return expression; }
#define pair_num(name) pair_wrap(name, double, finish(c, v))
#define pair_ulp(name) pair_wrap(name, RmVerifyUlpMaximum, multiple(c, (double[]){v.value, (double)v.index}, 2))
#define pair_abs(name) pair_wrap(name, RmVerifyAbsMaximum, multiple(c, (double[]){v.value, (double)v.index}, 2))
#define pair_growth(name) pair_wrap(name, RmVerifyGrowth, multiple(c, (double[]){v.exponent, v.intercept}, 2))
#define pair_distance(name) pair_wrap(name, RmVerifyDistanceMaximum, multiple(c, (double[]){(double)v.value, (double)v.index}, 2))
static int tolerances(const double *a, size_t n, RmVerifyTolerance *tiers) {
    for (size_t i = 0; i < n; ++i) {
        uint64_t kind = 0; uint64_t ulps = 0;
        if (integer(a[4*i], &kind) == 0 || kind > 1 || integer(a[4*i+3], &ulps) == 0) { return 0; }
        tiers[i] = (RmVerifyTolerance){(int32_t)kind, a[4*i+1], a[4*i+2], ulps};
    }
    return 1;
}
#define tier_wrap(name, type, expression) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *arg, double expected, double got); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *arg, double expected, double got) { size_t n = 0; const double *a = slice(arg, 0, &n); static _Thread_local RmVerifyTolerance tiers[CAPACITY/4]; if (a == NULL || n % 4 != 0 || tolerances(a, n/4, tiers) == 0) { return finish(RM_VERIFY_FORMAT, 0); } type v = {0}; int32_t c = (expression); return tier_result_##type(c, v); }
static XLOPER12 *tier_result_int32_t(int32_t c, int32_t v) { return finish(c, (double)v); }
static XLOPER12 *tier_result_RmVerifyTier(int32_t c, RmVerifyTier v) { return multiple(c, (double[]){(double)v.value, (double)v.present}, 2); }
#define tier_check(name) tier_wrap(name, int32_t, n != 4 ? RM_VERIFY_FORMAT : rm_verify_check(tiers, expected, got, &v, NULL))
#define tier_first(name) tier_wrap(name, RmVerifyTier, rm_verify_first_passing(tiers, n/4, expected, got, &v, NULL))
static int32_t writer(void *context, const uint8_t *data, size_t n) {
    size_t *used = context; if (n > CAPACITY - *used) { return 1; } memcpy(bytes[0] + *used, data, n); *used += n; return 0;
}
static XLOPER12 *report_result(XLOPER12 *title, XLOPER12 *arg) {
    size_t n = 0; size_t title_len = 0; size_t used = 0; size_t written = 0; const double *a = slice(arg, 0, &n);
    const uint8_t *t = title != NULL ? utf8(title, 1, &title_len) : bytes[1];
    if (a == NULL || t == NULL || n < 15 || (n-15) % 4 != 0) { return finish(RM_VERIFY_FORMAT, 0); }
    RmVerifyScore score = {0}; uint64_t axis = 0;
    if (tolerances(a, 3, score.tiers) == 0 || integer(a[12], &axis) == 0 || axis > 1) { return finish(RM_VERIFY_FORMAT, 0); }
    static _Thread_local RmVerifyCase cases[CAPACITY/4]; score.axis = (int32_t)axis; score.lo = a[13]; score.hi = a[14]; score.cases = cases; score.len = (n-15)/4;
    for (size_t i = 0; i < score.len; ++i) { uint64_t index = 0; size_t j = 15+4*i; if (integer(a[j], &index) == 0) { return finish(RM_VERIFY_FORMAT, 0); } cases[i] = (RmVerifyCase){(size_t)index, a[j+1], a[j+2], a[j+3]}; }
    int32_t c = title == NULL ? rm_verify_write_summary(writer, &used, &score, &written, NULL) : rm_verify_write_markdown(writer, &used, t, title_len, &score, &written, NULL);
    return byte_result(c, written);
}
#define summary(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *arg); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *arg) { return report_result(NULL, arg); }
#define markdown(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *title, XLOPER12 *arg); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *title, XLOPER12 *arg) { return report_result(title, arg); }
static _Thread_local RmVerifyHistCase hcases[2][CAPACITY / 3];
static int unpack_hist(XLOPER12 *arg, unsigned slot, RmVerifyAxis *axis, size_t *count) {
    size_t n = 0; const double *a = slice(arg, slot, &n); uint64_t kind = 0;
    if (a == NULL || n < 3 || (n - 3) % 3 != 0 || integer(a[0], &kind) == 0 || kind > 1) { return 0; }
    *axis = (RmVerifyAxis){(int32_t)kind, a[1], a[2]};
    *count = (n - 3) / 3;
    for (size_t i = 0; i < *count; ++i) {
        size_t j = 3 + 3 * i; uint64_t present = 0; uint64_t ulps = 0;
        if (integer(a[j + 2], &present) == 0 || present > 1) { return 0; }
        if (present != 0 && integer(a[j + 1], &ulps) == 0) { return 0; }
        hcases[slot][i] = (RmVerifyHistCase){a[j], ulps, (int32_t)present};
    }
    return 1;
}
#define hist_merge(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *into, XLOPER12 *from); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *into, XLOPER12 *from) { \
        RmVerifyAxis a0 = {0}; RmVerifyAxis a1 = {0}; size_t n0 = 0; size_t n1 = 0; \
        if (unpack_hist(into, 0, &a0, &n0) == 0 || unpack_hist(from, 1, &a1, &n1) == 0) { return finish(RM_VERIFY_FORMAT, 0); } \
        uint64_t counts[35] = {0}; \
        int32_t c = rm_verify_##name(&a0, hcases[0], n0, &a1, hcases[1], n1, counts, NULL); \
        double out[35] = {0}; for (size_t i = 0; i < 35; ++i) { out[i] = (double)counts[i]; } \
        return multiple(c, out, 35); \
    }
#define hist_total(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *hist); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *hist) { \
        RmVerifyAxis a = {0}; size_t n = 0; uint64_t total = 0; \
        if (unpack_hist(hist, 0, &a, &n) == 0) { return finish(RM_VERIFY_FORMAT, 0); } \
        int32_t c = rm_verify_##name(&a, hcases[0], n, &total, NULL); \
        return finish(c, (double)total); \
    }
#define hist_quantile(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *hist, double num, double den); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *hist, double num, double den) { \
        RmVerifyAxis a = {0}; size_t n = 0; uint64_t qn = 0; uint64_t qd = 0; RmVerifyTier v = {0}; \
        if (unpack_hist(hist, 0, &a, &n) == 0 || integer(num, &qn) == 0 || integer(den, &qd) == 0) { return finish(RM_VERIFY_FORMAT, 0); } \
        int32_t c = rm_verify_##name(&a, hcases[0], n, qn, qd, &v, NULL); \
        return tier_result_RmVerifyTier(c, v); \
    }
XLL_EXPORT XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    const char *v = rm_verify_version(); size_t n = strlen(v);
    memcpy(bytes[0], v, n); return byte_result(0, n);
}
XLL_EXPORT XLOPER12 *WINAPI xll_write_repr_f64(double x);
XLOPER12 *WINAPI xll_write_repr_f64(double x) {
    size_t used = 0; size_t written = 0;
    int32_t c = rm_verify_write_repr_f64(writer, &used, x, &written, NULL);
    return byte_result(c, written);
}
XLL_EXPORT XLOPER12 *WINAPI xll_parse_expect(XLOPER12 *arg);
XLOPER12 *WINAPI xll_parse_expect(XLOPER12 *arg) {
    size_t n = 0; const uint8_t *a = utf8(arg, 1, &n); RmVerifyExpect v = {0};
    if (a == NULL) { return finish(RM_VERIFY_FORMAT, 0); }
    int32_t c = rm_verify_parse_expect(a, n, &v, NULL);
    inputs[0][0] = (double)v.kind; inputs[0][1] = (double)v.line;
    for (size_t i = 0; i < v.name.len; ++i) { inputs[0][i + 2] = (double)v.name.data[i]; }
    return multiple(c, inputs[0], v.name.len + 2);
}
XLL_EXPORT XLOPER12 *WINAPI xll_error_bin(double bins, XLOPER12 *distance, double present);
XLOPER12 *WINAPI xll_error_bin(double bins, XLOPER12 *distance, double present) {
    uint64_t b = 0; uint64_t p = 0; uint64_t d = 0; size_t n = 0; size_t v = 0;
    if (integer(bins, &b) == 0 || integer(present, &p) == 0 || p > 1) { return finish(RM_VERIFY_INVALID_INPUT, 0); }
    /* Decimal UTF-8 digits preserve every uint64 distance from a worksheet. */
    const uint8_t *a = utf8(distance, 1, &n);
    if (p != 0) {
        if (a == NULL || n == 0) { return finish(RM_VERIFY_FORMAT, 0); }
        for (size_t i = 0; i < n; ++i) {
            if (a[i] < '0' || a[i] > '9' || d > (UINT64_MAX - (uint64_t)(a[i] - '0')) / 10) { return finish(RM_VERIFY_FORMAT, 0); }
            d = d * 10 + (uint64_t)(a[i] - '0');
        }
    }
    int32_t c = rm_verify_error_bin((size_t)b, d, (int32_t)p, &v, NULL);
    return finish(c, (double)v);
}
XLL_EXPORT XLOPER12 *WINAPI xll_x_bin(XLOPER12 *arg, double bins, double x);
XLOPER12 *WINAPI xll_x_bin(XLOPER12 *arg, double bins, double x) {
    size_t n = 0; uint64_t b = 0; uint64_t kind = 0; RmVerifyXBin v = {0};
    const double *a = slice(arg, 0, &n);
    if (a == NULL || n != 3 || integer(a[0], &kind) == 0 || kind > 1 || integer(bins, &b) == 0) { return finish(RM_VERIFY_INVALID_INPUT, 0); }
    RmVerifyAxis axis = {(int32_t)kind, a[1], a[2]};
    int32_t c = rm_verify_x_bin(&axis, (size_t)b, x, &v, NULL);
    return multiple(c, (double[]){(double)v.kind, (double)v.index}, 2);
}
#define fixed_version(name)
#define repr_writer(name)
#define expect_text(name)
#define bin_error(name)
#define bin_input(name)
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_fixed_version "Q$"
#define ARGS_fixed_version ""
#define TYPE_repr_writer "QB$"
#define ARGS_repr_writer "x"
#define TYPE_expect_text "QQ$"
#define ARGS_expect_text "text"
#define TYPE_bin_error "QBQB$"
#define ARGS_bin_error "bins,distance,present"
#define TYPE_bin_input "QQBB$"
#define ARGS_bin_input "axis,bins,x"
#define TYPE_unary_tag "QB$"
#define TYPE_binary_tag "QBB$"
#define TYPE_binary_num "QBB$"
#define ARGS_unary_tag "x"
#define ARGS_binary_tag "expected,got"
#define ARGS_binary_num "expected,got"
#define TYPE_unary_num "QB$"
#define ARGS_unary_num "x"
#define TYPE_binary_distance "QBB$"
#define ARGS_binary_distance "a,b"
#define TYPE_text_f64 "QQ$"
#define ARGS_text_f64 "text"
#define TYPE_text_f32 "QQ$"
#define ARGS_text_f32 "text"
#define TYPE_text_table "QQ$"
#define ARGS_text_table "text"
#define TYPE_text_file "QQ$"
#define ARGS_text_file "path"
#define TYPE_pair_ulp "QQQ$"
#define ARGS_pair_ulp "oracle,got"
#define TYPE_pair_abs "QQQ$"
#define ARGS_pair_abs "expected,got"
#define TYPE_pair_growth "QQQ$"
#define ARGS_pair_growth "sizes,errors"
#define TYPE_pair_distance "QQQ$"
#define ARGS_pair_distance "expected,got"
#define TYPE_pair_num "QQQ$"
#define ARGS_pair_num "expected,got"
#define TYPE_vector_num "QQ$"
#define ARGS_vector_num "x"
#define TYPE_tier_check "QQBB$"
#define ARGS_tier_check "tolerance,expected,got"
#define TYPE_tier_first "QQBB$"
#define ARGS_tier_first "tiers,expected,got"
#define TYPE_summary "QQ$"
#define ARGS_summary "score"
#define TYPE_markdown "QQQ$"
#define ARGS_markdown "title,score"
#define TYPE_hist_merge "QQQ$"
#define ARGS_hist_merge "into,from"
#define TYPE_hist_total "QQ$"
#define ARGS_hist_total "hist"
#define TYPE_hist_quantile "QQBB$"
#define ARGS_hist_quantile "hist,num,den"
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
