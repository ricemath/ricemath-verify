/* Made by tools/gen_php.py from capi/include/ricemath_verify.h. Do not edit by hand. */
typedef struct RmVerifyErrorDetail {
  int32_t code;
  uint32_t set;
  uint64_t expected;
  uint64_t found;
  uint64_t index;
  double expected_value;
  double found_value;
  char field[32];
  char reason[128];
} RmVerifyErrorDetail;
typedef struct RmVerifyUlpMaximum {
  double value;
  size_t index;
} RmVerifyUlpMaximum;
typedef struct rm_ratio {
  int64_t num;
  int64_t den;
} rm_ratio;
typedef struct RmVerifyTolerance {
  int32_t kind;
  double abs;
  double rel;
  uint64_t ulps;
} RmVerifyTolerance;
typedef struct RmVerifyTolerance_f32 {
  int32_t kind;
  float abs;
  float rel;
  uint64_t ulps;
} RmVerifyTolerance_f32;
typedef struct RmVerifyTier {
  size_t value;
  int32_t present;
} RmVerifyTier;
typedef struct RmVerifyGrowth {
  double exponent;
  double intercept;
} RmVerifyGrowth;
typedef struct RmVerifyGrowth_f32 {
  float exponent;
  float intercept;
} RmVerifyGrowth_f32;
typedef struct RmVerifyAbsMaximum {
  double value;
  size_t index;
} RmVerifyAbsMaximum;
typedef struct RmVerifyAbsMaximum_f32 {
  float value;
  size_t index;
} RmVerifyAbsMaximum_f32;
typedef struct RmVerifyDistanceMaximum {
  uint64_t value;
  size_t index;
} RmVerifyDistanceMaximum;
typedef struct RmVerifyTable {
  size_t columns;
  size_t header;
  size_t records;
} RmVerifyTable;
typedef struct RmVerifyCase {
  size_t index;
  double input;
  double expected;
  double got;
} RmVerifyCase;
typedef struct RmVerifyCase_f32 {
  size_t index;
  double input;
  float expected;
  float got;
} RmVerifyCase_f32;
typedef struct RmVerifyScore {
  RmVerifyTolerance tiers[3];
  int32_t axis;
  double lo;
  double hi;
  const RmVerifyCase *cases;
  size_t len;
} RmVerifyScore;
typedef struct RmVerifyScore_f32 {
  RmVerifyTolerance_f32 tiers[3];
  int32_t axis;
  double lo;
  double hi;
  const RmVerifyCase_f32 *cases;
  size_t len;
} RmVerifyScore_f32;
typedef struct RmVerifyAxis {
  int32_t kind;
  double lo;
  double hi;
} RmVerifyAxis;
typedef struct RmVerifyHistCase {
  double x;
  uint64_t ulps;
  int32_t present;
} RmVerifyHistCase;
typedef struct RmVerifyXBin {
  int32_t kind;
  size_t index;
} RmVerifyXBin;
typedef struct RmVerifyText {
  const uint8_t *data;
  size_t len;
} RmVerifyText;
typedef struct RmVerifyExpect {
  int32_t kind;
  RmVerifyText name;
  size_t line;
} RmVerifyExpect;
typedef int32_t (*RmVerifyWriter)(void *, const uint8_t *, size_t);
int32_t rm_verify_class(double x, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_class_f32(float x, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_class_match(double expected, double got, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_class_match_f32(float expected, float got, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_abs_error(double expected, double got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_abs_error_f32(float expected, float got, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_error(double expected, double got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_error_f32(float expected, float got, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_distance(double a, double b, uint64_t *out, int32_t *present, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_distance_f32(float a, float b, uint64_t *out, int32_t *present, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_size(double x, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_size_f32(float x, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_parse_f64(const uint8_t *text, size_t len, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_parse_f32(const uint8_t *text, size_t len, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_error(double oracle, double got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_error_f32(double oracle, float got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_signed_ulp_error(double oracle, double got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_signed_ulp_error_f32(double oracle, float got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_max_ulp_error(const double *oracle, size_t oracle_len, const double *got, size_t got_len, RmVerifyUlpMaximum *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_max_ulp_error_f32(const double *oracle, size_t oracle_len, const float *got, size_t got_len, RmVerifyUlpMaximum *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_parse_expect(const uint8_t *text, size_t len, RmVerifyExpect *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_parse_expect_f32(const uint8_t *text, size_t len, RmVerifyExpect *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_list(const uint8_t *text, size_t len, uint32_t separator, RmVerifyText *buffer, size_t capacity, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_list_f32(const uint8_t *text, size_t len, uint32_t separator, RmVerifyText *buffer, size_t capacity, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_write_repr_f64(RmVerifyWriter w, void *ctx, double x, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_write_repr_f32(RmVerifyWriter w, void *ctx, float x, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_x_bin(const RmVerifyAxis *axis, size_t bins, double x, RmVerifyXBin *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_x_bin_f32(const RmVerifyAxis *axis, size_t bins, double x, RmVerifyXBin *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_error_bin(size_t bins, uint64_t ulps, int32_t present, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_error_bin_f32(size_t bins, uint64_t ulps, int32_t present, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_merge_histograms(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, const RmVerifyAxis *from, const RmVerifyHistCase *from_cases, size_t from_len, uint64_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_merge_histograms_f32(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, const RmVerifyAxis *from, const RmVerifyHistCase *from_cases, size_t from_len, uint64_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_histogram_total(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, uint64_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_histogram_total_f32(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, uint64_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_error_quantile(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, uint64_t num, uint64_t den, RmVerifyTier *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_error_quantile_f32(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, uint64_t num, uint64_t den, RmVerifyTier *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_parse_table(const uint8_t *text, size_t len, RmVerifyTable *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_parse_table_f32(const uint8_t *text, size_t len, RmVerifyTable *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_read_file(const uint8_t *path, size_t len, uint8_t *buffer, size_t capacity, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_read_file_f32(const uint8_t *path, size_t len, uint8_t *buffer, size_t capacity, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_check(const RmVerifyTolerance *tolerance, double expected, double got, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_check_f32(const RmVerifyTolerance_f32 *tolerance, float expected, float got, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_first_passing(const RmVerifyTolerance *tiers, size_t len, double expected, double got, RmVerifyTier *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_first_passing_f32(const RmVerifyTolerance_f32 *tiers, size_t len, float expected, float got, RmVerifyTier *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_abs(double expected, double got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_abs_f32(float expected, float got, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_rel(double expected, double got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_rel_f32(float expected, float got, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_growth_fit(const double *sizes, size_t sizes_len, const double *errors, size_t errors_len, RmVerifyGrowth *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_growth_fit_f32(const float *sizes, size_t sizes_len, const float *errors, size_t errors_len, RmVerifyGrowth_f32 *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_write_summary(RmVerifyWriter w, void *ctx, const RmVerifyScore *score, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_write_summary_f32(RmVerifyWriter w, void *ctx, const RmVerifyScore_f32 *score, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_write_markdown(RmVerifyWriter w, void *ctx, const uint8_t *title, size_t title_len, const RmVerifyScore *score, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_write_markdown_f32(RmVerifyWriter w, void *ctx, const uint8_t *title, size_t title_len, const RmVerifyScore_f32 *score, size_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_l2_norm(const double *x, size_t len, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_l2_norm_f32(const float *x, size_t len, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_l1_norm(const double *x, size_t len, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_l1_norm_f32(const float *x, size_t len, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_l2_error(const double *expected, size_t expected_len, const double *got, size_t got_len, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_l2_error_f32(const float *expected, size_t expected_len, const float *got, size_t got_len, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_max_error(const double *expected, size_t expected_len, const double *got, size_t got_len, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_max_error_f32(const float *expected, size_t expected_len, const float *got, size_t got_len, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_max_abs_error(const double *expected, size_t expected_len, const double *got, size_t got_len, RmVerifyAbsMaximum *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_max_abs_error_f32(const float *expected, size_t expected_len, const float *got, size_t got_len, RmVerifyAbsMaximum_f32 *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_l1_error(const double *expected, size_t expected_len, const double *got, size_t got_len, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_l1_error_f32(const float *expected, size_t expected_len, const float *got, size_t got_len, float *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_max_ulp_distance(const double *expected, size_t expected_len, const double *got, size_t got_len, RmVerifyDistanceMaximum *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_max_ulp_distance_f32(const float *expected, size_t expected_len, const float *got, size_t got_len, RmVerifyDistanceMaximum *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_error_kind(int32_t code);
const char *rm_verify_error_kind_name(int32_t code);
const char *rm_verify_version(void);
int32_t rm_verify_abs_error_batch(const double *expected, size_t expected_len, const double *got, size_t got_len, double *output, size_t output_len, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_error_batch(const double *expected, size_t expected_len, const double *got, size_t got_len, double *output, size_t output_len, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_error_batch(const double *oracle, size_t oracle_len, const double *got, size_t got_len, double *output, size_t output_len, RmVerifyErrorDetail *detail);
int32_t rm_verify_signed_ulp_error_batch(const double *oracle, size_t oracle_len, const double *got, size_t got_len, double *output, size_t output_len, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_size_batch(const double *x, size_t x_len, double *output, size_t output_len, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_error_ratio(rm_ratio oracle, rm_ratio got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_error_i64(int64_t oracle, int64_t got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_signed_ulp_error_ratio(rm_ratio oracle, rm_ratio got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_signed_ulp_error_i64(int64_t oracle, int64_t got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_class_match_ratio(rm_ratio expected, rm_ratio got, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_class_match_i64(int64_t expected, int64_t got, int32_t *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_abs_error_ratio(rm_ratio expected, rm_ratio got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_abs_error_i64(int64_t expected, int64_t got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_error_ratio(rm_ratio expected, rm_ratio got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_rel_error_i64(int64_t expected, int64_t got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_abs_ratio(rm_ratio expected, rm_ratio got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_abs_i64(int64_t expected, int64_t got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_rel_ratio(rm_ratio expected, rm_ratio got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_min_rel_i64(int64_t expected, int64_t got, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_distance_ratio(rm_ratio a, rm_ratio b, uint64_t *out, int32_t *present, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_distance_i64(int64_t a, int64_t b, uint64_t *out, int32_t *present, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_size_ratio(rm_ratio x, double *out, RmVerifyErrorDetail *detail);
int32_t rm_verify_ulp_size_i64(int64_t x, double *out, RmVerifyErrorDetail *detail);
