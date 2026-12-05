import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
export function at<T>(values: readonly T[], i: number): T {
  const value = values[i];
  assert.notEqual(value, undefined, `missing slot ${String(i)}`);
  return value as T;
}
export function slots(text: string): bigint[] {
  if (text === "-") return [];
  return text.split(",").map((hex): bigint => {
    assert.match(hex, /^[0-9a-f]{16}$/u);
    return BigInt(`0x${hex}`);
  });
}
export function number(bits: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, bits, true);
  return view.getFloat64(0, true);
}
export function hex(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}
export async function fixture(path: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../../${path}`, import.meta.url), "utf8");
  const lines = text.trimEnd().split("\n");
  return lines
    .filter((line): boolean => !line.startsWith("#") && !/^(function|transform)\t/u.test(line))
    .map((line): string[] => line.replace(/\r$/u, "").split("\t"));
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_VERIFY_RESULTS;
  assert.ok(path, "RICEMATH_VERIFY_RESULTS must name the native fixture results");
  const lines = (await readFile(path, "utf8")).trimEnd().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`, "complete transcript required");
  return lines.map((line): string[] => {
    const fields = line.split("\t");
    assert.equal(fields.length, 8);
    assert.equal(fields[0], "R");
    slots(at(fields, 4));
    slots(at(fields, 5));
    return fields;
  });
}
