import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, mkdir, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { load, STATUS, VerifyError } from "../../wasm/js/verify.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { abs_error, class as classify, class_match, rel_error } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_VERIFY_WASM;
assert.ok(path, "RICEMATH_VERIFY_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("Given the wasm engine, when dispatched, then metric results match exactly", (): void => {
  assert.equal(engine(), wrapper);
  const edges = [
    NaN,
    -Infinity,
    -Number.MAX_VALUE,
    -Number.MIN_VALUE,
    -0,
    0,
    Number.MIN_VALUE,
    1,
    Number.MAX_VALUE,
    Infinity,
  ];
  for (const x of edges) {
    assert.equal(classify(x), wrapper.f64.class(x));
    for (const got of edges) {
      assert.equal(class_match(x, got), wrapper.f64.classMatch(x, got));
    }
  }
  for (const [expected, got] of [
    [1, 1.5],
    [-0, 0],
    [Number.MIN_VALUE, 0],
  ] as const) {
    assert.ok(Object.is(abs_error(expected, got), wrapper.f64.absError(expected, got)));
  }
  for (const [expected, got] of [
    [4, 5],
    [Number.MAX_VALUE, -Number.MAX_VALUE],
    [Number.MIN_VALUE, 0],
  ] as const) {
    assert.ok(Object.is(rel_error(expected, got), wrapper.f64.relError(expected, got)));
  }
});

await test("Given invalid inputs or overflow, when dispatched, then Excel receives NUM", (): void => {
  assert.throws((): number => rel_error(0, 1), { code: "#NUM!", message: /expected/ });
  assert.throws((): number => abs_error(NaN, Infinity), { code: "#NUM!", message: /expected/ });
  assert.throws((): number => abs_error(1, Infinity), { code: "#NUM!", message: /got/ });
  assert.throws((): number => abs_error(Number.MAX_VALUE, -Number.MAX_VALUE), { code: "#NUM!" });
});

await test("Given other failures, when called, then VALUE maps only wrapper errors", (): void => {
  const ordinary = new Error("unchanged");
  assert.throws(
    (): never =>
      call((): never => {
        throw ordinary;
      }),
    (error: unknown): boolean => error === ordinary,
  );
  for (const status of [STATUS.FORMAT, STATUS.IO, STATUS.BAD_CALL]) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new VerifyError(status, "other", "text", "bad data");
        }),
      { code: "#VALUE!", message: /text.*bad data/ },
    );
  }
});

await test("Given an Office error factory, when mapped, then its error is thrown", (): void => {
  const officeError = { code: "#NUM!", message: "Office error" };
  setErrorFactory((code: string, message: string): unknown => {
    assert.equal(code, "#NUM!");
    assert.match(message, /expected/);
    return officeError;
  });
  try {
    assert.throws(
      (): number => rel_error(0, 1),
      (error: unknown): boolean => error === officeError,
    );
  } finally {
    setErrorFactory();
  }
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf('step "Excel: functions.json'));

await test("Given absent Excel tools, when prerequisites run, then the gate fails early", async (): Promise<void> => {
  const prerequisites = gate.slice(gate.indexOf("fail()"), gate.indexOf("\nrequire_tools "));
  assert.ok(prerequisites.includes("require_tools()"));
  const directory = await mkdtemp(join(tmpdir(), "excel-prerequisites-"));
  try {
    for (const name of ["@types/node", "typescript-eslint"]) {
      await mkdir(join(directory, "node_modules", name), { recursive: true });
    }
    for (const tool of ["tsc", "eslint", "prettier", "node"]) {
      const result = spawnSync(
        "bash",
        [
          "-c",
          `set -euo pipefail
command() { [[ "$2" != '${tool}' ]]; }
perl() { :; }
python3() { :; }
cargo() { :; }
Rscript() { :; }
rustup() { printf '%s\\n' thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; }
${prerequisites}
require_tools tsc eslint prettier node`,
        ],
        { encoding: "utf8", timeout: 1000, env: { ...process.env, JS_TOOLS: directory } },
      );
      assert.ifError(result.error);
      assert.equal(result.status, 1, result.stderr);
      assert.equal(result.stderr, `MISSING TOOL: ${tool}\n`);
      assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
    }
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

await test("Given a lint exception without rule or reason, when checked, then file and line fail", (): void => {
  const checker = /perl -ne '([^']+)'/.exec(excelGate)?.[1];
  assert.ok(checker);
  const directive = ["eslint", "disable"].join("-");
  for (const comment of [
    `// ${directive}`,
    `// ${directive}-next-line rule`,
    `// ${directive}-next-line -- reason`,
    `// ${directive}-next-line -- -- reason`,
  ]) {
    const result = spawnSync("perl", ["-ne", checker, "-"], {
      input: `${comment}\n`,
      encoding: "utf8",
      timeout: 10_000,
    });
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /-:1: lint exception/);
  }
  const valid = spawnSync("perl", ["-ne", checker, "-"], {
    input: `// ${directive}-next-line @typescript-eslint/no-explicit-any -- boundary\n`,
    encoding: "utf8",
    timeout: 10_000,
  });
  assert.equal(valid.status, 0, valid.stderr);
});
