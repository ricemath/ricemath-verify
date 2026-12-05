import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/verify.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => unknown): void {
  try {
    const value = evaluate();
    const text = typeof value === "number" ? value.toPrecision(12) : String(value);
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    console.log(`${formula} | ${String(error.code)} | ${error.message}`);
  }
}

console.log("Formula | Cell value (12 significant digits) | Error message");
cell("=VERIFY.ABS_ERROR(1.5,1.75)", (): number => f.abs_error(1.5, 1.75));
cell("=VERIFY.ULP_SIZE(1)", (): number => f.ulp_size(1));
cell("=VERIFY.L2_NORM({3;4})", (): number => f.l2_norm([[3], [4]]));
cell("=VERIFY.ULP_ERROR(1,1)", (): number => f.ulp_error(1, 1));
cell("=VERIFY.MIN_REL(4,5)", (): number => f.min_rel(4, 5));
cell("=VERIFY.REL_ERROR(0,1)", (): number => f.rel_error(0, 1));
cell('=VERIFY.PARSE_TABLE("")', (): number[][] => f.parse_table(""));
