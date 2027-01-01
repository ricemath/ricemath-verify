import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/verify.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { at, fixture, hex, number, results, slots } from "./lib/fixtures.ts";
const rows = await results();
const path = process.env.RICEMATH_VERIFY_WASM;
assert.ok(path, "RICEMATH_VERIFY_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);
const text = (values: number[]): string => new TextDecoder().decode(Uint8Array.from(values));
const integer = (bits: bigint): number | string =>
  bits <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(bits) : String(bits);
function histogram(a: number[], b: bigint[]): (number | string)[][] {
  return [
    a.slice(0, 3),
    ...Array.from({ length: at(a, 3) }, (_, i): (number | string)[] => [
      at(a, 4 + 3 * i),
      integer(at(b, 5 + 3 * i)),
      at(a, 6 + 3 * i),
    ]),
  ];
}
const tolerances = (a: number[], bits: bigint[], from: number, n: number): (number | string)[][] =>
  Array.from({ length: n }, (_, i): (number | string)[] => {
    const k = from + 4 * i;
    return at(a, k) === 1 ? [1, integer(at(bits, k + 3)), 0] : [0, at(a, k + 1), at(a, k + 2)];
  });
function scoreRange(a: number[], bits: bigint[], from: number): (number | string)[][] {
  const rows = tolerances(a, bits, from, 3);
  rows.push(a.slice(from + 12, from + 15));
  for (let i = from + 15; i < a.length; i += 4) rows.push(a.slice(i, i + 4));
  return rows;
}
const column = (v: number[]): number[][] => v.map((x): number[] => [x]);
function argumentsOf(name: string, bits: bigint[]): unknown[] {
  const a = bits.map(number);
  if (name.startsWith("parse_") || name === "read_file") return [text(a)];
  if (
    [
      "growth_fit",
      "rel_l2_error",
      "rel_max_error",
      "rel_l1_error",
      "max_abs_error",
      "max_ulp_distance",
    ].includes(name)
  )
    return [column(a.slice(1, 1 + at(a, 0))), column(a.slice(1 + at(a, 0)))];
  switch (name) {
    case "check":
      return [tolerances(a, bits, 0, 1), at(a, 4), at(a, 5)];
    case "first_passing":
      return [tolerances(a, bits, 2, (a.length - 2) / 4), at(a, 0), at(a, 1)];
    case "write_summary":
      return [null, scoreRange(a, bits, 0)];
    case "write_markdown":
      return [null, text(a.slice(1, 1 + at(a, 0))), scoreRange(a, bits, 1 + at(a, 0))];
    case "l2_norm":
    case "l1_norm":
      return [column(a)];
    case "list":
      return [text(a.slice(1)), String.fromCodePoint(at(a, 0))];
    case "max_ulp_error":
      return [[a.slice(1, 1 + at(a, 0))], [a.slice(1 + at(a, 0))]];
    case "x_bin":
      return [[a.slice(0, 3)], a[3], a[4]];
    case "error_bin":
      return [a[0], a[2] === 1 ? integer(at(bits, 1)) : ""];
    case "histogram_total":
      return [histogram(a, bits)];
    case "error_quantile":
      return [histogram(a.slice(2), bits.slice(2)), integer(at(bits, 0)), integer(at(bits, 1))];
    case "merge_histograms": {
      const split = 4 + 3 * at(a, 3);
      return [histogram(a, bits), histogram(a.slice(split), bits.slice(split))];
    }
    default:
      return a;
  }
}
function expected(name: string, bits: bigint[]): unknown {
  const a = bits.map(number);
  if (name.startsWith("write_repr")) return text(a);
  switch (name) {
    case "class_match":
    case "check":
      return a[0] === 1;
    case "first_passing":
    case "error_quantile":
      return a[1] === 1 ? a[0] : "";
    case "parse_table":
      return [a.slice(0, 3)];
    case "growth_fit":
    case "max_abs_error":
      return [a.slice(0, 2)];
    case "max_ulp_distance":
      return [[integer(at(bits, 0)), at(a, 1)]];
    case "write_summary":
    case "write_markdown":
    case "read_file":
      return text(a);
    case "ulp_distance":
      return a[1] === 1 ? integer(at(bits, 0)) : "";
    case "histogram_total":
      return integer(at(bits, 0));
    case "merge_histograms":
      return bits.map((v): (number | string)[] => [integer(v)]);
    case "max_ulp_error":
    case "x_bin":
      return [a];
    default:
      return expectedFields(name, a);
  }
}
function expectedFields(name: string, a: number[]): unknown {
  switch (name) {
    case "parse_expect":
      return [[a[0], a[0] === 2 ? text(a.slice(1)) : "", a[0] === 3 ? a[1] : ""]];
    case "list": {
      const items: string[][] = [];
      for (let i = 0; i < a.length; i += at(a, i) + 1)
        items.push([text(a.slice(i + 1, i + 1 + at(a, i)))]);
      return items;
    }
    default:
      return a[0];
  }
}
function exact(actual: unknown, wanted: unknown): void {
  if (typeof wanted === "number") {
    assert.equal(typeof actual, "number");
    assert.equal(hex(actual as number), hex(wanted));
  } else if (Array.isArray(wanted)) {
    assert.ok(Array.isArray(actual));
    assert.equal(actual.length, wanted.length);
    for (const [i, value] of wanted.entries()) exact(actual[i], value);
  } else assert.equal(actual, wanted);
}
await test("Given fixture results, when bound functions run, then bits and Excel errors agree", (): void => {
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const [, type, id, label, input, output, status] of rows) {
    if (type === "f32" && ![28, 32].includes(Number(id))) continue;
    const name = at(wrapper.functionNames, Number(id));
    const fn = Reflect.get(functions, name) as ((...args: unknown[]) => unknown) | undefined;
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const args = argumentsOf(name, slots(input ?? ""));
    // The wasm target has no filesystem; host read_file rows yield Io (docs/wasm.md).
    if (status !== "0" || name === "read_file")
      assert.throws(
        (): unknown => fn(...args),
        { code: name === "read_file" || (Number(status) & 255) > 2 ? "#VALUE!" : "#NUM!" },
        label,
      );
    else exact(fn(...args), expected(name, slots(output ?? "")));
    replayed++;
  }
  assert.ok(replayed > 0);
  assert.deepEqual(Object.fromEntries(unbound), {}, "every R line needs a custom function");
  for (const member of Object.keys(wrapper.f64).filter((m): boolean => m !== "call")) {
    // Excel cells carry numbers and text, not bigint or ratio records. The sheet uses plain
    // double precision members; precision suffixes belong to the JavaScript package.
    const base = member.replace(/(?:F32|Ratio|I64)$/u, "");
    if (base !== member && typeof Reflect.get(wrapper.f64, base) === "function") {
      const plain = base.replace(/[A-Z]/gu, (c): string => `_${c.toLowerCase()}`);
      assert.equal(typeof Reflect.get(functions, plain), "function");
      continue;
    }
    const name = member.replace(/[A-Z]/gu, (c): string => `_${c.toLowerCase()}`);
    const fn: unknown = Reflect.get(functions, name);
    assert.equal(typeof fn, "function", `wrapper member ${member} has no custom function`);
  }
  for (const id of [4, 5, 6, 7, 8, 9, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35])
    assert.equal(typeof Reflect.get(functions, at(wrapper.functionNames, id)), "function");
  console.log(
    `Excel replay: ${String(replayed)} rows with equal bits; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
await test("Given nine fixture files, when read, then every row has a transcript record", async (): Promise<void> => {
  const keys = "exact values fft signed growth merge repr_f32 min vector_l1".split(" ");
  const files =
    "exact values fft fractional_signed growth histogram_merge repr_f32 tolerance_min vector_l1".split(
      " ",
    );
  for (const [i, file] of files.entries()) {
    const key = at(keys, i);
    const source = await fixture(`tests/${i < 3 ? "fixtures" : "data"}/${file}.tsv`);
    const count = rows.filter((r): boolean => at(r, 3).startsWith(`${key}:`)).length;
    assert.equal(count, source.length, key);
  }
});
await test("Given invalid integers and delimiters, when dispatched, then Excel receives NUM", (): void => {
  for (const value of [-1, 0.5, NaN, Infinity, 2 ** 53, "-1", "18446744073709551616"])
    assert.throws((): number => functions.error_bin(8, value), { code: "#NUM!" });
  for (const value of [0.5, NaN, Infinity, 2 ** 32])
    assert.throws((): number => functions.error_bin(value, 0), { code: "#NUM!" });
  assert.throws((): string[][] => functions.list("a,b", ",extra"), { code: "#NUM!" });
});
