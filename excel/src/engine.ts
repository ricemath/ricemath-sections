import { SectionsError, STATUS } from "../../wasm/js/sections.js";
import type { Sections } from "../../wasm/js/sections.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: Sections | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

/** Set the loaded wasm wrapper for custom functions. */
export function setEngine(value: Sections): void {
  currentEngine = value;
}

/** Return the loaded wrapper, failing until initialization completes. */
export function engine(): Sections {
  if (!currentEngine) throw new Error("Sections engine is not set");
  return currentEngine;
}

/** Set the Office.js error constructor adapter. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Map wrapper faults to Excel errors while preserving unrelated exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof SectionsError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** Build an Excel error value for one cell of an array result. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
