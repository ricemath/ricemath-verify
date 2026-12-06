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
static const XLOPER12 *invoke(HMODULE module, unsigned f, double *a, size_t n) {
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
    case 0: case 5: LOAD(one, symbol); return one(a[0]);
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
static int matches(const XLOPER12 *v, double *expected, size_t n, int status, unsigned f) {
    if (f == 4 && status == 0) {
        if (n != 2) { return 0; }
        if (expected[1] == 0) { status = RM_VERIFY_NO_VALUE; }
        else { uint64_t bits = 0; memcpy(&bits, expected, sizeof(bits)); expected[0] = (double)bits; n = 1; }
    }
    if (f == 25 && status == 0 && n == 2) { uint64_t bits = 0; memcpy(&bits, expected, sizeof(bits)); expected[0] = (double)bits; }
    if (v == NULL) { return 0; }
    if (status != 0) { int kind = status & 255; return v->xltype == xltypeErr && v->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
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
        const XLOPER12 *value = invoke(module, f, a, n); ++count;
        if (matches(value, expected, m, (int)strtol(fields[6], NULL, 10), f) == 0) {
            if (differences++ < 10) { fprintf(stderr, "replay difference: %s %s\n", fields[3], replay_names[f]); }
        }
    }
    check(ferror(file) == 0 && ended != 0 && end_count == total && count != 0); check(fclose(file) == 0); check(differences == 0);
    printf("XLL replay: %u rows, %u skipped (f32 or unregistered), %u differences\n", count, skipped, differences);
    return failures;
}
const char *replay_name(size_t index) { return index < sizeof(replay_names) / sizeof(replay_names[0]) ? replay_names[index] : NULL; }
