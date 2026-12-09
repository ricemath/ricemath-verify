/* C99 ABI and value checks against the generated interface and oracle cases. */
#include "ricemath_verify.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;

static void check(int passed, const char *name)
{
    ++checks;
    if (!passed) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)
#define OFFSET(type, field, offset) CHECK(offsetof(type, field) == (offset))
#define SIZE(type, size) CHECK(sizeof(type) == (size))
#define API_(name, suffix) rm_verify_##name##suffix
#define API(name, suffix) API_(name, suffix)

/* Check every field, including unused numbers and terminated text tails. */
static void detail_is(const RmVerifyErrorDetail *actual, int32_t code,
                      const char *field, const char *reason, uint32_t set,
                      uint64_t index)
{
    RmVerifyErrorDetail expected = {0};
    expected.code = code;
    expected.set = set;
    expected.index = index;
    memcpy(expected.field, field, strlen(field));
    memcpy(expected.reason, reason, strlen(reason));
    CHECK(actual->code == expected.code);
    CHECK(actual->set == expected.set);
    CHECK(actual->expected == 0);
    CHECK(actual->found == 0);
    CHECK(actual->index == expected.index);
    CHECK(actual->expected_value == 0.0);
    CHECK(actual->found_value == 0.0);
    CHECK(memcmp(actual->field, expected.field, sizeof(expected.field)) == 0);
    CHECK(memcmp(actual->reason, expected.reason, sizeof(expected.reason)) == 0);
}
#define OK(call) do { \
    memset(&detail, 0x7f, sizeof(detail)); \
    CHECK((call) == RM_VERIFY_OK); \
    detail_is(&detail, 0, "", "", 0, 0); \
} while (0)
#define BAD(call, code, field, reason, set, index) do { \
    memset(&detail, 0x7f, sizeof(detail)); \
    CHECK((call) == (code)); \
    detail_is(&detail, code, field, reason, set, index); \
} while (0)

/* Given C mirrors, when compiled, then sizes and all offsets match the ABI. */
static void common_layouts(void)
{
    SIZE(RmVerifyErrorDetail, 208);
    OFFSET(RmVerifyErrorDetail, code, 0);
    OFFSET(RmVerifyErrorDetail, set, 4);
    OFFSET(RmVerifyErrorDetail, expected, 8);
    OFFSET(RmVerifyErrorDetail, found, 16);
    OFFSET(RmVerifyErrorDetail, index, 24);
    OFFSET(RmVerifyErrorDetail, expected_value, 32);
    OFFSET(RmVerifyErrorDetail, found_value, 40);
    OFFSET(RmVerifyErrorDetail, field, 48);
    OFFSET(RmVerifyErrorDetail, reason, 80);
    SIZE(RmVerifyUlpMaximum, 16);
    OFFSET(RmVerifyUlpMaximum, value, 0);
    OFFSET(RmVerifyUlpMaximum, index, 8);
    SIZE(RmVerifyTier, 16);
    OFFSET(RmVerifyTier, value, 0);
    OFFSET(RmVerifyTier, present, 8);
    SIZE(RmVerifyDistanceMaximum, 16);
    OFFSET(RmVerifyDistanceMaximum, value, 0);
    OFFSET(RmVerifyDistanceMaximum, index, 8);
    SIZE(RmVerifyTable, 24);
    OFFSET(RmVerifyTable, columns, 0);
    OFFSET(RmVerifyTable, header, 8);
    OFFSET(RmVerifyTable, records, 16);
}

struct Output {
    uint8_t bytes[2048];
    size_t len;
};

static int32_t collect(void *ctx, const uint8_t *bytes, size_t len)
{
    struct Output *out = ctx;
    if (len > sizeof(out->bytes) - out->len) {
        return 1;
    }
    memcpy(out->bytes + out->len, bytes, len);
    out->len += len;
    return 0;
}

static int32_t reject(void *ctx, const uint8_t *bytes, size_t len)
{
    (void)ctx;
    (void)bytes;
    (void)len;
    return 1;
}

/* One definition exercises the same contract for both precisions. */
#define PRECISION(T, S, PARSE, TOL, GROWTH, MAXIMUM, CASE, SCORE, TS, AS, RS, CS, SS) \
static void layouts##S(void) \
{ \
    SIZE(TOL, TS); OFFSET(TOL, kind, 0); OFFSET(TOL, abs, AS); \
    OFFSET(TOL, rel, RS); OFFSET(TOL, ulps, (TS) - 8); \
    SIZE(GROWTH, 2 * sizeof(T)); OFFSET(GROWTH, exponent, 0); \
    OFFSET(GROWTH, intercept, sizeof(T)); \
    SIZE(MAXIMUM, 16); OFFSET(MAXIMUM, value, 0); OFFSET(MAXIMUM, index, 8); \
    SIZE(CASE, CS); OFFSET(CASE, index, 0); OFFSET(CASE, input, 8); \
    OFFSET(CASE, expected, 16); OFFSET(CASE, got, 16 + sizeof(T)); \
    SIZE(SCORE, SS); OFFSET(SCORE, tiers, 0); OFFSET(SCORE, axis, (size_t)3 * (TS)); \
    OFFSET(SCORE, lo, (SS) - 32); OFFSET(SCORE, hi, (SS) - 24); \
    OFFSET(SCORE, cases, (SS) - 16); OFFSET(SCORE, len, (SS) - 8); \
} \
static void scalars##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    T out = 42; \
    double fractional = 42; \
    int32_t tag = -1; \
    int32_t present = -1; \
    uint64_t distance = 42; \
    OK(API(class, S)(0, &tag, &detail)); CHECK(tag == 5); \
    OK(API(class_match, S)(1, 1, &tag, &detail)); CHECK(tag == 1); \
    OK(API(abs_error, S)(1, 1, &out, &detail)); CHECK(out == 0); \
    OK(API(rel_error, S)(1, 1, &out, &detail)); CHECK(out == 0); \
    OK(API(ulp_distance, S)(1, 1, &distance, &present, &detail)); \
    CHECK(distance == 0 && present == 1); \
    OK(API(ulp_size, S)(0, &out, &detail)); \
    CHECK(out == (T)(sizeof(T) == sizeof(double) ? 0x1p-1074 : 0x1p-149)); \
    OK(PARSE((const uint8_t *)"0", 1, &out, &detail)); CHECK(out == 0); \
    OK(API(ulp_error, S)(1, 1, &fractional, &detail)); CHECK(fractional == 0); \
    OK(API(signed_ulp_error, S)(1, 1, &fractional, &detail)); CHECK(fractional == 0); \
    OK(API(ulp_distance, S)(NAN, 1, &distance, &present, &detail)); \
    CHECK(distance == 0 && present == 0); \
} \
static void scalar_errors##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    T out = 42; \
    double fractional = 42; \
    int32_t tag = -1; \
    int32_t present = 99; \
    uint64_t distance = 99; \
    BAD(API(ulp_distance, S)(1, 1, NULL, &present, &detail), \
        773, "out", "the pointer is null", 0, 0); CHECK(present == 99); \
    distance = 99; \
    BAD(API(ulp_distance, S)(1, 1, &distance, NULL, &detail), \
        1029, "present", "the pointer is null", 0, 0); CHECK(distance == 99); \
    CHECK(API(class, S)(0, &tag, NULL) == 0); CHECK(tag == 5); \
    CHECK(API(class, S)(0, NULL, NULL) == 517); \
    out = 42; \
    BAD(API(abs_error, S)(NAN, 1, &out, &detail), \
        257, "expected", "must be finite", 0, 0); CHECK(out == 42); \
    BAD(API(ulp_size, S)(INFINITY, &out, &detail), \
        257, "x", "must be finite", 0, 0); CHECK(out == 42); \
    BAD(PARSE((const uint8_t *)"", 0, &out, &detail), \
        257, "text", (sizeof(T) == sizeof(double) ? "invalid f64 text" : "invalid f32 text"), 0, 0); CHECK(out == 42); \
    BAD(API(ulp_error, S)(INFINITY, 1, &fractional, &detail), \
        257, "oracle", "must be finite", 0, 0); \
} \
static void vectors##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    const T x[] = {1}; \
    const double oracle[] = {1}; \
    T out = 42; \
    MAXIMUM maximum = {42, 99}; \
    RmVerifyUlpMaximum fractional = {42, 99}; \
    RmVerifyDistanceMaximum distance = {42, 99}; \
    OK(API(l2_norm, S)(x, 1, &out, &detail)); CHECK(out == 1); \
    OK(API(l1_norm, S)(x, 1, &out, &detail)); CHECK(out == 1); \
    OK(API(rel_l2_error, S)(x, 1, x, 1, &out, &detail)); CHECK(out == 0); \
    OK(API(rel_l1_error, S)(x, 1, x, 1, &out, &detail)); CHECK(out == 0); \
    OK(API(rel_max_error, S)(x, 1, x, 1, &out, &detail)); CHECK(out == 0); \
    OK(API(max_abs_error, S)(x, 1, x, 1, &maximum, &detail)); \
    CHECK(maximum.value == 0 && maximum.index == 0); \
    OK(API(max_ulp_distance, S)(x, 1, x, 1, &distance, &detail)); \
    CHECK(distance.value == 0 && distance.index == 0); \
    OK(API(max_ulp_error, S)(oracle, 1, x, 1, &fractional, &detail)); \
    CHECK(fractional.value == 0 && fractional.index == 0); \
    out = 42; \
    BAD(API(l2_norm, S)(x, 0, &out, &detail), \
        257, "x", "must not be empty", 0, 0); CHECK(out == 42); \
} \
static void tolerances##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    T out = 42; \
    int32_t passed = -1; \
    TOL tolerance = {1, 0, 0, 0}; \
    RmVerifyTier tier = {99, -1}; \
    OK(API(check, S)(&tolerance, 1, 1, &passed, &detail)); CHECK(passed == 1); \
    OK(API(first_passing, S)(&tolerance, 1, 1, 1, &tier, &detail)); \
    CHECK(tier.value == 0 && tier.present == 1); \
    OK(API(min_abs, S)(1, 1, &out, &detail)); CHECK(out == 0); \
    OK(API(min_rel, S)(1, 1, &out, &detail)); CHECK(out == 0); \
    tolerance.kind = 99; passed = -1; \
    BAD(API(check, S)(&tolerance, 1, 1, &passed, &detail), \
        257, "tolerance", "unknown tolerance kind", 0, 0); CHECK(passed == -1); \
} \
static void text##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    RmVerifyTable table = {99, 99, 99}; \
    static uint8_t buffer[125653]; \
    const uint8_t path[] = "tests/fixtures/values.tsv"; \
    const uint8_t input[] = "a\r\nb1\r\n"; \
    size_t len = 99; \
    OK(API(parse_table, S)(input, sizeof(input) - 1, &table, &detail)); \
    CHECK(table.columns == 1 && table.header == 0 && table.records == 1); \
    OK(API(read_file, S)(path, sizeof(path) - 1, buffer, sizeof(buffer), &len, &detail)); \
    CHECK(len == 125652); \
    CHECK(memcmp(buffer, "#", 1) == 0); \
    BAD(API(parse_table, S)(input, 0, &table, &detail), \
        3, "", "missing column line", RM_VERIFY_DETAIL_INDEX, 1); \
    CHECK(table.columns == 1 && table.header == 0 && table.records == 1); \
    buffer[0] = 42; len = 99; \
    BAD(API(read_file, S)(path, sizeof(path) - 1, buffer, 0, &len, &detail), \
        1025, "capacity", "buffer is too small", 0, 0); \
    CHECK(buffer[0] == 42 && len == 99); \
} \
static void writers##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    CASE dummy = {0, 0, 0, 0}; \
    SCORE score = {{{1, 0, 0, 0}, {1, 0, 0, 4}, {0, (T)1e-12, (T)1e-6, 0}}, \
                   0, 0, 1, &dummy, 0}; \
    struct Output output = {{0}, 0}; \
    size_t len = 99; \
    OK(API(write_summary, S)(collect, &output, &score, &len, &detail)); \
    CHECK(len == output.len && len == strlen(summary)); \
    CHECK(memcmp(output.bytes, summary, output.len) == 0); \
    output.len = 0; \
    OK(API(write_markdown, S)(collect, &output, (const uint8_t *)"title", 5, \
                              &score, &len, &detail)); \
    CHECK(len == output.len && len > 0); \
    CHECK(memcmp(output.bytes, "## title\n", 9) == 0); \
    len = 99; \
    BAD(API(write_summary, S)(reject, NULL, &score, &len, &detail), \
        4, "", "the writer failed", 0, 0); CHECK(len == 99); \
    BAD(API(write_markdown, S)(reject, NULL, (const uint8_t *)"title", 5, \
                               &score, &len, &detail), \
        4, "", "the writer failed", 0, 0); CHECK(len == 99); \
} \
static void growth##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    T sizes[20]; \
    T errors[20]; \
    T size = 1; \
    GROWTH fit = {42, 99}; \
    size_t i; \
    for (i = 0; i < 20; ++i) { sizes[i] = size; errors[i] = (T)0.125; size *= 2; } \
    OK(API(growth_fit, S)(sizes, 20, errors, 20, &fit, &detail)); \
    CHECK(fit.exponent == 0 && fit.intercept == -3); \
    fit.exponent = 42; fit.intercept = 99; \
    BAD(API(growth_fit, S)(sizes, 0, errors, 0, &fit, &detail), \
        257, "sizes", "need at least two finite positive sizes", 0, 0); \
    CHECK(fit.exponent == 42 && fit.intercept == 99); \
}

/* Given core examples, when each new C alias runs, then values and error codes agree. */
#define FIELD_HISTOGRAM(S, REPR) \
static void field_histogram##S(void) \
{ \
    RmVerifyErrorDetail detail; \
    RmVerifyExpect expect = {0}; \
    RmVerifyText items[2]; \
    RmVerifyAxis axis = {0, 0, 8}; \
    RmVerifyXBin bin = {0, 99}; \
    struct Output output = {{0}, 0}; \
    size_t out = 99; \
    OK(API(parse_expect, S)((const uint8_t *)"Format:12", 9, &expect, &detail)); \
    CHECK(expect.kind == 3 && expect.line == 12); \
    CHECK(API(parse_expect, S)((const uint8_t *)"bad", 3, &expect, &detail) == 257); \
    OK(API(list, S)((const uint8_t *)"a,b", 3, 44, items, 2, &out, &detail)); \
    CHECK(out == 2 && items[0].len == 1 && items[1].len == 1); \
    CHECK(memcmp(items[0].data, "a", 1) == 0 && memcmp(items[1].data, "b", 1) == 0); \
    CHECK(API(list, S)((const uint8_t *)"a,,b", 4, 44, items, 2, &out, &detail) == 257); \
    OK(API(x_bin, S)(&axis, 4, 5, &bin, &detail)); CHECK(bin.kind == 0 && bin.index == 2); \
    CHECK(API(x_bin, S)(&axis, 0, 5, &bin, &detail) == 513); \
    OK(API(error_bin, S)(8, 4, 1, &out, &detail)); CHECK(out == 3); \
    CHECK(API(error_bin, S)(0, 4, 1, &out, &detail) == 257); \
    OK(REPR(collect, &output, -0.0, &out, &detail)); \
    CHECK(out == 4 && memcmp(output.bytes, "-0.0", 4) == 0); \
    CHECK(REPR(reject, NULL, 1, &out, &detail) == 4); \
}
FIELD_HISTOGRAM(, rm_verify_write_repr_f64)
FIELD_HISTOGRAM(_f32, rm_verify_write_repr_f32)

/* Empty-score expected text from tests/fixtures/exact.tsv (write_summary). */
static const char summary[] =
    "cases=0;passed=0,0,0;failed=0;class=0;unscored=0;max_ulps=-;max_abs=-;"
    "cells=-;under=0;over=0;nan=0";

PRECISION(double, , rm_verify_parse_f64, RmVerifyTolerance, RmVerifyGrowth,
          RmVerifyAbsMaximum, RmVerifyCase, RmVerifyScore, 32, 8, 16, 32, 136)
PRECISION(float, _f32, rm_verify_parse_f32, RmVerifyTolerance_f32, RmVerifyGrowth_f32,
          RmVerifyAbsMaximum_f32, RmVerifyCase_f32, RmVerifyScore_f32, 24, 4, 8, 24, 112)

/* Given either precision, when exports run, then values, codes and details agree. */
int main(void)
{
    field_histogram(); field_histogram_f32();
    common_layouts(); layouts(); layouts_f32();
    scalars(); scalars_f32();
    scalar_errors(); scalar_errors_f32();
    vectors(); vectors_f32();
    tolerances(); tolerances_f32();
    text(); text_f32();
    writers(); writers_f32();
    growth(); growth_f32();
    CHECK(rm_verify_error_kind(773) == RM_VERIFY_NULL_POINTER);
    CHECK(strcmp(rm_verify_error_kind_name(773), "null_pointer") == 0);
    CHECK(strcmp(rm_verify_error_kind_name(255), "unknown") == 0);
    CHECK(strcmp(rm_verify_version(), "0.1.1") == 0);
    printf("%u checks\n", checks);
    return failed;
}
