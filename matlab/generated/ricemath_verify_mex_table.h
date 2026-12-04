/* Generated; do not edit. */
static mxArray *call_class(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class((double)number(a[0], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_class_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class_f32((float)number(a[0], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_class_match(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class_match((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_class_match_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class_match_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_abs_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_abs_error((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_abs_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_abs_error_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_rel_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_rel_error((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_rel_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_rel_error_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_ulp_distance(const mxArray *const *a, const mxArray *shape) {
  const char *fields[] = {"out", "present"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *out_array = numeric(shape, mxUINT64_CLASS);
mxSetField(result, 0, "out", out_array);
  mxArray *present_array = numeric(shape, mxINT32_CLASS);
mxSetField(result, 0, "present", present_array);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    uint64_t out = 0;
    int32_t present = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_distance((double)number(a[0], i), (double)number(a[1], i), &out, &present, &detail), &detail);
    ((uint64_t *)mxGetData(out_array))[i] = out;
    ((int32_t *)mxGetData(present_array))[i] = present;
  }
  return result;
}
static mxArray *call_ulp_distance_f32(const mxArray *const *a, const mxArray *shape) {
  const char *fields[] = {"out", "present"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *out_array = numeric(shape, mxUINT64_CLASS);
mxSetField(result, 0, "out", out_array);
  mxArray *present_array = numeric(shape, mxINT32_CLASS);
mxSetField(result, 0, "present", present_array);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    uint64_t out = 0;
    int32_t present = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_distance_f32((float)number(a[0], i), (float)number(a[1], i), &out, &present, &detail), &detail);
    ((uint64_t *)mxGetData(out_array))[i] = out;
    ((int32_t *)mxGetData(present_array))[i] = present;
  }
  return result;
}
static mxArray *call_ulp_size(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_size((double)number(a[0], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_ulp_size_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_size_f32((float)number(a[0], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_ulp_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_error((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_ulp_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_error_f32((double)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_signed_ulp_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_signed_ulp_error((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_signed_ulp_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_signed_ulp_error_f32((double)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_check(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    RmVerifyTolerance tolerance = {integer_field(a[0], "kind"),
      (double)field(a[0], "abs"),
      (double)field(a[0], "rel"), ulps_field(a[0])};
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_check(&tolerance, (double)number(a[1], i), (double)number(a[2], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_check_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    RmVerifyTolerance_f32 tolerance = {integer_field(a[0], "kind"),
      (float)field(a[0], "abs"),
      (float)field(a[0], "rel"), ulps_field(a[0])};
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_check_f32(&tolerance, (float)number(a[1], i), (float)number(a[2], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_abs(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_abs((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_abs_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_abs_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_rel(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_rel((double)number(a[0], i), (double)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_rel_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (mwIndex i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_rel_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static const Entry entries[] = {
ENTRY("class", 1, 0, call_class, call_class_f32),
ENTRY("class_match", 2, 0, call_class_match, call_class_match_f32),
ENTRY("abs_error", 2, 0, call_abs_error, call_abs_error_f32),
ENTRY("rel_error", 2, 0, call_rel_error, call_rel_error_f32),
ENTRY("ulp_distance", 2, 0, call_ulp_distance, call_ulp_distance_f32),
ENTRY("ulp_size", 1, 0, call_ulp_size, call_ulp_size_f32),
ENTRY("ulp_error", 2, 0, call_ulp_error, call_ulp_error_f32),
ENTRY("signed_ulp_error", 2, 0, call_signed_ulp_error, call_signed_ulp_error_f32),
ENTRY("check", 3, 1, call_check, call_check_f32),
ENTRY("min_abs", 2, 0, call_min_abs, call_min_abs_f32),
ENTRY("min_rel", 2, 0, call_min_rel, call_min_rel_f32),
};
static const char *names[] = {"class", "class_match", "abs_error", "rel_error", "ulp_distance", "ulp_size", "ulp_error", "signed_ulp_error", "check", "min_abs", "min_rel", "version", "error_kind", "error_kind_name"};
