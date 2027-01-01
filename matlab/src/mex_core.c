/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_verify.h"
#include <limits.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
typedef mxArray *(*Adapter)(const mxArray *const *, const mxArray *);
typedef struct { const char *name; int count; int shape; Adapter wide; Adapter narrow; } Entry;
#define ENTRY(name, count, shape, wide, narrow) {(name), (count), (shape), (wide), (narrow)}
static void invalid(const char *reason) {
  mexErrMsgIdAndTxt("ricemath:verify:invalid_input", "%s", reason);
}
static void real_array(const mxArray *a) {
  if ((!mxIsDouble(a) && !mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
    invalid("Expected a full real double or single array");
  }
}
static double number(const mxArray *a, size_t i) {
  real_array(a);
  return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[i] :
    ((const double *)mxGetData(a))[i];
}
static uint64_t unsigned_scalar(const mxArray *a) {
  if (mxGetNumberOfElements(a) != 1 || mxIsComplex(a)) { invalid("Expected unsigned scalar"); }
  if (mxIsUint64(a)) { return ((const uint64_t *)mxGetData(a))[0]; }
  double x = number(a, 0);
  if (!(x >= 0 && x < 18446744073709551616.0) || trunc(x) != x) {
    invalid("Expected unsigned integer");
  }
  return (uint64_t)x;
}
static double field(const mxArray *a, const char *name) {
  if (!mxIsStruct(a) || mxGetNumberOfElements(a) != 1) { invalid("Expected scalar tolerance"); }
  const mxArray *value = mxGetField(a, 0, name);
  if (value == NULL || mxGetNumberOfElements(value) != 1) { invalid("Missing scalar field"); }
  return number(value, 0);
}
static int32_t integer(double value) {
  if (!isfinite(value) || value < INT32_MIN || value > INT32_MAX || trunc(value) != value) {
    invalid("Expected an int32 code");
  }
  return (int32_t)value;
}
static int32_t integer_field(const mxArray *a, const char *name) {
  return integer(field(a, name));
}
static uint64_t ulps_field(const mxArray *a) {
  const mxArray *value = mxGetField(a, 0, "ulps");
  if (value == NULL || !mxIsUint64(value) || mxIsComplex(value) ||
      mxGetNumberOfElements(value) != 1) { invalid("ulps must be a uint64 scalar"); }
  return ((const uint64_t *)mxGetData(value))[0];
}
static mxArray *numeric(const mxArray *shape, mxClassID type) {
  return mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), type, mxREAL);
}
typedef struct { int active; int32_t status; RmVerifyErrorDetail detail; } Captured;
static Captured captured;
static void checked(int32_t code, const RmVerifyErrorDetail *detail) {
  if (code == 0) { return; }
  if (captured.active) {
    if (captured.status == 0) { captured.status = code; captured.detail = *detail; }
    return;
  }
  char identifier[96];
  (void)snprintf(identifier, sizeof(identifier), "ricemath:verify:%s", rm_verify_error_kind_name(code));
  mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
}
static void add_number(mxArray *s, const char *name, mxClassID type, const void *value, size_t size) {
  mxArray *item = mxCreateNumericMatrix(1, 1, type, mxREAL);
  memcpy(mxGetData(item), value, size);
  mxAddField(s, name);
  mxSetField(s, 0, name, item);
}
static void add_text(mxArray *s, const char *name, const char *text) {
  mxAddField(s, name);
  mxSetField(s, 0, name, mxCreateString(text));
}
static mxArray *error_struct(void) {
  const RmVerifyErrorDetail *d = &captured.detail;
  mxArray *s = mxCreateStructMatrix(1, 1, 0, NULL);
  const double status = (double)captured.status;
  add_number(s, "status", mxDOUBLE_CLASS, &status, sizeof(status));
  add_text(s, "kind_name", rm_verify_error_kind_name(captured.status));
  char message[200];
  (void)snprintf(message, sizeof(message), "%s%s%s", d->field, d->field[0] != '\0' ? ": " : "", d->reason);
  add_text(s, "message", message);
  if ((d->set & RM_VERIFY_DETAIL_EXPECTED) != 0) { add_number(s, "expected", mxUINT64_CLASS, &d->expected, sizeof(d->expected)); }
  if ((d->set & RM_VERIFY_DETAIL_FOUND) != 0) { add_number(s, "found", mxUINT64_CLASS, &d->found, sizeof(d->found)); }
  if ((d->set & RM_VERIFY_DETAIL_INDEX) != 0) { add_number(s, "index", mxUINT64_CLASS, &d->index, sizeof(d->index)); }
  if ((d->set & RM_VERIFY_DETAIL_EXPECTED_VALUE) != 0) { add_number(s, "expected_value", mxDOUBLE_CLASS, &d->expected_value, sizeof(d->expected_value)); }
  if ((d->set & RM_VERIFY_DETAIL_FOUND_VALUE) != 0) { add_number(s, "found_value", mxDOUBLE_CLASS, &d->found_value, sizeof(d->found_value)); }
  if (d->field[0] != '\0') { add_text(s, "field", d->field); }
  if (d->reason[0] != '\0') { add_text(s, "reason", d->reason); }
  return s;
}
static const mxArray *member(const mxArray *a, size_t i, const char *name) {
  if (!mxIsStruct(a) || i >= mxGetNumberOfElements(a)) { invalid("Expected struct"); }
  const mxArray *value = mxGetField(a, (mwIndex)i, name);
  if (value == NULL) { invalid("Missing field"); }
  return value;
}
static double struct_number(const mxArray *a, size_t i, const char *name) {
  const mxArray *value = member(a, i, name);
  if (mxGetNumberOfElements(value) != 1) { invalid("Expected scalar field"); }
  return number(value, 0);
}
static uint64_t uint_field(const mxArray *a, size_t i, const char *name) {
  const mxArray *value = member(a, i, name);
  if (!mxIsUint64(value) || mxIsComplex(value) || mxGetNumberOfElements(value) != 1) {
    invalid("Expected uint64 field");
  }
  return ((const uint64_t *)mxGetData(value))[0];
}
static size_t vector_length(const mxArray *a) {
  if (!mxIsStruct(a)) { real_array(a); }
  if (mxGetNumberOfDimensions(a) > 2 ||
      (mxGetNumberOfElements(a) != 0 && mxGetM(a) != 1 && mxGetN(a) != 1)) {
    invalid("Expected vector");
  }
  return mxGetNumberOfElements(a);
}
static mxArray *utf8(const mxArray *a) {
  if (!mxIsChar(a) || (mxGetNumberOfElements(a) != 0 && mxGetM(a) != 1)) {
    invalid("Expected text row");
  }
  mxArray *result = NULL;
  mxArray *input[2] = {mxDuplicateArray(a), mxCreateString("UTF-8")};
  int status = mexCallMATLAB(1, &result, 2, input, "unicode2native");
  mxDestroyArray(input[0]); mxDestroyArray(input[1]);
  if (status != 0 || result == NULL || !mxIsUint8(result)) { invalid("Invalid UTF-8 text"); }
  return result;
}
static mxArray *byte_column(const uint8_t *data, size_t len) {
  if (len > (size_t)PTRDIFF_MAX) { invalid("Byte output is too large"); }
  mxArray *result = mxCreateNumericMatrix((mwSize)len, 1, mxUINT8_CLASS, mxREAL);
  if (len != 0) { memcpy(mxGetData(result), data, len); }
  return result;
}
typedef struct { uint8_t *data; size_t len; } Bytes;
static int32_t append_bytes(void *ctx, const uint8_t *data, size_t len) {
  Bytes *bytes = ctx;
  if (len > SIZE_MAX - bytes->len) { return 1; }
  bytes->data = mxRealloc(bytes->data, bytes->len + len + 1);
  memcpy(bytes->data + bytes->len, data, len);
  bytes->len += len;
  return 0;
}
static size_t file_capacity(const mxArray *path) {
  mxArray *input = mxDuplicateArray(path);
  mxArray *result = NULL;
  int status = mexCallMATLAB(1, &result, 1, &input, "dir");
  mxDestroyArray(input);
  size_t capacity = 0;
  if (status == 0 && result != NULL && mxGetNumberOfElements(result) == 1) {
    double value = mxGetScalar(member(result, 0, "bytes"));
    if (isfinite(value) && value >= 0 && value < (double)SIZE_MAX) { capacity = (size_t)value; }
  }
  if (result != NULL) { mxDestroyArray(result); }
  return capacity;
}
static int struct_is_single(const mxArray *value) {
  if (!mxIsStruct(value)) { return mxIsSingle(value); }
  const mxArray *cases = mxGetField(value, 0, "cases");
  if (cases == NULL || !mxIsStruct(cases) || mxGetNumberOfElements(cases) == 0) { return 0; }
  const mxArray *expected = mxGetField(cases, 0, "expected");
  return expected != NULL && mxIsSingle(expected);
}
#include "ricemath_verify_mex_table.h"
static mxArray *dispatch(const Entry *entry, int count, const mxArray *const *args) {
  if (count != entry->count) { invalid("Wrong argument count"); }
  if (entry->shape < 0) {
    int narrow = 0;
    for (int j = 0; j < count; ++j) { narrow = narrow || struct_is_single(args[j]); }
    return (narrow ? entry->narrow : entry->wide)(args, NULL);
  }
  const mxArray *shape = args[entry->shape];
  int narrow = 0;
  for (int j = 0; j < count; ++j) {
    if (!mxIsStruct(args[j])) {
      real_array(args[j]);
      if (mxGetNumberOfDimensions(args[j]) != mxGetNumberOfDimensions(shape) ||
          memcmp(mxGetDimensions(args[j]), mxGetDimensions(shape),
                 (size_t)mxGetNumberOfDimensions(shape) * sizeof(mwSize)) != 0) {
        invalid("Input shapes must match after broadcasting");
      }
      narrow = narrow || mxIsSingle(args[j]);
    }
  }
  return (narrow ? entry->narrow : entry->wide)(args, shape);
}
static mxArray *command(const char *name, int nrhs, const mxArray *prhs[]) {
  if (strcmp(name, "functions") == 0 && nrhs == 1) {
    const mwSize count = sizeof(names) / sizeof(names[0]);
    mxArray *result = mxCreateCellMatrix(1, count);
    for (mwIndex i = 0; i < count; ++i) { mxSetCell(result, i, mxCreateString(names[i])); }
    return result;
  }
  if (strcmp(name, "version") == 0 && nrhs == 1) { return mxCreateString(rm_verify_version()); }
  if ((strcmp(name, "error_kind") == 0 || strcmp(name, "error_kind_name") == 0) && nrhs == 2) {
    if (mxGetNumberOfElements(prhs[1]) != 1) { invalid("Expected a scalar code"); }
    const int32_t code = integer(number(prhs[1], 0));
    return strcmp(name, "error_kind") == 0 ? mxCreateDoubleScalar(rm_verify_error_kind(code)) :
      mxCreateString(rm_verify_error_kind_name(code));
  }
  return NULL;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
  char name[128];
  if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
      mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected a command name"); }
  (void)memset(&captured, 0, sizeof(captured));
  captured.active = nlhs == 2;
  mxArray *result = command(name, nrhs, prhs);
  if (result == NULL) {
    for (size_t j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
      if (strcmp(name, entries[j].name) == 0) {
        result = dispatch(&entries[j], nrhs - 1, prhs + 1);
        break;
      }
    }
  }
  if (result == NULL) { invalid("Unknown command or wrong argument count"); }
  if (nlhs == 0) { mxDestroyArray(result); return; }
  plhs[0] = result;
  if (nlhs == 2) {
    plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (captured.status != 0) {
      mxDestroyArray(plhs[0]);
      plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
      mxDestroyArray(plhs[1]);
      plhs[1] = error_struct();
    }
  }
}
