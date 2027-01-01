/* Copyright (c) 2026 Kevin J. Rice. .Call wrappers of the C library of ricemath-verify. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <errno.h>
#include <limits.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_verify.h"

/* Raise an R error from a failed status. No resource is held at this point. */
static void fail(int32_t status, const RmVerifyErrorDetail *d)
{
    Rf_error("ricemathverify: %s (%s: %s)", rm_verify_error_kind_name(status),
             d->field[0] != '\0' ? d->field : "-", d->reason);
}

static double num(SEXP x)
{
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != 1) {
        Rf_error("ricemathverify: a single number is required");
    }
    return REAL(x)[0];
}

static const double *vec(SEXP x, size_t *len)
{
    if (TYPEOF(x) != REALSXP) {
        Rf_error("ricemathverify: a numeric vector is required");
    }
    *len = (size_t)XLENGTH(x);
    return REAL(x);
}

#define UNARY(NAME, CFN)                                                      \
    static SEXP NAME(SEXP x)                                                  \
    {                                                                         \
        RmVerifyErrorDetail d;                                                \
        double out = 0.0;                                                     \
        int32_t st = CFN(num(x), &out, &d);                                   \
        if (st != RM_VERIFY_OK) { fail(st, &d); }                             \
        return Rf_ScalarReal(out);                                            \
    }
#define BINARY(NAME, CFN)                                                     \
    static SEXP NAME(SEXP a, SEXP b)                                          \
    {                                                                         \
        RmVerifyErrorDetail d;                                                \
        double out = 0.0;                                                     \
        int32_t st = CFN(num(a), num(b), &out, &d);                           \
        if (st != RM_VERIFY_OK) { fail(st, &d); }                             \
        return Rf_ScalarReal(out);                                            \
    }
#define VEC1(NAME, CFN)                                                       \
    static SEXP NAME(SEXP x)                                                  \
    {                                                                         \
        RmVerifyErrorDetail d;                                                \
        double out = 0.0;                                                     \
        size_t n;                                                             \
        const double *p = vec(x, &n);                                         \
        int32_t st = CFN(p, n, &out, &d);                                     \
        if (st != RM_VERIFY_OK) { fail(st, &d); }                             \
        return Rf_ScalarReal(out);                                            \
    }
#define VEC2(NAME, CFN)                                                       \
    static SEXP NAME(SEXP a, SEXP b)                                          \
    {                                                                         \
        RmVerifyErrorDetail d;                                                \
        double out = 0.0;                                                     \
        size_t n, m;                                                          \
        const double *p = vec(a, &n);                                         \
        const double *q = vec(b, &m);                                         \
        int32_t st = CFN(p, n, q, m, &out, &d);                               \
        if (st != RM_VERIFY_OK) { fail(st, &d); }                             \
        return Rf_ScalarReal(out);                                            \
    }

UNARY(r_ulp_size, rm_verify_ulp_size)
BINARY(r_abs_error, rm_verify_abs_error)
BINARY(r_rel_error, rm_verify_rel_error)
BINARY(r_ulp_error, rm_verify_ulp_error)
BINARY(r_signed_ulp_error, rm_verify_signed_ulp_error)
BINARY(r_min_abs, rm_verify_min_abs)
BINARY(r_min_rel, rm_verify_min_rel)
VEC1(r_l2_norm, rm_verify_l2_norm)
VEC1(r_l1_norm, rm_verify_l1_norm)
VEC2(r_rel_l2_error, rm_verify_rel_l2_error)
VEC2(r_rel_max_error, rm_verify_rel_max_error)
VEC2(r_rel_l1_error, rm_verify_rel_l1_error)

static SEXP r_class(SEXP x)
{
    RmVerifyErrorDetail d;
    int32_t out = 0;
    int32_t st = rm_verify_class(num(x), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarInteger(out);
}

static SEXP r_class_match(SEXP a, SEXP b)
{
    RmVerifyErrorDetail d;
    int32_t out = 0;
    int32_t st = rm_verify_class_match(num(a), num(b), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarLogical(out != 0);
}

/* The ULP distance as a double; NA when the library has no distance. */
static SEXP r_ulp_distance(SEXP a, SEXP b)
{
    RmVerifyErrorDetail d;
    uint64_t out = 0;
    int32_t present = 0;
    int32_t st = rm_verify_ulp_distance(num(a), num(b), &out, &present, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    if (present == 0) { return Rf_ScalarReal(NA_REAL); }
    return Rf_ScalarReal((double)out);
}

static SEXP r_parse_f64(SEXP s)
{
    RmVerifyErrorDetail d;
    double out = 0.0;
    if (TYPEOF(s) != STRSXP || XLENGTH(s) != 1 || STRING_ELT(s, 0) == NA_STRING) {
        Rf_error("ricemathverify: a single text is required");
    }
    const char *text = CHAR(STRING_ELT(s, 0));
    int32_t st = rm_verify_parse_f64((const uint8_t *)text, strlen(text), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarReal(out);
}

static SEXP pair(double first, double second)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, 2));
    REAL(r)[0] = first;
    REAL(r)[1] = second;
    UNPROTECT(1);
    return r;
}

/* Result: c(value, index + 1). */
static SEXP r_max_abs_error(SEXP a, SEXP b)
{
    RmVerifyErrorDetail d;
    RmVerifyAbsMaximum out = {0.0, 0};
    size_t n, m;
    const double *p = vec(a, &n);
    const double *q = vec(b, &m);
    int32_t st = rm_verify_max_abs_error(p, n, q, m, &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return pair(out.value, (double)out.index + 1.0);
}

static SEXP r_max_ulp_error(SEXP a, SEXP b)
{
    RmVerifyErrorDetail d;
    RmVerifyUlpMaximum out = {0.0, 0};
    size_t n, m;
    const double *p = vec(a, &n);
    const double *q = vec(b, &m);
    int32_t st = rm_verify_max_ulp_error(p, n, q, m, &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return pair(out.value, (double)out.index + 1.0);
}

static SEXP r_max_ulp_distance(SEXP a, SEXP b)
{
    RmVerifyErrorDetail d;
    RmVerifyDistanceMaximum out = {0, 0};
    size_t n, m;
    const double *p = vec(a, &n);
    const double *q = vec(b, &m);
    int32_t st = rm_verify_max_ulp_distance(p, n, q, m, &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return pair((double)out.value, (double)out.index + 1.0);
}

static SEXP r_growth_fit(SEXP a, SEXP b)
{
    RmVerifyErrorDetail d;
    RmVerifyGrowth out = {0.0, 0.0};
    size_t n, m;
    const double *p = vec(a, &n);
    const double *q = vec(b, &m);
    int32_t st = rm_verify_growth_fit(p, n, q, m, &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return pair(out.exponent, out.intercept);
}

/* Histogram functions. An axis arrives as its kind, lo and hi. Cases arrive as x values and
   ulps texts: decimal integers that keep all 64 bits, or NA for no distance. */
static uint64_t whole(SEXP text)
{
    if (TYPEOF(text) != STRSXP || XLENGTH(text) != 1 || STRING_ELT(text, 0) == NA_STRING) {
        Rf_error("ricemathverify: a single integer text is required");
    }
    const char *s = CHAR(STRING_ELT(text, 0));
    char *end = NULL;
    errno = 0;
    unsigned long long v = strtoull(s, &end, 10);
    if (s[0] == '\0' || s[0] == '-' || *end != '\0' || errno != 0) {
        Rf_error("ricemathverify: an unsigned integer text is required");
    }
    return (uint64_t)v;
}

static RmVerifyAxis axis_of(SEXP kind, SEXP lo, SEXP hi)
{
    if (TYPEOF(kind) != INTSXP || XLENGTH(kind) != 1) {
        Rf_error("ricemathverify: the axis kind must be one integer");
    }
    RmVerifyAxis a = {INTEGER(kind)[0], num(lo), num(hi)};
    return a;
}

static RmVerifyHistCase *cases_of(SEXP x, SEXP ulps, size_t *len)
{
    if (TYPEOF(x) != REALSXP || TYPEOF(ulps) != STRSXP || XLENGTH(x) != XLENGTH(ulps)) {
        Rf_error("ricemathverify: x must be numeric and ulps text of the same length");
    }
    *len = (size_t)XLENGTH(x);
    RmVerifyHistCase *c = (RmVerifyHistCase *)R_alloc(*len + 1, sizeof(RmVerifyHistCase));
    for (size_t i = 0; i < *len; ++i) {
        SEXP u = STRING_ELT(ulps, (R_xlen_t)i);
        c[i].x = REAL(x)[i];
        c[i].present = (u == NA_STRING) ? 0 : 1;
        c[i].ulps = 0;
        if (u != NA_STRING) {
            SEXP one = PROTECT(Rf_ScalarString(u));
            c[i].ulps = whole(one);
            UNPROTECT(1);
        }
    }
    return c;
}

static SEXP r_merge_histograms(SEXP k1, SEXP l1, SEXP h1, SEXP x1, SEXP u1, SEXP k2, SEXP l2,
                               SEXP h2, SEXP x2, SEXP u2)
{
    RmVerifyErrorDetail d;
    uint64_t counts[35] = {0};
    size_t n, m;
    RmVerifyAxis a = axis_of(k1, l1, h1);
    RmVerifyAxis b = axis_of(k2, l2, h2);
    const RmVerifyHistCase *p = cases_of(x1, u1, &n);
    const RmVerifyHistCase *q = cases_of(x2, u2, &m);
    int32_t st = rm_verify_merge_histograms(&a, p, n, &b, q, m, counts, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 35));
    for (int i = 0; i < 35; ++i) { REAL(out)[i] = (double)counts[i]; }
    UNPROTECT(1);
    return out;
}

static SEXP r_histogram_total(SEXP k, SEXP l, SEXP h, SEXP x, SEXP u)
{
    RmVerifyErrorDetail d;
    uint64_t total = 0;
    size_t n;
    RmVerifyAxis a = axis_of(k, l, h);
    const RmVerifyHistCase *p = cases_of(x, u, &n);
    int32_t st = rm_verify_histogram_total(&a, p, n, &total, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    char text[32];
    (void)snprintf(text, sizeof text, "%llu", (unsigned long long)total);
    return Rf_mkString(text);
}

static SEXP r_error_quantile(SEXP k, SEXP l, SEXP h, SEXP x, SEXP u, SEXP num_text, SEXP den_text)
{
    RmVerifyErrorDetail d;
    RmVerifyTier out = {0, 0};
    size_t n;
    RmVerifyAxis a = axis_of(k, l, h);
    const RmVerifyHistCase *p = cases_of(x, u, &n);
    uint64_t numerator = whole(num_text);
    uint64_t denominator = whole(den_text);
    int32_t st = rm_verify_error_quantile(&a, p, n, numerator, denominator, &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarInteger(out.present != 0 ? (int)out.value : NA_INTEGER);
}

/* Shared decoders for the structured R arguments of the C interface. */
static SEXP field(SEXP object, const char *name)
{
    SEXP names = Rf_getAttrib(object, R_NamesSymbol);
    if (TYPEOF(object) != VECSXP || TYPEOF(names) != STRSXP) {
        Rf_error("ricemathverify: a named list is required");
    }
    for (R_xlen_t i = 0; i < XLENGTH(object); ++i) {
        if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) { return VECTOR_ELT(object, i); }
    }
    Rf_error("ricemathverify: missing field %s", name);
    return R_NilValue;
}

static const char *text_of(SEXP s)
{
    if (TYPEOF(s) != STRSXP || XLENGTH(s) != 1 || STRING_ELT(s, 0) == NA_STRING) {
        Rf_error("ricemathverify: a single text is required");
    }
    return Rf_translateCharUTF8(STRING_ELT(s, 0));
}

/* R doubles represent every integer through 2^53 - 1. */
static size_t size_of(SEXP s)
{
    double x = num(s);
    if (!R_FINITE(x) || x < 0 || x > 9007199254740991.0 ||
        (long double)x > (long double)SIZE_MAX || floor(x) != x) {
        Rf_error("ricemathverify: an exactly representable nonnegative size is required");
    }
    return (size_t)x;
}

static RmVerifyTolerance tolerance_of(SEXP s)
{
    SEXP kind = field(s, "kind");
    if (TYPEOF(kind) != INTSXP || XLENGTH(kind) != 1) {
        Rf_error("ricemathverify: the tolerance kind must be one integer");
    }
    RmVerifyTolerance t = {INTEGER(kind)[0], 0.0, 0.0, 0};
    if (t.kind == 0) {
        t.abs = num(field(s, "abs"));
        t.rel = num(field(s, "rel"));
    } else if (t.kind == 1) {
        t.ulps = whole(field(s, "ulps"));
    }
    return t;
}

static SEXP r_check(SEXP tolerance, SEXP expected, SEXP got)
{
    RmVerifyErrorDetail d;
    RmVerifyTolerance t = tolerance_of(tolerance);
    int32_t out = 0;
    int32_t st = rm_verify_check(&t, num(expected), num(got), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarLogical(out != 0);
}

static SEXP r_first_passing(SEXP tiers, SEXP expected, SEXP got)
{
    if (TYPEOF(tiers) != VECSXP) { Rf_error("ricemathverify: tiers must be a list"); }
    size_t n = (size_t)XLENGTH(tiers);
    RmVerifyTolerance *t = (RmVerifyTolerance *)R_alloc(n + 1, sizeof(RmVerifyTolerance));
    for (size_t i = 0; i < n; ++i) { t[i] = tolerance_of(VECTOR_ELT(tiers, (R_xlen_t)i)); }
    RmVerifyErrorDetail d;
    RmVerifyTier out = {0, 0};
    int32_t st = rm_verify_first_passing(t, n, num(expected), num(got), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarReal(out.present ? (double)out.value + 1.0 : NA_REAL);
}

static SEXP r_x_bin(SEXP kind, SEXP lo, SEXP hi, SEXP bins, SEXP x)
{
    RmVerifyAxis a = axis_of(kind, lo, hi);
    RmVerifyXBin out = {0, 0};
    RmVerifyErrorDetail d;
    int32_t st = rm_verify_x_bin(&a, size_of(bins), num(x), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    const char *kinds[] = {"bin", "under", "over", "nan"};
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(result, 0, Rf_mkString(kinds[out.kind]));
    SET_VECTOR_ELT(result, 1, Rf_ScalarReal(out.kind == 0 ? (double)out.index + 1.0 : NA_REAL));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SET_STRING_ELT(names, 0, Rf_mkChar("kind"));
    SET_STRING_ELT(names, 1, Rf_mkChar("index"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(2);
    return result;
}

static SEXP r_error_bin(SEXP bins, SEXP ulps)
{
    if (TYPEOF(ulps) != STRSXP || XLENGTH(ulps) != 1) {
        Rf_error("ricemathverify: ulps must be a single integer text or NA");
    }
    int32_t present = STRING_ELT(ulps, 0) != NA_STRING;
    uint64_t distance = present ? whole(ulps) : 0;
    size_t out = 0;
    RmVerifyErrorDetail d;
    int32_t st = rm_verify_error_bin(size_of(bins), distance, present, &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    return Rf_ScalarReal((double)out + 1.0);
}

static SEXP r_parse_expect(SEXP s)
{
    const char *text = text_of(s);
    RmVerifyExpect out;
    RmVerifyErrorDetail d;
    int32_t st = rm_verify_parse_expect((const uint8_t *)text, strlen(text), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    const char *kinds[] = {"value", "NoValue", "InvalidInput", "Format", "Io"};
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 3));
    SET_VECTOR_ELT(result, 0, Rf_mkString(kinds[out.kind]));
    SET_VECTOR_ELT(result, 1, Rf_ScalarString(Rf_mkCharLenCE(
        out.name.data ? (const char *)out.name.data : "", (int)out.name.len, CE_UTF8)));
    SET_VECTOR_ELT(result, 2, Rf_ScalarReal((double)out.line));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SET_STRING_ELT(names, 0, Rf_mkChar("kind"));
    SET_STRING_ELT(names, 1, Rf_mkChar("name"));
    SET_STRING_ELT(names, 2, Rf_mkChar("line"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(2);
    return result;
}

static SEXP r_parse_table(SEXP s)
{
    const char *text = text_of(s);
    RmVerifyTable out;
    RmVerifyErrorDetail d;
    int32_t st = rm_verify_parse_table((const uint8_t *)text, strlen(text), &out, &d);
    if (st != RM_VERIFY_OK) { fail(st, &d); }
    SEXP result = PROTECT(Rf_allocVector(REALSXP, 3));
    REAL(result)[0] = (double)out.columns;
    REAL(result)[1] = (double)out.header;
    REAL(result)[2] = (double)out.records;
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 3));
    SET_STRING_ELT(names, 0, Rf_mkChar("columns"));
    SET_STRING_ELT(names, 1, Rf_mkChar("header"));
    SET_STRING_ELT(names, 2, Rf_mkChar("records"));
    Rf_setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(2);
    return result;
}

static SEXP r_read_file(SEXP s)
{
    const char *path = text_of(s);
    size_t capacity = 4096;
    for (;;) {
        uint8_t *buffer = (uint8_t *)R_alloc(capacity, 1);
        size_t out = 0;
        RmVerifyErrorDetail d;
        int32_t st = rm_verify_read_file((const uint8_t *)path, strlen(path), buffer, capacity, &out, &d);
        if (st == RM_VERIFY_OK) {
            return Rf_ScalarString(Rf_mkCharLenCE((const char *)buffer, (int)out, CE_UTF8));
        }
        if (strcmp(d.field, "capacity") != 0 || strcmp(d.reason, "buffer is too small") != 0) {
            fail(st, &d);
        }
        if (capacity > INT_MAX / 2) { Rf_error("ricemathverify: file is too large for R text"); }
        capacity *= 2;
    }
}

static RmVerifyScore score_of(SEXP s)
{
    RmVerifyScore score;
    SEXP tiers = field(s, "tiers");
    if (TYPEOF(tiers) != VECSXP || XLENGTH(tiers) != 3) {
        Rf_error("ricemathverify: score requires exactly three tiers");
    }
    for (int i = 0; i < 3; ++i) { score.tiers[i] = tolerance_of(VECTOR_ELT(tiers, i)); }
    SEXP a = field(s, "axis");
    RmVerifyAxis axis = axis_of(field(a, "kind"), field(a, "lo"), field(a, "hi"));
    score.axis = axis.kind;
    score.lo = axis.lo;
    score.hi = axis.hi;
    SEXP c = field(s, "cases");
    size_t n, ni, ne, ng;
    const double *index = vec(field(c, "index"), &n);
    const double *input = vec(field(c, "input"), &ni);
    const double *expected = vec(field(c, "expected"), &ne);
    const double *got = vec(field(c, "got"), &ng);
    if (n != ni || n != ne || n != ng) { Rf_error("ricemathverify: case lengths differ"); }
    RmVerifyCase *cases = (RmVerifyCase *)R_alloc(n + 1, sizeof(RmVerifyCase));
    for (size_t i = 0; i < n; ++i) {
        if (!R_FINITE(index[i]) || index[i] < 1 || index[i] > 9007199254740991.0 ||
            (long double)index[i] > (long double)SIZE_MAX || floor(index[i]) != index[i]) {
            Rf_error("ricemathverify: case index must be an exact positive size");
        }
        cases[i] = (RmVerifyCase){(size_t)index[i] - 1, input[i], expected[i], got[i]};
    }
    score.cases = cases;
    score.len = n;
    return score;
}

typedef struct TextBuffer {
    char *data;
    size_t len;
    size_t capacity;
} TextBuffer;

/* The first pass counts bytes; the second copies into an R-owned buffer.
   This callback makes no R call and cannot jump across the Rust stack. */
static int32_t collect_text(void *ctx, const uint8_t *text, size_t len)
{
    TextBuffer *b = (TextBuffer *)ctx;
    if (len > b->capacity - b->len) { return 1; }
    if (b->data) { memcpy(b->data + b->len, text, len); }
    b->len += len;
    return 0;
}

/* mode 0: repr, mode 1: summary, mode 2: markdown. */
static SEXP r_write(SEXP mode, SEXP value, SEXP title)
{
    int kind = Rf_asInteger(mode);
    double x = 0.0;
    RmVerifyScore score;
    const char *heading = text_of(title);
    if (kind == 0) { x = num(value); } else { score = score_of(value); }
    TextBuffer b = {NULL, 0, INT_MAX};
    for (int pass = 0; pass < 2; ++pass) {
        RmVerifyErrorDetail d;
        size_t out = 0;
        int32_t st;
        if (kind == 0) {
            st = rm_verify_write_repr_f64(collect_text, &b, x, &out, &d);
        } else if (kind == 1) {
            st = rm_verify_write_summary(collect_text, &b, &score, &out, &d);
        } else {
            st = rm_verify_write_markdown(collect_text, &b, (const uint8_t *)heading,
                                          strlen(heading), &score, &out, &d);
        }
        if (st != RM_VERIFY_OK) { fail(st, &d); }
        if (pass == 0) {
            b.capacity = b.len;
            b.data = (char *)R_alloc(b.capacity + 1, 1);
            b.len = 0;
        }
    }
    return Rf_ScalarString(Rf_mkCharLenCE(b.data, (int)b.len, CE_UTF8));
}

static SEXP r_version(void) { return Rf_mkString(rm_verify_version()); }

static const R_CallMethodDef CALLS[] = {
    {"rm_c_check", (DL_FUNC)&r_check, 3},
    {"rm_c_first_passing", (DL_FUNC)&r_first_passing, 3},
    {"rm_c_x_bin", (DL_FUNC)&r_x_bin, 5},
    {"rm_c_error_bin", (DL_FUNC)&r_error_bin, 2},
    {"rm_c_parse_expect", (DL_FUNC)&r_parse_expect, 1},
    {"rm_c_parse_table", (DL_FUNC)&r_parse_table, 1},
    {"rm_c_read_file", (DL_FUNC)&r_read_file, 1},
    {"rm_c_write", (DL_FUNC)&r_write, 3},

    {"rm_c_class", (DL_FUNC)&r_class, 1},
    {"rm_c_class_match", (DL_FUNC)&r_class_match, 2},
    {"rm_c_abs_error", (DL_FUNC)&r_abs_error, 2},
    {"rm_c_rel_error", (DL_FUNC)&r_rel_error, 2},
    {"rm_c_ulp_distance", (DL_FUNC)&r_ulp_distance, 2},
    {"rm_c_ulp_size", (DL_FUNC)&r_ulp_size, 1},
    {"rm_c_ulp_error", (DL_FUNC)&r_ulp_error, 2},
    {"rm_c_signed_ulp_error", (DL_FUNC)&r_signed_ulp_error, 2},
    {"rm_c_parse_f64", (DL_FUNC)&r_parse_f64, 1},
    {"rm_c_min_abs", (DL_FUNC)&r_min_abs, 2},
    {"rm_c_min_rel", (DL_FUNC)&r_min_rel, 2},
    {"rm_c_l2_norm", (DL_FUNC)&r_l2_norm, 1},
    {"rm_c_l1_norm", (DL_FUNC)&r_l1_norm, 1},
    {"rm_c_rel_l2_error", (DL_FUNC)&r_rel_l2_error, 2},
    {"rm_c_rel_max_error", (DL_FUNC)&r_rel_max_error, 2},
    {"rm_c_rel_l1_error", (DL_FUNC)&r_rel_l1_error, 2},
    {"rm_c_max_abs_error", (DL_FUNC)&r_max_abs_error, 2},
    {"rm_c_max_ulp_error", (DL_FUNC)&r_max_ulp_error, 2},
    {"rm_c_max_ulp_distance", (DL_FUNC)&r_max_ulp_distance, 2},
    {"rm_c_growth_fit", (DL_FUNC)&r_growth_fit, 2},
    {"rm_c_merge_histograms", (DL_FUNC)&r_merge_histograms, 10},
    {"rm_c_histogram_total", (DL_FUNC)&r_histogram_total, 5},
    {"rm_c_error_quantile", (DL_FUNC)&r_error_quantile, 7},
    {"rm_c_version", (DL_FUNC)&r_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathverify(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
