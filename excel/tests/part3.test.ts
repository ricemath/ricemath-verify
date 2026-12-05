import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/verify.js";
import type { ScoreInput } from "../../wasm/js/verify.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { hex } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_VERIFY_WASM;
assert.ok(path, "RICEMATH_VERIFY_WASM must name the wasm module");
const w = await load(await readFile(path));
setEngine(w);
const api = w.f64;
const same = (actual: unknown, wanted: unknown): void => {
  if (typeof wanted === "number") {
    assert.equal(typeof actual, "number");
    assert.equal(hex(actual as number), hex(wanted));
  } else assert.deepEqual(actual, wanted);
};
const col = (...v: number[]): number[][] => v.map((x): number[] => [x]);
const tiers = [
  [0, 0, 0],
  [0, 0.5, 0.25],
  [1, 4, 0],
];
const axis = [1, 1, 100];
const score = [...tiers, axis, [0, 2, 3, 3.5], [1, 5, 7, 7]];
const scoreIn: ScoreInput = {
  tiers: [{ abs: 0, rel: 0 }, { abs: 0.5, rel: 0.25 }, { ulps: 4 }],
  axis: { scale: "log10", lo: 1, hi: 100 },
  cases: [
    { index: 0, input: 2, expected: 3, got: 3.5 },
    { index: 1, input: 5, expected: 7, got: 7 },
  ],
};
const tolIn = { abs: 0.5, rel: 0.25 };
const e1 = col(1, 2, 4);
const g1 = col(1.5, 2, 3);
const e2 = col(8, 0.5);
const g2 = col(8.25, 0.5);
await test("Given two valid inputs, when table functions run, then bits equal the wrapper", (): void => {
  for (const t of ["a\tb\n1\t2\n", "x\n3\n4\n5\n"])
    same(f.parse_table(t), [Object.values(api.parseTable(t))]);
});
await test("Given two host files, when read through wasm, then Io maps to the Excel error", async (): Promise<void> => {
  for (const url of [new URL(import.meta.url), new URL("replay.test.ts", import.meta.url)]) {
    await readFile(url);
    assert.throws((): unknown => api.readFile(url.pathname), { status: 4 });
    assert.throws((): unknown => f.read_file(url.pathname), { code: "#VALUE!" });
  }
});
await test("Given two valid inputs, when tolerance functions run, then bits equal the wrapper", (): void => {
  for (const [x, y] of [
    [3, 3.25],
    [-2, -2],
  ] as const) {
    same(f.check([[0, 0.5, 0.25]], x, y), api.check(tolIn, x, y));
    same(f.check([[1, 4, 0]], x, y), api.check({ ulps: 4 }, x, y));
    same(f.first_passing(tiers, x, y), api.firstPassing(x, y, scoreIn.tiers) ?? "");
    same(f.min_abs(x, y), api.minAbs(x, y));
    same(f.min_rel(x, y), api.minRel(x, y));
  }
});
await test("Given two valid inputs, when score and report functions run, then bits equal the wrapper", (): void => {
  const fit = api.growthFit([1, 2, 4], [1, 2, 4]);
  same(f.growth_fit(col(1, 2, 4), col(1, 2, 4)), [[fit.exponent, fit.intercept]]);
  const fit2 = api.growthFit([2, 8], [1, 4]);
  same(f.growth_fit(col(2, 8), col(1, 4)), [[fit2.exponent, fit2.intercept]]);
  same(f.write_summary(null, score), api.writeSummary(scoreIn));
  same(
    f.write_summary(null, score.slice(0, 5)),
    api.writeSummary({ ...scoreIn, cases: scoreIn.cases.slice(0, 1) }),
  );
  same(f.write_markdown(null, "T1", score), api.writeMarkdown("T1", scoreIn));
  same(f.write_markdown(null, "", score), api.writeMarkdown("", scoreIn));
});
await test("Given two valid inputs, when vector functions run, then bits equal the wrapper", (): void => {
  for (const [x, y] of [
    [e1, g1],
    [e2, g2],
  ] as const) {
    const [a, b] = [x.flat(), y.flat()];
    same(f.l2_norm(x), api.l2Norm(a));
    same(f.l1_norm(y), api.l1Norm(b));
    same(f.rel_l2_error(x, y), api.relL2Error(a, b));
    same(f.rel_max_error(x, y), api.relMaxError(a, b));
    same(f.rel_l1_error(x, y), api.relL1Error(a, b));
    const m = api.maxAbsError(a, b);
    same(f.max_abs_error(x, y), [[m.value, m.index]]);
    const u = api.maxUlpDistance(a, b);
    same(f.max_ulp_distance(x, y), [[Number(u.distance), u.index]]);
  }
});
await test("Given one bad input per module, when a function runs, then Excel receives its error", (): void => {
  assert.throws((): unknown => f.parse_table("a\tb\n1\n"), { code: "#VALUE!" });
  assert.throws((): unknown => f.read_file("/no/such/dir/file"), { code: "#VALUE!" });
  assert.throws((): unknown => f.check([[2, 0, 0]], 1, 1), { code: "#NUM!" });
  assert.throws(
    (): unknown =>
      f.first_passing(
        [
          [0, 0, 0],
          [1, -1, 0],
        ],
        1,
        1,
      ),
    { code: "#NUM!" },
  );
  assert.throws((): unknown => f.growth_fit(col(1), col(1)), { code: "#NUM!" });
  assert.throws((): unknown => f.write_summary(null, tiers), { code: "#NUM!" });
  assert.throws((): unknown => f.write_markdown(null, "t", tiers), { code: "#NUM!" });
  assert.throws((): unknown => f.l2_norm(col(1, NaN)), { code: "#NUM!" });
  assert.throws((): unknown => f.rel_l2_error(col(1), col(1, 2)), { code: "#NUM!" });
});
