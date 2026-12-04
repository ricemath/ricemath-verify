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
static void checked(int32_t code, const RmVerifyErrorDetail *detail) {
  if (code != 0) {
    char identifier[96];
    (void)snprintf(identifier, sizeof(identifier), "ricemath:verify:%s", rm_verify_error_kind_name(code));
    mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
  }
}
#include "ricemath_verify_mex_table.h"

static mxArray *dispatch(const Entry *entry, int count, const mxArray *const *args) {
  if (count != entry->count) { invalid("Wrong argument count"); }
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
  if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
      mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected a command name"); }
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
  if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
