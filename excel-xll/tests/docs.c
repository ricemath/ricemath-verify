/* Given exported UDFs, compare their example output with the document verbatim. */
#include "xll_abi.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
/* memcpy preserves function-pointer representation without incompatible casts. */
static void docs_load(HMODULE module, const char *symbol, void *destination, size_t size) {
    FARPROC address = GetProcAddress(module, symbol);
    if (address == NULL || size != sizeof(address)) { exit(EXIT_FAILURE); }
    memcpy(destination, (const void *)&address, size);
}
#define LOAD(variable, symbol) docs_load(module, symbol, (void *)&(variable), sizeof(variable))
static int docs_number(char *line, size_t capacity, const char *formula, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        fprintf(stderr, "XLL example: %s did not return a number\n", formula); return 0;
    }
    int n = snprintf(line, capacity, "%s = %.12g", formula, value->val.num);
    return n >= 0 && (size_t)n < capacity;
}
static int docs_example(HMODULE module, char lines[4][160]) {
    XLOPER12 *(WINAPI *binary)(double, double);
    XLOPER12 *(WINAPI *unary)(double);
    XLOPER12 *(WINAPI *vector)(XLOPER12 *);
    LOAD(binary, "xll_abs_error");
    if (docs_number(lines[0], 160, "VERIFY.ABS_ERROR(1, 1.25)", binary(1, 1.25)) == 0) { return 0; }
    LOAD(unary, "xll_ulp_size");
    if (docs_number(lines[1], 160, "VERIFY.ULP_SIZE(1)", unary(1)) == 0) { return 0; }
    XLOPER12 cells[] = {{.val.num = 3, .xltype = xltypeNum}, {.val.num = 4, .xltype = xltypeNum}};
    XLOPER12 range = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    LOAD(vector, "xll_l2_norm");
    if (docs_number(lines[2], 160, "VERIFY.L2_NORM({3, 4})", vector(&range)) == 0) { return 0; }
    LOAD(binary, "xll_rel_error");
    const XLOPER12 *error = binary(0, 1);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) {
        fprintf(stderr, "XLL example: REL_ERROR(0, 1) did not return #NUM!\n"); return 0;
    }
    (void)snprintf(lines[3], 160, "VERIFY.REL_ERROR(0, 1) = #NUM!");
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    return 1;
}
static int docs_line(FILE *file, char *line, size_t capacity, unsigned *number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*number;
    size_t n = strlen(line);
    if (n > 0 && line[n - 1] == '\n') { line[--n] = '\0'; }
    if (n > 0 && line[n - 1] == '\r') { line[n - 1] = '\0'; }
    return 1;
}
static int docs_output(FILE *file, const char *path, unsigned *number, const char *const actual[4]) {
    char line[2048];
    for (size_t i = 0; i < 6; ++i) {
        const char *expected = "```text";
        if (i == 5) { expected = "```"; }
        else if (i > 0) { expected = actual[i - 1]; }
        if (docs_line(file, line, sizeof(line), number) == 0) {
            fprintf(stderr, "%s:%u: missing example line: %s\n", path, *number + 1, expected); return 0;
        }
        if (strcmp(line, expected) != 0) {
            fprintf(stderr, "%s:%u: first differing example line\n  document: %s\n  harness:  %s\n", path, *number, line, expected); return 0;
        }
    }
    return 1;
}
static int docs_names(const char *line, unsigned *documented, const char *const *names, size_t count) {
    for (size_t i = 0; i < count; ++i) {
        char entry[128];
        (void)snprintf(entry, sizeof(entry), "| `%s` |", names[i]);
        if (strncmp(line, entry, strlen(entry)) == 0) { ++documented[i]; }
    }
    return strstr(line, "TODO") == NULL;
}
static const char *const docs_required[] = {
    "64-bit Excel for Windows only", "not signed", "never code-signed",
    "by hand on your computer", "Properties", "Unblock", "SmartScreen", "unsigned add-in",
    "public reference", "No Microsoft SDK file", "size checks", "CC-BY-4.0"
};
static void docs_content(const char *line, unsigned *found) {
    for (size_t i = 0; i < sizeof(docs_required) / sizeof(docs_required[0]); ++i) {
        if (strstr(line, docs_required[i]) != NULL) { found[i] = 1; }
    }
}
unsigned docs_check(HMODULE module, const char *path, const char *const *names, size_t count);
unsigned docs_check(HMODULE module, const char *path, const char *const *names, size_t count) {
    char actual[4][160];
    if (docs_example(module, actual) == 0) { return 1; }
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "XLL document missing: %s\n", path); return 1; }
    unsigned *documented = calloc(count, sizeof(unsigned));
    if (documented == NULL) { (void)fclose(file); return 1; }
    unsigned content[sizeof(docs_required) / sizeof(docs_required[0])] = {0};
    unsigned number = 0; unsigned blocks = 0; unsigned errors = 0;
    char line[2048];
    while (docs_line(file, line, sizeof(line), &number) != 0) {
        docs_content(line, content);
        if (docs_names(line, documented, names, count) == 0) { fprintf(stderr, "%s:%u: unfinished text\n", path, number); ++errors; }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (docs_output(file, path, &number, (const char *const[]){actual[0], actual[1], actual[2], actual[3]}) == 0) { ++errors; break; }
        }
    }
    if (ferror(file) != 0) { ++errors; }
    if (fclose(file) != 0) { ++errors; }
    if (blocks != 1) { fprintf(stderr, "%s: expected one XLL example marker, found %u\n", path, blocks); ++errors; }
    for (size_t i = 0; i < count; ++i) {
        if (documented[i] != 1) { fprintf(stderr, "%s: expected one function row for %s, found %u\n", path, names[i], documented[i]); ++errors; }
    }
    free(documented);
    for (size_t i = 0; i < sizeof(docs_required) / sizeof(docs_required[0]); ++i) {
        if (content[i] == 0) { fprintf(stderr, "%s: missing required guidance: %s\n", path, docs_required[i]); ++errors; }
    }
    return errors;
}
