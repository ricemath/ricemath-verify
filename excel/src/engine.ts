import { STATUS, VerifyError } from "../../wasm/js/verify.js";
import type { Verify } from "../../wasm/js/verify.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;

let current: Verify | undefined;
const defaultFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { code });
let errorFactory = defaultFactory;

export function setEngine(value: Verify): void {
  current = value;
}

export function engine(): Verify {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory = defaultFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof VerifyError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.message}`);
  }
}
