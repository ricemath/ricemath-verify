import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import * as functions from "../src/functions.ts";
const excel = new URL("../", import.meta.url);
function copy(): string {
  const dir = mkdtempSync(join(tmpdir(), "verify-addin-"));
  cpSync(excel, dir, { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], {
    encoding: "utf8",
    // Building also runs tsc; keep its budget below one minute on slower hosts.
    timeout: args[0] === "build" ? 30_000 : 10_000,
  });
}
await test("Given JSDoc, when checked, then metadata contains exactly 36 functions", (): void => {
  assert.equal(run(new URL(excel).pathname, "functions-json", "--check").status, 0);
  const data = JSON.parse(readFileSync(new URL("generated/functions.json", excel), "utf8")) as {
    functions: { id: string }[];
  };
  assert.equal(data.functions.length, 36);
  const source = readFileSync(new URL("src/register.ts", excel), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_0-9]+): functions\.(\w+),$/gm)];
  assert.deepEqual(ids.map((m) => m[1]).sort(), data.functions.map((f) => f.id).sort());
  for (const match of ids) assert.equal(typeof Reflect.get(functions, match[2] ?? ""), "function");
});
await test("Given changed param text, when checked, then failure names function and first line", (): void => {
  const dir = copy();
  const path = join(dir, "src/functions.ts");
  writeFileSync(
    path,
    readFileSync(path, "utf8").replace("@param x Value", "@param x Changed value"),
  );
  const result = run(dir, "functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(result.stderr, /CLASS.*line \d+/);
});
for (const [label, from, to] of [
  ["namespace", 'DefaultValue="VERIFY"', 'DefaultValue="OTHER"'],
  ["resource", "excel/src/functions.html", "missing.html"],
  ["XML", "</OfficeApp>", "</Wrong>"],
  ["version", "0.1.2.0", "0.2.0.0"],
  ["origin", "https://localhost:3000/", "https://example.invalid/"],
]) {
  await test(`Given wrong ${String(label)}, when manifest checked, then validation fails`, (): void => {
    const dir = copy();
    const path = join(dir, "manifest.xml");
    const original = readFileSync(path, "utf8");
    assert.ok(original.includes(from ?? ""));
    writeFileSync(path, original.replace(from ?? "", to ?? ""));
    assert.equal(run(dir, "check-manifest").status, 1);
  });
}
await test("Given sources, when built, then output retains imports and every runtime resource", (): void => {
  const dir = mkdtempSync(join(tmpdir(), "verify-dist-"));
  const result = run(new URL(excel).pathname, "build", dir);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  for (const file of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/verify.js",
    "wasm/js/number-types.js",
    "wasm/js/number-forms.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  ]) {
    assert.ok(readFileSync(join(dir, file)).length > 0, file);
  }
  assert.match(
    readFileSync(join(dir, "excel/src/engine.js"), "utf8"),
    /\.\.\/\.\.\/wasm\/js\/verify.js/,
  );
  if (process.env.RICEMATH_VERIFY_WASM)
    assert.ok(readFileSync(join(dir, "excel/src/ricemath_verify_wasm.wasm")).length > 0);
});
await test("Given manifest, when checked, then all resources are build outputs", (): void => {
  const result = run(new URL(excel).pathname, "check-manifest");
  assert.equal(result.status, 0, result.stderr);
});
for (const [label, from, to] of [
  ["description", "Classify a double by its bit pattern.", ""],
  [
    "param text",
    "@param x Value in its own units; any double, including NaN and infinities.",
    "@param x",
  ],
]) {
  await test(`Given missing ${String(label)}, when generating, then failure names function`, (): void => {
    const dir = copy();
    const path = join(dir, "src/functions.ts");
    writeFileSync(path, readFileSync(path, "utf8").replace(from ?? "", to ?? ""));
    const result = run(dir, "functions-json");
    assert.equal(result.status, 1);
    assert.match(result.stderr, /CLASS/);
  });
}
