import { load } from "../../wasm/js/verify.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

const associations = {
  CLASS: functions.class,
  CLASS_MATCH: functions.class_match,
  ABS_ERROR: functions.abs_error,
  REL_ERROR: functions.rel_error,
  ULP_DISTANCE: functions.ulp_distance,
  ULP_SIZE: functions.ulp_size,
  PARSE_F64: functions.parse_f64,
  PARSE_F32: functions.parse_f32,
  PARSE_EXPECT: functions.parse_expect,
  LIST: functions.list,
  WRITE_REPR_F64: functions.write_repr_f64,
  WRITE_REPR_F32: functions.write_repr_f32,
  ULP_ERROR: functions.ulp_error,
  SIGNED_ULP_ERROR: functions.signed_ulp_error,
  MAX_ULP_ERROR: functions.max_ulp_error,
  X_BIN: functions.x_bin,
  ERROR_BIN: functions.error_bin,
  MERGE_HISTOGRAMS: functions.merge_histograms,
  HISTOGRAM_TOTAL: functions.histogram_total,
  ERROR_QUANTILE: functions.error_quantile,
  PARSE_TABLE: functions.parse_table,
  READ_FILE: functions.read_file,
  CHECK: functions.check,
  FIRST_PASSING: functions.first_passing,
  MIN_ABS: functions.min_abs,
  MIN_REL: functions.min_rel,
  GROWTH_FIT: functions.growth_fit,
  WRITE_SUMMARY: functions.write_summary,
  WRITE_MARKDOWN: functions.write_markdown,
  L2_NORM: functions.l2_norm,
  L1_NORM: functions.l1_norm,
  REL_L2_ERROR: functions.rel_l2_error,
  REL_MAX_ERROR: functions.rel_max_error,
  REL_L1_ERROR: functions.rel_l1_error,
  MAX_ABS_ERROR: functions.max_abs_error,
  MAX_ULP_DISTANCE: functions.max_ulp_distance,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_verify_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": "invalidNumber",
      "#N/A": "notAvailable",
      "#VALUE!": "invalidValue",
    } as const;
    return new CustomFunctions.Error(CustomFunctions.ErrorCode[codes[code]], message);
  });
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
