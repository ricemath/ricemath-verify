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
  const count = at(a, 3);
  return [
    a.slice(0, 3),
    ...Array.from({ length: count }, (_, i): (number | string)[] => [
      at(a, 4 + 3 * i),
      integer(at(b, 5 + 3 * i)),
      at(a, 6 + 3 * i),
    ]),
  ];
}
function argumentsOf(name: string, bits: bigint[]): unknown[] {
  const a = bits.map(number);
  switch (name) {
    case "parse_f64":
    case "parse_f32":
    case "parse_expect":
      return [text(a)];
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
  switch (name) {
    case "class_match":
      return a[0] === 1;
    case "ulp_distance":
      return a[1] === 1 ? integer(at(bits, 0)) : "";
    case "histogram_total":
      return integer(at(bits, 0));
    case "error_quantile":
      return a[1] === 1 ? a[0] : "";
    case "merge_histograms":
      return bits.map((v): (number | string)[] => [integer(v)]);
    case "max_ulp_error":
      return [a];
    case "x_bin":
      return [a];
    case "write_repr_f64":
    case "write_repr_f32":
      return text(a);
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
    wanted.forEach((value: unknown, i: number): void => {
      exact(actual[i], value);
    });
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
    if (status !== "0")
      assert.throws(
        (): unknown => fn(...args),
        { code: (Number(status) & 255) <= 2 ? "#NUM!" : "#VALUE!" },
        label,
      );
    else {
      try {
        exact(fn(...args), expected(name, slots(output ?? "")));
      } catch (error) {
        throw new Error(`${String(label)} ${name}`, { cause: error });
      }
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  for (const id of [4, 5, 6, 7, 8, 9, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35])
    assert.equal(typeof Reflect.get(functions, at(wrapper.functionNames, id)), "function");
  console.log(
    `Excel replay: ${String(replayed)} rows with equal bits; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given nine fixture files, when read, then every row has a transcript record", async (): Promise<void> => {
  for (const [key, file] of Object.entries({
    exact: "fixtures/exact",
    values: "fixtures/values",
    fft: "fixtures/fft",
    signed: "data/fractional_signed",
    growth: "data/growth",
    merge: "data/histogram_merge",
    repr_f32: "data/repr_f32",
    min: "data/tolerance_min",
    vector_l1: "data/vector_l1",
  })) {
    const source = await fixture(`tests/${file}.tsv`);
    assert.equal(
      rows.filter((r): boolean => at(r, 3).startsWith(`${key}:`)).length,
      source.length,
      key,
    );
  }
});

await test("Given invalid integers and delimiters, when dispatched, then Excel receives NUM", (): void => {
  for (const value of [-1, 0.5, NaN, Infinity, 2 ** 53, "-1", "18446744073709551616"])
    assert.throws((): number => functions.error_bin(8, value), { code: "#NUM!" });
  for (const value of [0.5, NaN, Infinity, 2 ** 32])
    assert.throws((): number => functions.error_bin(value, 0), { code: "#NUM!" });
  assert.throws((): string[][] => functions.list("a,b", ",extra"), { code: "#NUM!" });
});
