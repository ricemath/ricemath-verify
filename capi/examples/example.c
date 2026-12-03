/* Example of the ricemath C library; docs/c-api.md holds its output, which the gate compares. */
#include "ricemath_verify.h"
#include <stdint.h>
#include <stdio.h>

int main(void)
{
    RmVerifyErrorDetail d = {0};
    double x = 0.0;
    float f = 0.0f;
    uint64_t n = 0;
    int32_t present = 0;
    const double a[2] = {3.0, 4.0};
    const double b[3] = {3.0, 4.0, 5.0};
    const uint8_t good[] = "2.5";
    const uint8_t bad[] = "2.5x";
    int32_t code;

    if (rm_verify_abs_error(1.0, 1.25, &x, &d) == RM_VERIFY_OK) {
        printf("abs_error(1, 1.25) = %.15g\n", x);
    }
    if (rm_verify_ulp_distance(1.0, 1.0000000000000002, &n, &present, &d) == RM_VERIFY_OK) {
        printf("ulp_distance(1, 1 + eps) = %llu present %d\n", (unsigned long long)n, (int)present);
    }
    if (rm_verify_l2_norm(a, 2, &x, &d) == RM_VERIFY_OK) {
        printf("l2_norm({3, 4}) = %.15g\n", x);
    }
    if (rm_verify_parse_f64(good, 3, &x, &d) == RM_VERIFY_OK) {
        printf("parse_f64(\"2.5\") = %.15g\n", x);
    }
    if (rm_verify_rel_error_f32(1.0f, 1.1f, &f, &d) == RM_VERIFY_OK) {
        printf("rel_error_f32(1, 1.1) = %.6g\n", (double)f);
    }
    code = rm_verify_parse_f64(bad, 4, &x, &d);
    printf("parse_f64(\"2.5x\") code %d kind %d (%s)\n", (int)code, (int)rm_verify_error_kind(code),
           rm_verify_error_kind_name(code));
    printf("position %d field \"%s\" reason \"%s\"\n", (int)(code / 256 - 1), d.field, d.reason);
    code = rm_verify_max_abs_error(a, 2, b, 3, &(RmVerifyAbsMaximum){0.0, 0}, &d);
    printf("max_abs_error with 2 and 3 values: code %d kind %s position %d field \"%s\"\n", (int)code,
           rm_verify_error_kind_name(code), (int)(code / 256 - 1), d.field);
    return 0;
}
