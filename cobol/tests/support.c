/* Test support only: reads the result rows of the C library and converts numbers exactly.
   All calls of the library under test are in the COBOL programs. */
#define _DEFAULT_SOURCE 1
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void t_narrow(const double *in, float *out, const uint64_t *n);
void t_widen(const float *in, double *out, const uint64_t *n);
void t_int(const double *in, uint64_t *out);
void t_num(const uint64_t *in, double *out);
void t_tobytes(const double *in, uint8_t *out, const uint64_t *n);
void t_frombytes(const uint8_t *const *in, double *out, const uint64_t *n);
int t_next(const char *path, char *ty, int32_t *fn, char *id, double *args, uint64_t *nargs, double *want, uint64_t *nwant,
           int32_t *status, char *field);

void t_narrow(const double *in, float *out, const uint64_t *n) {
  for (uint64_t i = 0; i < *n; i++) out[i] = (float)in[i];
}
void t_widen(const float *in, double *out, const uint64_t *n) {
  for (uint64_t i = 0; i < *n; i++) out[i] = (double)in[i];
}
void t_int(const double *in, uint64_t *out) { *out = (uint64_t)*in; }
void t_num(const uint64_t *in, double *out) { *out = (double)*in; }
void t_tobytes(const double *in, uint8_t *out, const uint64_t *n) {
  for (uint64_t i = 0; i < *n; i++) out[i] = (uint8_t)in[i];
}
void t_frombytes(const uint8_t *const *in, double *out, const uint64_t *n) {
  for (uint64_t i = 0; i < *n; i++) out[i] = (double)(*in)[i];
}

static uint64_t hex_list(const char *s, double *out) {
  uint64_t n = 0;
  while (*s != '\0' && *s != '-') {
    char *end = NULL;
    uint64_t bits = strtoull(s, &end, 16);
    memcpy(&out[n++], &bits, sizeof bits);
    s = *end == ',' ? end + 1 : end;
  }
  return n;
}

static void pad(char *to, size_t width, const char *from) {
  size_t len = strlen(from);
  memset(to, ' ', width);
  memcpy(to, from, len < width ? len : width);
}

/* Returns 1 for a row, 0 at the END line, -1 for a missing or cut file. */
int t_next(const char *path, char *ty, int32_t *fn, char *id, double *args, uint64_t *nargs, double *want, uint64_t *nwant,
           int32_t *status, char *field) {
  static FILE *file = NULL;
  static char *line = NULL;
  static size_t capacity = 0;
  char *part[8];
  if (file == NULL) file = fopen(path, "r");
  if (file == NULL || getline(&line, &capacity, file) < 0) return -1;
  if (strncmp(line, "END ", 4) == 0) return 0;
  line[strcspn(line, "\n")] = '\0';
  char *rest = line;
  for (int i = 0; i < 8; i++) {
    part[i] = strsep(&rest, "\t");
    if (part[i] == NULL) return -1;
  }
  pad(ty, 3, part[1]);
  *fn = (int32_t)strtol(part[2], NULL, 10);
  pad(id, 32, part[3]);
  *nargs = hex_list(part[4], args);
  *nwant = hex_list(part[5], want);
  *status = (int32_t)strtol(part[6], NULL, 10);
  pad(field, 32, strcmp(part[7], "-") == 0 ? "" : part[7]);
  return 1;
}
