/* Copyright (c) 2026 Kevin J. Rice. */
#include "ricemath_verify.h"
#include <inttypes.h>
#include <stdio.h>

/* Independent caller for the Java marshalling checks. Results are computed by C. */
int main(void) {
  RmVerifyErrorDetail detail;
  {
    const double x[] = {1, 2, 4}, y[] = {2, 4, 8};
    const double oracle[] = {1, 2, 4};
    double value;
    double signed_value;
    if (rm_verify_l1_norm(x, 3, &value, &detail) != 0) return 1;
    printf("l1Norm\tf64\t%a\n", (double)value);
    if (rm_verify_rel_l1_error(x, 3, y, 3, &value, &detail) != 0) return 1;
    printf("relL1Error\tf64\t%a\n", (double)value);
    if (rm_verify_min_abs(1, 2, &value, &detail) != 0) return 1;
    printf("minAbs\tf64\t%a\n", (double)value);
    if (rm_verify_min_rel(1, 2, &value, &detail) != 0) return 1;
    printf("minRel\tf64\t%a\n", (double)value);
    if (rm_verify_signed_ulp_error(1, 2, &signed_value, &detail) != 0) return 1;
    printf("signedUlpError\tf64\t%a\n", (double)signed_value);
    RmVerifyUlpMaximum ulp;
    if (rm_verify_max_ulp_error(oracle, 3, y, 3, &ulp, &detail) != 0) return 1;
    printf("maxUlpError\tf64\t%a\t%zu\n", ulp.value, ulp.index);
    RmVerifyDistanceMaximum distance;
    if (rm_verify_max_ulp_distance(x, 3, y, 3, &distance, &detail) != 0) return 1;
    printf("maxUlpDistance\tf64\t%" PRIu64 "\t%zu\n", distance.value, distance.index);
    RmVerifyGrowth growth;
    if (rm_verify_growth_fit(x, 3, y, 3, &growth, &detail) != 0) return 1;
    printf("growthFit\tf64\t%a\t%a\n", (double)growth.exponent, (double)growth.intercept);
  }
  {
    const float x[] = {1, 2, 4}, y[] = {2, 4, 8};
    const double oracle[] = {1, 2, 4};
    float value;
    double signed_value;
    if (rm_verify_l1_norm_f32(x, 3, &value, &detail) != 0) return 1;
    printf("l1Norm\tf32\t%a\n", (double)value);
    if (rm_verify_rel_l1_error_f32(x, 3, y, 3, &value, &detail) != 0) return 1;
    printf("relL1Error\tf32\t%a\n", (double)value);
    if (rm_verify_min_abs_f32(1, 2, &value, &detail) != 0) return 1;
    printf("minAbs\tf32\t%a\n", (double)value);
    if (rm_verify_min_rel_f32(1, 2, &value, &detail) != 0) return 1;
    printf("minRel\tf32\t%a\n", (double)value);
    if (rm_verify_signed_ulp_error_f32(1, 2, &signed_value, &detail) != 0) return 1;
    printf("signedUlpError\tf32\t%a\n", (double)signed_value);
    RmVerifyUlpMaximum ulp;
    if (rm_verify_max_ulp_error_f32(oracle, 3, y, 3, &ulp, &detail) != 0) return 1;
    printf("maxUlpError\tf32\t%a\t%zu\n", ulp.value, ulp.index);
    RmVerifyDistanceMaximum distance;
    if (rm_verify_max_ulp_distance_f32(x, 3, y, 3, &distance, &detail) != 0) return 1;
    printf("maxUlpDistance\tf32\t%" PRIu64 "\t%zu\n", distance.value, distance.index);
    RmVerifyGrowth_f32 growth;
    if (rm_verify_growth_fit_f32(x, 3, y, 3, &growth, &detail) != 0) return 1;
    printf("growthFit\tf32\t%a\t%a\n", (double)growth.exponent, (double)growth.intercept);
  }
  return 0;
}
