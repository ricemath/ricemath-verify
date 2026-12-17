/* Copyright (c) 2026 Kevin J. Rice. .Call wrappers of the C library of ricemath-verify. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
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

static SEXP r_version(void) { return Rf_mkString(rm_verify_version()); }

static const R_CallMethodDef CALLS[] = {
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
    {"rm_c_version", (DL_FUNC)&r_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathverify(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
