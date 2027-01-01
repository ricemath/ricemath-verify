/* Generated; do not edit. */
static RmVerifyTolerance pack_RmVerifyTolerance(const mxArray *a, size_t i) {
  RmVerifyTolerance value = {0};
  value.kind = integer(struct_number(a, i, "kind"));
  value.abs = struct_number(a, i, "abs");
  value.rel = struct_number(a, i, "rel");
  value.ulps = uint_field(a, i, "ulps");
  return value;
}
static RmVerifyTolerance_f32 pack_RmVerifyTolerance_f32(const mxArray *a, size_t i) {
  RmVerifyTolerance_f32 value = {0};
  value.kind = integer(struct_number(a, i, "kind"));
  value.abs = (float)struct_number(a, i, "abs");
  value.rel = (float)struct_number(a, i, "rel");
  value.ulps = uint_field(a, i, "ulps");
  return value;
}
static RmVerifyCase pack_RmVerifyCase(const mxArray *a, size_t i) {
  RmVerifyCase value = {0};
  value.index = uint_field(a, i, "index");
  value.input = struct_number(a, i, "input");
  value.expected = struct_number(a, i, "expected");
  value.got = struct_number(a, i, "got");
  return value;
}
static RmVerifyCase_f32 pack_RmVerifyCase_f32(const mxArray *a, size_t i) {
  RmVerifyCase_f32 value = {0};
  value.index = uint_field(a, i, "index");
  value.input = struct_number(a, i, "input");
  value.expected = (float)struct_number(a, i, "expected");
  value.got = (float)struct_number(a, i, "got");
  return value;
}
static RmVerifyAxis pack_RmVerifyAxis(const mxArray *a, size_t i) {
  RmVerifyAxis value = {0};
  value.kind = integer(struct_number(a, i, "kind"));
  value.lo = struct_number(a, i, "lo");
  value.hi = struct_number(a, i, "hi");
  return value;
}
static RmVerifyHistCase pack_RmVerifyHistCase(const mxArray *a, size_t i) {
  RmVerifyHistCase value = {0};
  value.x = struct_number(a, i, "x");
  value.ulps = uint_field(a, i, "ulps");
  value.present = integer(struct_number(a, i, "present"));
  return value;
}
static RmVerifyScore pack_RmVerifyScore(const mxArray *a, size_t i, void **owned) {
  const mxArray *tiers = member(a, i, "tiers"), *cases = member(a, i, "cases");
  if (mxGetNumberOfElements(tiers) != 3) { invalid("Expected three tiers"); }
  size_t len = vector_length(cases);
  RmVerifyCase *values = mxCalloc(len + 1, sizeof(RmVerifyCase));
  *owned = values;
  for (size_t j = 0; j < len; ++j) { values[j] = pack_RmVerifyCase(cases, j); }
  RmVerifyScore value = { { {0} }, integer(struct_number(a, i, "axis")),
    struct_number(a, i, "lo"), struct_number(a, i, "hi"), values, len };
  for (size_t j = 0; j < 3; ++j) { value.tiers[j] = pack_RmVerifyTolerance(tiers, j); }
  return value;
}
static RmVerifyScore_f32 pack_RmVerifyScore_f32(const mxArray *a, size_t i, void **owned) {
  const mxArray *tiers = member(a, i, "tiers"), *cases = member(a, i, "cases");
  if (mxGetNumberOfElements(tiers) != 3) { invalid("Expected three tiers"); }
  size_t len = vector_length(cases);
  RmVerifyCase_f32 *values = mxCalloc(len + 1, sizeof(RmVerifyCase_f32));
  *owned = values;
  for (size_t j = 0; j < len; ++j) { values[j] = pack_RmVerifyCase_f32(cases, j); }
  RmVerifyScore_f32 value = { { {0} }, integer(struct_number(a, i, "axis")),
    struct_number(a, i, "lo"), struct_number(a, i, "hi"), values, len };
  for (size_t j = 0; j < 3; ++j) { value.tiers[j] = pack_RmVerifyTolerance_f32(tiers, j); }
  return value;
}
static mxArray *call_class(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class(number(a[0], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_class_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class_f32((float)number(a[0], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_class_match(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class_match(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_class_match_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_class_match_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_abs_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_abs_error(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_abs_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_abs_error_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_rel_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_rel_error(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_rel_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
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
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    uint64_t out = 0;
    int32_t present = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_distance(number(a[0], i), number(a[1], i), &out, &present, &detail), &detail);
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
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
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
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_size(number(a[0], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_ulp_size_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_size_f32((float)number(a[0], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_parse_f64(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *text_bytes = utf8(a[0]);
  size_t text_len = mxGetNumberOfElements(text_bytes);
  double out = {0};
  int32_t code = rm_verify_parse_f64((text_len == 0 ? (const uint8_t *)"" : mxGetData(text_bytes)), text_len, &out, &detail);
  mxDestroyArray(text_bytes);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_ulp_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_error(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_ulp_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_ulp_error_f32(number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_signed_ulp_error(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_signed_ulp_error(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_signed_ulp_error_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_signed_ulp_error_f32(number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_max_ulp_error(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t oracle_len = vector_length(a[0]);
  double *oracle = mxCalloc(oracle_len + 1, sizeof(double));
  for (size_t i = 0; i < oracle_len; ++i) {
    oracle[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  double *got = mxCalloc(got_len + 1, sizeof(double));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = number(a[1], i);
  }
  RmVerifyUlpMaximum out = {0};
  int32_t code = rm_verify_max_ulp_error(oracle, oracle_len, got, got_len, &out, &detail);
  mxFree(oracle);
  mxFree(got);
  checked(code, &detail);
  const char *fields[] = {"value", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_max_ulp_error_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t oracle_len = vector_length(a[0]);
  double *oracle = mxCalloc(oracle_len + 1, sizeof(double));
  for (size_t i = 0; i < oracle_len; ++i) {
    oracle[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  float *got = mxCalloc(got_len + 1, sizeof(float));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = (float)number(a[1], i);
  }
  RmVerifyUlpMaximum out = {0};
  int32_t code = rm_verify_max_ulp_error_f32(oracle, oracle_len, got, got_len, &out, &detail);
  mxFree(oracle);
  mxFree(got);
  checked(code, &detail);
  const char *fields[] = {"value", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_parse_expect(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *text_bytes = utf8(a[0]);
  size_t text_len = mxGetNumberOfElements(text_bytes);
  RmVerifyExpect out = {0};
  int32_t code = rm_verify_parse_expect((text_len == 0 ? (const uint8_t *)"" : mxGetData(text_bytes)), text_len, &out, &detail);
  const char *fields[] = {"kind", "name", "line"};
  mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
  add_number(result, "kind", mxINT32_CLASS, &out.kind, sizeof(out.kind));
  mxSetField(result, 0, "name", byte_column(out.name.data, out.name.len));
  add_number(result, "line", mxUINT64_CLASS, &out.line, sizeof(out.line));
  mxDestroyArray(text_bytes);
  checked(code, &detail);
  return result;
}
static mxArray *call_parse_expect_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *text_bytes = utf8(a[0]);
  size_t text_len = mxGetNumberOfElements(text_bytes);
  RmVerifyExpect out = {0};
  int32_t code = rm_verify_parse_expect_f32((text_len == 0 ? (const uint8_t *)"" : mxGetData(text_bytes)), text_len, &out, &detail);
  const char *fields[] = {"kind", "name", "line"};
  mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
  add_number(result, "kind", mxINT32_CLASS, &out.kind, sizeof(out.kind));
  mxSetField(result, 0, "name", byte_column(out.name.data, out.name.len));
  add_number(result, "line", mxUINT64_CLASS, &out.line, sizeof(out.line));
  mxDestroyArray(text_bytes);
  checked(code, &detail);
  return result;
}
static mxArray *call_write_repr_f64(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  Bytes bytes = {NULL, 0};
  if (mxGetNumberOfElements(a[0]) != 1) { invalid("Expected scalar"); }
  size_t out = {0};
  int32_t code = rm_verify_write_repr_f64(append_bytes, &bytes, number(a[0], 0), &out, &detail);
  checked(code, &detail);
  mxArray *result = byte_column(bytes.data, bytes.len);
  mxFree(bytes.data);
  return result;
}
static mxArray *call_write_repr_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  Bytes bytes = {NULL, 0};
  if (mxGetNumberOfElements(a[0]) != 1) { invalid("Expected scalar"); }
  size_t out = {0};
  int32_t code = rm_verify_write_repr_f32(append_bytes, &bytes, (float)number(a[0], 0), &out, &detail);
  checked(code, &detail);
  mxArray *result = byte_column(bytes.data, bytes.len);
  mxFree(bytes.data);
  return result;
}
static mxArray *call_x_bin(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  if (mxGetNumberOfElements(a[1]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  RmVerifyXBin out = {0};
  int32_t code = rm_verify_x_bin(axis, unsigned_scalar(a[1]), number(a[2], 0), &out, &detail);
  mxFree(axis);
  checked(code, &detail);
  const char *fields[] = {"kind", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *kind_array = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
  ((int32_t *)mxGetData(kind_array))[0] = out.kind;
mxSetField(result, 0, "kind", kind_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_x_bin_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  if (mxGetNumberOfElements(a[1]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  RmVerifyXBin out = {0};
  int32_t code = rm_verify_x_bin_f32(axis, unsigned_scalar(a[1]), number(a[2], 0), &out, &detail);
  mxFree(axis);
  checked(code, &detail);
  const char *fields[] = {"kind", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *kind_array = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
  ((int32_t *)mxGetData(kind_array))[0] = out.kind;
mxSetField(result, 0, "kind", kind_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_error_bin(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  if (mxGetNumberOfElements(a[0]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[1]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  size_t out = {0};
  int32_t code = rm_verify_error_bin(unsigned_scalar(a[0]), unsigned_scalar(a[1]), integer(number(a[2], 0)), &out, &detail);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_error_bin_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  if (mxGetNumberOfElements(a[0]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[1]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  size_t out = {0};
  int32_t code = rm_verify_error_bin_f32(unsigned_scalar(a[0]), unsigned_scalar(a[1]), integer(number(a[2], 0)), &out, &detail);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_merge_histograms(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  size_t cases_len = vector_length(a[1]);
  RmVerifyHistCase *cases = mxCalloc(cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < cases_len; ++i) {
    cases[i] = pack_RmVerifyHistCase(a[1], i);
  }
  size_t from_len = vector_length(a[2]);
  RmVerifyAxis *from = mxCalloc(from_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < from_len; ++i) {
    from[i] = pack_RmVerifyAxis(a[2], i);
  }
  size_t from_cases_len = vector_length(a[3]);
  RmVerifyHistCase *from_cases = mxCalloc(from_cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < from_cases_len; ++i) {
    from_cases[i] = pack_RmVerifyHistCase(a[3], i);
  }
  uint64_t out[35] = {0};
  int32_t code = rm_verify_merge_histograms(axis, cases, cases_len, from, from_cases, from_cases_len, out, &detail);
  mxFree(axis);
  mxFree(cases);
  mxFree(from);
  mxFree(from_cases);
  checked(code, &detail);
  mxArray *result = mxCreateNumericMatrix(1, 35, mxUINT64_CLASS, mxREAL);
  memcpy(mxGetData(result), out, sizeof(out));
  return result;
}
static mxArray *call_merge_histograms_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  size_t cases_len = vector_length(a[1]);
  RmVerifyHistCase *cases = mxCalloc(cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < cases_len; ++i) {
    cases[i] = pack_RmVerifyHistCase(a[1], i);
  }
  size_t from_len = vector_length(a[2]);
  RmVerifyAxis *from = mxCalloc(from_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < from_len; ++i) {
    from[i] = pack_RmVerifyAxis(a[2], i);
  }
  size_t from_cases_len = vector_length(a[3]);
  RmVerifyHistCase *from_cases = mxCalloc(from_cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < from_cases_len; ++i) {
    from_cases[i] = pack_RmVerifyHistCase(a[3], i);
  }
  uint64_t out[35] = {0};
  int32_t code = rm_verify_merge_histograms_f32(axis, cases, cases_len, from, from_cases, from_cases_len, out, &detail);
  mxFree(axis);
  mxFree(cases);
  mxFree(from);
  mxFree(from_cases);
  checked(code, &detail);
  mxArray *result = mxCreateNumericMatrix(1, 35, mxUINT64_CLASS, mxREAL);
  memcpy(mxGetData(result), out, sizeof(out));
  return result;
}
static mxArray *call_histogram_total(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  size_t cases_len = vector_length(a[1]);
  RmVerifyHistCase *cases = mxCalloc(cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < cases_len; ++i) {
    cases[i] = pack_RmVerifyHistCase(a[1], i);
  }
  uint64_t out = {0};
  int32_t code = rm_verify_histogram_total(axis, cases, cases_len, &out, &detail);
  mxFree(axis);
  mxFree(cases);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((uint64_t *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_histogram_total_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  size_t cases_len = vector_length(a[1]);
  RmVerifyHistCase *cases = mxCalloc(cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < cases_len; ++i) {
    cases[i] = pack_RmVerifyHistCase(a[1], i);
  }
  uint64_t out = {0};
  int32_t code = rm_verify_histogram_total_f32(axis, cases, cases_len, &out, &detail);
  mxFree(axis);
  mxFree(cases);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((uint64_t *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_error_quantile(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  size_t cases_len = vector_length(a[1]);
  RmVerifyHistCase *cases = mxCalloc(cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < cases_len; ++i) {
    cases[i] = pack_RmVerifyHistCase(a[1], i);
  }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[3]) != 1) { invalid("Expected scalar"); }
  RmVerifyTier out = {0};
  int32_t code = rm_verify_error_quantile(axis, cases, cases_len, unsigned_scalar(a[2]), unsigned_scalar(a[3]), &out, &detail);
  mxFree(axis);
  mxFree(cases);
  checked(code, &detail);
  const char *fields[] = {"value", "present"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *present_array = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
  ((int32_t *)mxGetData(present_array))[0] = out.present;
mxSetField(result, 0, "present", present_array);
  return result;
}
static mxArray *call_error_quantile_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t axis_len = vector_length(a[0]);
  RmVerifyAxis *axis = mxCalloc(axis_len + 1, sizeof(RmVerifyAxis));
  for (size_t i = 0; i < axis_len; ++i) {
    axis[i] = pack_RmVerifyAxis(a[0], i);
  }
  size_t cases_len = vector_length(a[1]);
  RmVerifyHistCase *cases = mxCalloc(cases_len + 1, sizeof(RmVerifyHistCase));
  for (size_t i = 0; i < cases_len; ++i) {
    cases[i] = pack_RmVerifyHistCase(a[1], i);
  }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[3]) != 1) { invalid("Expected scalar"); }
  RmVerifyTier out = {0};
  int32_t code = rm_verify_error_quantile_f32(axis, cases, cases_len, unsigned_scalar(a[2]), unsigned_scalar(a[3]), &out, &detail);
  mxFree(axis);
  mxFree(cases);
  checked(code, &detail);
  const char *fields[] = {"value", "present"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *present_array = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
  ((int32_t *)mxGetData(present_array))[0] = out.present;
mxSetField(result, 0, "present", present_array);
  return result;
}
static mxArray *call_parse_table(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *text_bytes = utf8(a[0]);
  size_t text_len = mxGetNumberOfElements(text_bytes);
  RmVerifyTable out = {0};
  int32_t code = rm_verify_parse_table((text_len == 0 ? (const uint8_t *)"" : mxGetData(text_bytes)), text_len, &out, &detail);
  mxDestroyArray(text_bytes);
  checked(code, &detail);
  const char *fields[] = {"columns", "header", "records"};
  mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
  mxArray *columns_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(columns_array))[0] = out.columns;
mxSetField(result, 0, "columns", columns_array);
  mxArray *header_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(header_array))[0] = out.header;
mxSetField(result, 0, "header", header_array);
  mxArray *records_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(records_array))[0] = out.records;
mxSetField(result, 0, "records", records_array);
  return result;
}
static mxArray *call_parse_table_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *text_bytes = utf8(a[0]);
  size_t text_len = mxGetNumberOfElements(text_bytes);
  RmVerifyTable out = {0};
  int32_t code = rm_verify_parse_table_f32((text_len == 0 ? (const uint8_t *)"" : mxGetData(text_bytes)), text_len, &out, &detail);
  mxDestroyArray(text_bytes);
  checked(code, &detail);
  const char *fields[] = {"columns", "header", "records"};
  mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
  mxArray *columns_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(columns_array))[0] = out.columns;
mxSetField(result, 0, "columns", columns_array);
  mxArray *header_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(header_array))[0] = out.header;
mxSetField(result, 0, "header", header_array);
  mxArray *records_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(records_array))[0] = out.records;
mxSetField(result, 0, "records", records_array);
  return result;
}
static mxArray *call_read_file(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *path_bytes = utf8(a[0]);
  size_t path_len = mxGetNumberOfElements(path_bytes);
  size_t capacity = file_capacity(a[0]);
  uint8_t *buffer = mxCalloc(capacity + 1, 1);
  size_t out = {0};
  int32_t code = rm_verify_read_file((path_len == 0 ? (const uint8_t *)"" : mxGetData(path_bytes)), path_len, buffer, capacity, &out, &detail);
  mxDestroyArray(path_bytes);
  checked(code, &detail);
  mxArray *result = byte_column(buffer, out);
  mxFree(buffer);
  return result;
}
static mxArray *call_read_file_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *path_bytes = utf8(a[0]);
  size_t path_len = mxGetNumberOfElements(path_bytes);
  size_t capacity = file_capacity(a[0]);
  uint8_t *buffer = mxCalloc(capacity + 1, 1);
  size_t out = {0};
  int32_t code = rm_verify_read_file_f32((path_len == 0 ? (const uint8_t *)"" : mxGetData(path_bytes)), path_len, buffer, capacity, &out, &detail);
  mxDestroyArray(path_bytes);
  checked(code, &detail);
  mxArray *result = byte_column(buffer, out);
  mxFree(buffer);
  return result;
}
static mxArray *call_check(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    RmVerifyTolerance tolerance = {integer_field(a[0], "kind"),
      field(a[0], "abs"),
      field(a[0], "rel"), ulps_field(a[0])};
    int32_t out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_check(&tolerance, number(a[1], i), number(a[2], i), &out, &detail), &detail);
    ((int32_t *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_check_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxINT32_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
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
static mxArray *call_first_passing(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t tiers_len = vector_length(a[0]);
  RmVerifyTolerance *tiers = mxCalloc(tiers_len + 1, sizeof(RmVerifyTolerance));
  for (size_t i = 0; i < tiers_len; ++i) {
    tiers[i] = pack_RmVerifyTolerance(a[0], i);
  }
  if (mxGetNumberOfElements(a[1]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  RmVerifyTier out = {0};
  int32_t code = rm_verify_first_passing(tiers, tiers_len, number(a[1], 0), number(a[2], 0), &out, &detail);
  mxFree(tiers);
  checked(code, &detail);
  const char *fields[] = {"value", "present"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *present_array = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
  ((int32_t *)mxGetData(present_array))[0] = out.present;
mxSetField(result, 0, "present", present_array);
  return result;
}
static mxArray *call_first_passing_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t tiers_len = vector_length(a[0]);
  RmVerifyTolerance_f32 *tiers = mxCalloc(tiers_len + 1, sizeof(RmVerifyTolerance_f32));
  for (size_t i = 0; i < tiers_len; ++i) {
    tiers[i] = pack_RmVerifyTolerance_f32(a[0], i);
  }
  if (mxGetNumberOfElements(a[1]) != 1) { invalid("Expected scalar"); }
  if (mxGetNumberOfElements(a[2]) != 1) { invalid("Expected scalar"); }
  RmVerifyTier out = {0};
  int32_t code = rm_verify_first_passing_f32(tiers, tiers_len, (float)number(a[1], 0), (float)number(a[2], 0), &out, &detail);
  mxFree(tiers);
  checked(code, &detail);
  const char *fields[] = {"value", "present"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *present_array = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
  ((int32_t *)mxGetData(present_array))[0] = out.present;
mxSetField(result, 0, "present", present_array);
  return result;
}
static mxArray *call_min_abs(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_abs(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_abs_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_abs_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_rel(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxDOUBLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    double out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_rel(number(a[0], i), number(a[1], i), &out, &detail), &detail);
    ((double *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_min_rel_f32(const mxArray *const *a, const mxArray *shape) {
  mxArray *out_array = numeric(shape, mxSINGLE_CLASS);
  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {
    float out = 0;
    RmVerifyErrorDetail detail = {0};
    checked(rm_verify_min_rel_f32((float)number(a[0], i), (float)number(a[1], i), &out, &detail), &detail);
    ((float *)mxGetData(out_array))[i] = out;
  }
  return out_array;
}
static mxArray *call_growth_fit(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t sizes_len = vector_length(a[0]);
  double *sizes = mxCalloc(sizes_len + 1, sizeof(double));
  for (size_t i = 0; i < sizes_len; ++i) {
    sizes[i] = number(a[0], i);
  }
  size_t errors_len = vector_length(a[1]);
  double *errors = mxCalloc(errors_len + 1, sizeof(double));
  for (size_t i = 0; i < errors_len; ++i) {
    errors[i] = number(a[1], i);
  }
  RmVerifyGrowth out = {0};
  int32_t code = rm_verify_growth_fit(sizes, sizes_len, errors, errors_len, &out, &detail);
  mxFree(sizes);
  mxFree(errors);
  checked(code, &detail);
  const char *fields[] = {"exponent", "intercept"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *exponent_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(exponent_array))[0] = out.exponent;
mxSetField(result, 0, "exponent", exponent_array);
  mxArray *intercept_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(intercept_array))[0] = out.intercept;
mxSetField(result, 0, "intercept", intercept_array);
  return result;
}
static mxArray *call_growth_fit_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t sizes_len = vector_length(a[0]);
  float *sizes = mxCalloc(sizes_len + 1, sizeof(float));
  for (size_t i = 0; i < sizes_len; ++i) {
    sizes[i] = (float)number(a[0], i);
  }
  size_t errors_len = vector_length(a[1]);
  float *errors = mxCalloc(errors_len + 1, sizeof(float));
  for (size_t i = 0; i < errors_len; ++i) {
    errors[i] = (float)number(a[1], i);
  }
  RmVerifyGrowth_f32 out = {0};
  int32_t code = rm_verify_growth_fit_f32(sizes, sizes_len, errors, errors_len, &out, &detail);
  mxFree(sizes);
  mxFree(errors);
  checked(code, &detail);
  const char *fields[] = {"exponent", "intercept"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *exponent_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(exponent_array))[0] = out.exponent;
mxSetField(result, 0, "exponent", exponent_array);
  mxArray *intercept_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(intercept_array))[0] = out.intercept;
mxSetField(result, 0, "intercept", intercept_array);
  return result;
}
static mxArray *call_write_summary(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  Bytes bytes = {NULL, 0};
  void *cases_memory = NULL;
  size_t score_len = vector_length(a[0]);
  if (score_len != 1) { invalid("Expected scalar score"); }
  RmVerifyScore *score = mxCalloc(score_len + 1, sizeof(RmVerifyScore));
  for (size_t i = 0; i < score_len; ++i) {
    score[i] = pack_RmVerifyScore(a[0], i, &cases_memory);
  }
  size_t out = {0};
  int32_t code = rm_verify_write_summary(append_bytes, &bytes, score, &out, &detail);
  mxFree(cases_memory);
  mxFree(score);
  checked(code, &detail);
  mxArray *result = byte_column(bytes.data, bytes.len);
  mxFree(bytes.data);
  return result;
}
static mxArray *call_write_summary_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  Bytes bytes = {NULL, 0};
  void *cases_memory = NULL;
  size_t score_len = vector_length(a[0]);
  if (score_len != 1) { invalid("Expected scalar score"); }
  RmVerifyScore_f32 *score = mxCalloc(score_len + 1, sizeof(RmVerifyScore_f32));
  for (size_t i = 0; i < score_len; ++i) {
    score[i] = pack_RmVerifyScore_f32(a[0], i, &cases_memory);
  }
  size_t out = {0};
  int32_t code = rm_verify_write_summary_f32(append_bytes, &bytes, score, &out, &detail);
  mxFree(cases_memory);
  mxFree(score);
  checked(code, &detail);
  mxArray *result = byte_column(bytes.data, bytes.len);
  mxFree(bytes.data);
  return result;
}
static mxArray *call_write_markdown(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  Bytes bytes = {NULL, 0};
  mxArray *title_bytes = utf8(a[0]);
  size_t title_len = mxGetNumberOfElements(title_bytes);
  void *cases_memory = NULL;
  size_t score_len = vector_length(a[1]);
  if (score_len != 1) { invalid("Expected scalar score"); }
  RmVerifyScore *score = mxCalloc(score_len + 1, sizeof(RmVerifyScore));
  for (size_t i = 0; i < score_len; ++i) {
    score[i] = pack_RmVerifyScore(a[1], i, &cases_memory);
  }
  size_t out = {0};
  int32_t code = rm_verify_write_markdown(append_bytes, &bytes, (title_len == 0 ? (const uint8_t *)"" : mxGetData(title_bytes)), title_len, score, &out, &detail);
  mxDestroyArray(title_bytes);
  mxFree(cases_memory);
  mxFree(score);
  checked(code, &detail);
  mxArray *result = byte_column(bytes.data, bytes.len);
  mxFree(bytes.data);
  return result;
}
static mxArray *call_write_markdown_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  Bytes bytes = {NULL, 0};
  mxArray *title_bytes = utf8(a[0]);
  size_t title_len = mxGetNumberOfElements(title_bytes);
  void *cases_memory = NULL;
  size_t score_len = vector_length(a[1]);
  if (score_len != 1) { invalid("Expected scalar score"); }
  RmVerifyScore_f32 *score = mxCalloc(score_len + 1, sizeof(RmVerifyScore_f32));
  for (size_t i = 0; i < score_len; ++i) {
    score[i] = pack_RmVerifyScore_f32(a[1], i, &cases_memory);
  }
  size_t out = {0};
  int32_t code = rm_verify_write_markdown_f32(append_bytes, &bytes, (title_len == 0 ? (const uint8_t *)"" : mxGetData(title_bytes)), title_len, score, &out, &detail);
  mxDestroyArray(title_bytes);
  mxFree(cases_memory);
  mxFree(score);
  checked(code, &detail);
  mxArray *result = byte_column(bytes.data, bytes.len);
  mxFree(bytes.data);
  return result;
}
static mxArray *call_l2_norm(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t x_len = vector_length(a[0]);
  double *x = mxCalloc(x_len + 1, sizeof(double));
  for (size_t i = 0; i < x_len; ++i) {
    x[i] = number(a[0], i);
  }
  double out = {0};
  int32_t code = rm_verify_l2_norm(x, x_len, &out, &detail);
  mxFree(x);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_l2_norm_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t x_len = vector_length(a[0]);
  float *x = mxCalloc(x_len + 1, sizeof(float));
  for (size_t i = 0; i < x_len; ++i) {
    x[i] = (float)number(a[0], i);
  }
  float out = {0};
  int32_t code = rm_verify_l2_norm_f32(x, x_len, &out, &detail);
  mxFree(x);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_l1_norm(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t x_len = vector_length(a[0]);
  double *x = mxCalloc(x_len + 1, sizeof(double));
  for (size_t i = 0; i < x_len; ++i) {
    x[i] = number(a[0], i);
  }
  double out = {0};
  int32_t code = rm_verify_l1_norm(x, x_len, &out, &detail);
  mxFree(x);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_l1_norm_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t x_len = vector_length(a[0]);
  float *x = mxCalloc(x_len + 1, sizeof(float));
  for (size_t i = 0; i < x_len; ++i) {
    x[i] = (float)number(a[0], i);
  }
  float out = {0};
  int32_t code = rm_verify_l1_norm_f32(x, x_len, &out, &detail);
  mxFree(x);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_rel_l2_error(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  double *expected = mxCalloc(expected_len + 1, sizeof(double));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  double *got = mxCalloc(got_len + 1, sizeof(double));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = number(a[1], i);
  }
  double out = {0};
  int32_t code = rm_verify_rel_l2_error(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_rel_l2_error_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  float *expected = mxCalloc(expected_len + 1, sizeof(float));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = (float)number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  float *got = mxCalloc(got_len + 1, sizeof(float));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = (float)number(a[1], i);
  }
  float out = {0};
  int32_t code = rm_verify_rel_l2_error_f32(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_rel_max_error(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  double *expected = mxCalloc(expected_len + 1, sizeof(double));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  double *got = mxCalloc(got_len + 1, sizeof(double));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = number(a[1], i);
  }
  double out = {0};
  int32_t code = rm_verify_rel_max_error(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_rel_max_error_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  float *expected = mxCalloc(expected_len + 1, sizeof(float));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = (float)number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  float *got = mxCalloc(got_len + 1, sizeof(float));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = (float)number(a[1], i);
  }
  float out = {0};
  int32_t code = rm_verify_rel_max_error_f32(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_max_abs_error(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  double *expected = mxCalloc(expected_len + 1, sizeof(double));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  double *got = mxCalloc(got_len + 1, sizeof(double));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = number(a[1], i);
  }
  RmVerifyAbsMaximum out = {0};
  int32_t code = rm_verify_max_abs_error(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  const char *fields[] = {"value", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_max_abs_error_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  float *expected = mxCalloc(expected_len + 1, sizeof(float));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = (float)number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  float *got = mxCalloc(got_len + 1, sizeof(float));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = (float)number(a[1], i);
  }
  RmVerifyAbsMaximum_f32 out = {0};
  int32_t code = rm_verify_max_abs_error_f32(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  const char *fields[] = {"value", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_rel_l1_error(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  double *expected = mxCalloc(expected_len + 1, sizeof(double));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  double *got = mxCalloc(got_len + 1, sizeof(double));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = number(a[1], i);
  }
  double out = {0};
  int32_t code = rm_verify_rel_l1_error(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxDOUBLE_CLASS, mxREAL);
  ((double *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_rel_l1_error_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  float *expected = mxCalloc(expected_len + 1, sizeof(float));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = (float)number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  float *got = mxCalloc(got_len + 1, sizeof(float));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = (float)number(a[1], i);
  }
  float out = {0};
  int32_t code = rm_verify_rel_l1_error_f32(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static mxArray *call_max_ulp_distance(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  double *expected = mxCalloc(expected_len + 1, sizeof(double));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  double *got = mxCalloc(got_len + 1, sizeof(double));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = number(a[1], i);
  }
  RmVerifyDistanceMaximum out = {0};
  int32_t code = rm_verify_max_ulp_distance(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  const char *fields[] = {"value", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((uint64_t *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_max_ulp_distance_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  size_t expected_len = vector_length(a[0]);
  float *expected = mxCalloc(expected_len + 1, sizeof(float));
  for (size_t i = 0; i < expected_len; ++i) {
    expected[i] = (float)number(a[0], i);
  }
  size_t got_len = vector_length(a[1]);
  float *got = mxCalloc(got_len + 1, sizeof(float));
  for (size_t i = 0; i < got_len; ++i) {
    got[i] = (float)number(a[1], i);
  }
  RmVerifyDistanceMaximum out = {0};
  int32_t code = rm_verify_max_ulp_distance_f32(expected, expected_len, got, got_len, &out, &detail);
  mxFree(expected);
  mxFree(got);
  checked(code, &detail);
  const char *fields[] = {"value", "index"};
  mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
  mxArray *value_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((uint64_t *)mxGetData(value_array))[0] = out.value;
mxSetField(result, 0, "value", value_array);
  mxArray *index_array = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
  ((size_t *)mxGetData(index_array))[0] = out.index;
mxSetField(result, 0, "index", index_array);
  return result;
}
static mxArray *call_parse_f32(const mxArray *const *a, const mxArray *shape) {
  (void)shape;
  RmVerifyErrorDetail detail = {0};
  mxArray *text_bytes = utf8(a[0]);
  size_t text_len = mxGetNumberOfElements(text_bytes);
  float out = {0};
  int32_t code = rm_verify_parse_f32((text_len == 0 ? (const uint8_t *)"" : mxGetData(text_bytes)), text_len, &out, &detail);
  mxDestroyArray(text_bytes);
  checked(code, &detail);
  mxArray *out_array = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
  ((float *)mxGetData(out_array))[0] = out;
  mxArray *result = out_array;
  return result;
}
static const Entry entries[] = {
ENTRY("class", 1, 0, call_class, call_class_f32),
ENTRY("class_match", 2, 0, call_class_match, call_class_match_f32),
ENTRY("abs_error", 2, 0, call_abs_error, call_abs_error_f32),
ENTRY("rel_error", 2, 0, call_rel_error, call_rel_error_f32),
ENTRY("ulp_distance", 2, 0, call_ulp_distance, call_ulp_distance_f32),
ENTRY("ulp_size", 1, 0, call_ulp_size, call_ulp_size_f32),
ENTRY("parse_f64", 1, -1, call_parse_f64, call_parse_f64),
ENTRY("ulp_error", 2, 0, call_ulp_error, call_ulp_error_f32),
ENTRY("signed_ulp_error", 2, 0, call_signed_ulp_error, call_signed_ulp_error_f32),
ENTRY("max_ulp_error", 2, -1, call_max_ulp_error, call_max_ulp_error_f32),
ENTRY("parse_expect", 1, -1, call_parse_expect, call_parse_expect_f32),
ENTRY("write_repr_f64", 1, -1, call_write_repr_f64, call_write_repr_f32),
ENTRY("x_bin", 3, -1, call_x_bin, call_x_bin_f32),
ENTRY("error_bin", 3, -1, call_error_bin, call_error_bin_f32),
ENTRY("merge_histograms", 4, -1, call_merge_histograms, call_merge_histograms_f32),
ENTRY("histogram_total", 2, -1, call_histogram_total, call_histogram_total_f32),
ENTRY("error_quantile", 4, -1, call_error_quantile, call_error_quantile_f32),
ENTRY("parse_table", 1, -1, call_parse_table, call_parse_table_f32),
ENTRY("read_file", 1, -1, call_read_file, call_read_file_f32),
ENTRY("check", 3, 1, call_check, call_check_f32),
ENTRY("first_passing", 3, -1, call_first_passing, call_first_passing_f32),
ENTRY("min_abs", 2, 0, call_min_abs, call_min_abs_f32),
ENTRY("min_rel", 2, 0, call_min_rel, call_min_rel_f32),
ENTRY("growth_fit", 2, -1, call_growth_fit, call_growth_fit_f32),
ENTRY("write_summary", 1, -1, call_write_summary, call_write_summary_f32),
ENTRY("write_markdown", 2, -1, call_write_markdown, call_write_markdown_f32),
ENTRY("l2_norm", 1, -1, call_l2_norm, call_l2_norm_f32),
ENTRY("l1_norm", 1, -1, call_l1_norm, call_l1_norm_f32),
ENTRY("rel_l2_error", 2, -1, call_rel_l2_error, call_rel_l2_error_f32),
ENTRY("rel_max_error", 2, -1, call_rel_max_error, call_rel_max_error_f32),
ENTRY("max_abs_error", 2, -1, call_max_abs_error, call_max_abs_error_f32),
ENTRY("rel_l1_error", 2, -1, call_rel_l1_error, call_rel_l1_error_f32),
ENTRY("max_ulp_distance", 2, -1, call_max_ulp_distance, call_max_ulp_distance_f32),
ENTRY("parse_f32", 1, -1, call_parse_f32, call_parse_f32),
};
static const char *names[] = {"class", "class_match", "abs_error", "rel_error", "ulp_distance", "ulp_size", "parse_f64", "ulp_error", "signed_ulp_error", "max_ulp_error", "parse_expect", "write_repr_f64", "x_bin", "error_bin", "merge_histograms", "histogram_total", "error_quantile", "parse_table", "read_file", "check", "first_passing", "min_abs", "min_rel", "growth_fit", "write_summary", "write_markdown", "l2_norm", "l1_norm", "rel_l2_error", "rel_max_error", "max_abs_error", "rel_l1_error", "max_ulp_distance", "parse_f32", "version", "error_kind", "error_kind_name"};
