/* Given the results file, replay every registered UDF row through its exported symbol. */
#include "xll_abi.h"
#include "replay.h"
#include "ricemath_verify.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>

static unsigned failures;
static void check(int ok) { if (ok == 0) { ++failures; } }
/* memcpy preserves function-pointer representation without incompatible casts. */
static void load(HMODULE module, const char *symbol, void *destination, size_t size) {
    FARPROC address = GetProcAddress(module, symbol);
    if (address == NULL || size != sizeof(address)) { exit(EXIT_FAILURE); }
    memcpy(destination, (const void *)&address, size);
}
#define LOAD(variable, symbol) load(module, symbol, (void *)&(variable), sizeof(variable))
static const char *const replay_names[] = {
    "class", "class_match", "abs_error", "rel_error", "ulp_distance", "ulp_size", "parse_f64", "ulp_error", "signed_ulp_error", "max_ulp_error", "parse_table", "read_file", "check", "first_passing", "min_abs", "min_rel", "growth_fit", "write_summary", "write_markdown", "l2_norm", "l1_norm", "rel_l2_error", "rel_max_error", "max_abs_error", "rel_l1_error", "max_ulp_distance", "list", "parse_expect", "parse_f32", "write_repr_f64", "error_bin", "x_bin", "write_repr_f32", "merge_histograms", "histogram_total", "error_quantile"
};
static size_t slots(char *s, double *out, size_t capacity) {
    if (strcmp(s, "-") == 0) { return 0; }
    size_t n = 0; char *context = NULL;
    for (const char *p = strtok_r(s, ",", &context); p != NULL; p = strtok_r(NULL, ",", &context)) {
        char *end = NULL; unsigned long long bits = strtoull(p, &end, 16);
        if (strlen(p) != 16 || end == NULL || *end != '\0' || n == capacity) { exit(EXIT_FAILURE); }
        uint64_t value = (uint64_t)bits; memcpy(&out[n++], &value, sizeof(value));
    }
    return n;
}
static XLOPER12 range(const double *a, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = a[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static int unpack_hist_row(const double *src, size_t max_len, double *dst, size_t *out_len, size_t *consumed) {
    if (max_len < 4) { return -1; }
    size_t count = (size_t)src[3];
    if (4 + 3 * count > max_len) { return -1; }
    dst[0] = src[0]; dst[1] = src[1]; dst[2] = src[2];
    for (size_t i = 0; i < count; ++i) {
        size_t s = 4 + 3 * i; size_t d = 3 + 3 * i; uint64_t bits = 0;
        memcpy(&bits, &src[s + 1], sizeof(bits));
        if (src[s + 2] != 0 && (double)bits >= 18446744073709551616.0) { return 0; }
        dst[d] = src[s]; dst[d + 1] = (double)bits; dst[d + 2] = src[s + 2];
    }
    *out_len = 3 + 3 * count; *consumed = 4 + 3 * count; return 1;
}
static const XLOPER12 *invoke_hist(HMODULE module, unsigned f, const double *a, size_t n, int *skipped) {
    static double h0[1048576];
    static XLOPER12 cells0[1048576];
    static XLOPER12 left;
    size_t n0 = 0; size_t c0 = 0;
    if (f == 33) {
        static double h1[1048576];
        static XLOPER12 cells1[1048576];
        static XLOPER12 right;
        size_t n1 = 0; size_t c1 = 0;
        int r0 = unpack_hist_row(a, n, h0, &n0, &c0);
        int r1 = r0 == 1 ? unpack_hist_row(a + c0, n - c0, h1, &n1, &c1) : r0;
        if (r1 == 0) { *skipped = 1; return NULL; }
        if (r1 < 0) { exit(EXIT_FAILURE); }
        left = range(h0, n0, cells0); right = range(h1, n1, cells1);
        XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *); LOAD(fn, "xll_merge_histograms"); return fn(&left, &right);
    }
    if (f == 34) {
        int r0 = unpack_hist_row(a, n, h0, &n0, &c0);
        if (r0 == 0) { *skipped = 1; return NULL; }
        if (r0 < 0) { exit(EXIT_FAILURE); }
        left = range(h0, n0, cells0);
        XLOPER12 *(WINAPI *fn)(XLOPER12 *); LOAD(fn, "xll_histogram_total"); return fn(&left);
    }
    if (n < 2) { exit(EXIT_FAILURE); }
    uint64_t qn = 0; uint64_t qd = 0; memcpy(&qn, &a[0], sizeof(qn)); memcpy(&qd, &a[1], sizeof(qd));
    if ((double)qn >= 18446744073709551616.0 || (double)qd >= 18446744073709551616.0) { *skipped = 1; return NULL; }
    int r0 = unpack_hist_row(a + 2, n - 2, h0, &n0, &c0);
    if (r0 == 0) { *skipped = 1; return NULL; }
    if (r0 < 0) { exit(EXIT_FAILURE); }
    left = range(h0, n0, cells0);
    XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); LOAD(fn, "xll_error_quantile"); return fn(&left, (double)qn, (double)qd);
}
static const XLOPER12 *invoke(HMODULE module, unsigned f, double *a, size_t n, int *skipped) {
    if (f >= 33 && f <= 35) { return invoke_hist(module, f, a, n, skipped); }
    size_t start = n; size_t stop = n;
    if (f == 12) { start = 0; stop = 4; }
    if (f == 13) { start = 2; }
    if (f == 17) { start = 0; stop = 12; }
    if (f == 18) { start = (size_t)a[0] + 1; stop = start + 12; }
    for (size_t i = start; i < stop; i += 4) { uint64_t bits = 0; memcpy(&bits, &a[i+3], sizeof(bits)); a[i+3] = (double)bits; }
    static XLOPER12 cells[1048576]; static XLOPER12 left; static XLOPER12 right; left = range(a, n, cells); right = (XLOPER12){0};
    char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", replay_names[f]);
    XLOPER12 *(WINAPI *one)(double); XLOPER12 *(WINAPI *two)(double, double);
    XLOPER12 *(WINAPI *slice)(XLOPER12 *); XLOPER12 *(WINAPI *pair)(XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *tier)(XLOPER12 *, double, double);
    switch (f) {
    case 30: {
        uint64_t bits = 0; memcpy(&bits, &a[1], sizeof(bits));
        char digits[32]; (void)snprintf(digits, sizeof(digits), "%llu", (unsigned long long)bits);
        double codes[32] = {0}; size_t len = strlen(digits);
        for (size_t i = 0; i < len; ++i) { codes[i] = (double)(unsigned char)digits[i]; }
        left = range(codes, len, cells);
        XLOPER12 *(WINAPI *error_fn)(double, XLOPER12 *, double);
        LOAD(error_fn, symbol); return error_fn(a[0], &left, a[2]);
    }
    case 31: left = range(a, 3, cells); LOAD(tier, symbol); return tier(&left, a[3], a[4]);
    case 0: case 5: case 29: LOAD(one, symbol); return one(a[0]);
    case 1: case 2: case 3: case 4: case 7: case 8: case 14: case 15: LOAD(two, symbol); return two(a[0], a[1]);
    case 9: case 16: case 21: case 22: case 23: case 24: case 25: {
        size_t k = (size_t)a[0]; if (k > n - 1) { exit(EXIT_FAILURE); }
        left = range(a + 1, k, cells); right = range(a + 1 + k, n - 1 - k, cells + k);
        LOAD(pair, symbol); return pair(&left, &right);
    }
    case 12: left = range(a, 4, cells); LOAD(tier, symbol); return tier(&left, a[4], a[5]);
    case 13: left = range(a + 2, n - 2, cells); LOAD(tier, symbol); return tier(&left, a[0], a[1]);
    case 18: {
        size_t k = (size_t)a[0]; if (k > n - 1) { exit(EXIT_FAILURE); }
        left = range(a + 1, k, cells); right = range(a + 1 + k, n - 1 - k, cells + k);
        LOAD(pair, symbol); return pair(&left, &right);
    }
    default: LOAD(slice, symbol); return slice(&left);
    }
}
static int same_number(const XLOPER12 *v, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &v->val.num, sizeof(actual_bits)); memcpy(&expected_bits, &expected, sizeof(expected_bits));
    return v->xltype == xltypeNum && actual_bits == expected_bits;
}
static int same_values(const XLOPER12 *v, const double *expected, size_t n) {
    const XLOPER12 *values = v;
    if (v->xltype == xltypeMulti) { if (v->val.array.rows != 1 || v->val.array.columns != (int32_t)n) { return 0; } values = v->val.array.lparray; }
    else if (n != 1) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (same_number(&values[i], expected[i]) == 0) { return 0; } }
    return 1;
}
static int matches_hist(const XLOPER12 *v, const double *expected, size_t n) {
    if (v == NULL || v->xltype != xltypeMulti || v->val.array.rows != 1 || v->val.array.columns != 35 || n != 32) { return 0; }
    for (size_t i = 0; i < 32; ++i) {
        uint64_t bits = 0; memcpy(&bits, &expected[i], sizeof(bits));
        if (same_number(&v->val.array.lparray[i], (double)bits) == 0) { return 0; }
    }
    return 1;
}
static int matches_expect(const XLOPER12 *v, const double *expected, size_t n) {
    if (v == NULL || v->xltype != xltypeMulti) { return 0; }
        const XLOPER12 *cells = v->val.array.lparray;
        if (v->val.array.columns < 2 || n == 0 || same_number(cells, expected[0]) == 0) { return 0; }
        if (expected[0] == 2) {
            if (v->val.array.columns != (int32_t)(n + 1)) { return 0; }
            for (size_t i = 1; i < n; ++i) { if (same_number(cells + i + 1, expected[i]) == 0) { return 0; } }
            return 1;
        }
        return n == 1 || (n == 2 && same_number(cells + 1, expected[1]) != 0);
}
static int matches_error(const XLOPER12 *v, int status) {
    int kind = status & 255;
    return v->xltype == xltypeErr && v->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
}
static int matches(const XLOPER12 *v, double *expected, size_t n, int status, unsigned f) {
    if (f == 4 && status == 0) {
        if (n != 2) { return 0; }
        if (expected[1] == 0) { status = RM_VERIFY_NO_VALUE; }
        else { uint64_t bits = 0; memcpy(&bits, expected, sizeof(bits)); expected[0] = (double)bits; n = 1; }
    }
    if (f == 27 && status == 0) { return matches_expect(v, expected, n); }
    if (f == 33 && status == 0) { return matches_hist(v, expected, n); }
    if (((f == 25 && n == 2) || (f == 34 && n == 1)) && status == 0) { uint64_t bits = 0; memcpy(&bits, expected, sizeof(bits)); expected[0] = (double)bits; }
    if (v == NULL) { return 0; }
    if (status != 0) { return matches_error(v, status); }
    return same_values(v, expected, n);
}
static size_t columns_of(char *line, char **fields) {
    size_t n = 0; char *context = NULL;
    for (char *p = strtok_r(line, "\t\r\n", &context); p != NULL && n < 8; p = strtok_r(NULL, "\t\r\n", &context)) { fields[n++] = p; }
    return n;
}
static int skip_row(HMODULE module, const char *symbol, const char *type, unsigned f) {
    return (strcmp(type, "f32") == 0 && f != 28) || GetProcAddress(module, symbol) == NULL;
}
static void report_diff(unsigned *differences, const char *id, unsigned f) {
    if ((*differences)++ < 10) { fprintf(stderr, "replay difference: %s %s\n", id, replay_names[f]); }
}
/* Given a transcript, replay every registered f64/untyped row and validate END. */
unsigned replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { fprintf(stderr, "missing results: %s\n", path); ++failures; return failures; }
    static char line[25165824]; static double a[1048576]; static double expected[1048576];
    unsigned total = 0; unsigned count = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end_count = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (ended != 0) { ++failures; break; }
        if (strncmp(line, "END ", 4) == 0) { end_count = (unsigned)strtoul(line + 4, NULL, 10); ended = 1; continue; }
        char *fields[8]; size_t columns = columns_of(line, fields);
        if (columns != 8 || strcmp(fields[0], "R") != 0) { ++failures; break; }
        ++total; unsigned f = (unsigned)strtoul(fields[2], NULL, 10);
        if (f >= sizeof(replay_names) / sizeof(replay_names[0])) { ++failures; break; }
        char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", replay_names[f]);
        if (skip_row(module, symbol, fields[1], f) != 0) { ++skipped; continue; }
        size_t n = slots(fields[4], a, sizeof(a) / sizeof(a[0])); size_t m = slots(fields[5], expected, sizeof(expected) / sizeof(expected[0]));
        int row_skipped = 0;
        const XLOPER12 *value = invoke(module, f, a, n, &row_skipped);
        if (row_skipped != 0) { ++skipped; continue; }
        ++count;
        if (matches(value, expected, m, (int)strtol(fields[6], NULL, 10), f) == 0) {
            report_diff(&differences, fields[3], f);
        }
    }
    check(ferror(file) == 0 && ended != 0 && end_count == total && count != 0); check(fclose(file) == 0); check(differences == 0);
    printf("XLL replay: %u rows, %u skipped (f32 or unregistered), %u differences\n", count, skipped, differences);
    return failures;
}
const char *replay_name(size_t index) { return index < sizeof(replay_names) / sizeof(replay_names[0]) ? replay_names[index] : NULL; }
