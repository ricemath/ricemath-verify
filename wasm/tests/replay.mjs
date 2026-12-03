import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, VerifyError } from "../js/verify.js";
const module = await WebAssembly.compile(await readFile(process.argv[2] ?? "target/wasm/ricemath_verify_wasm.wasm"));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const m = await load(module);
const transcript = await readFile(process.argv[3] ?? "target/wasm/fixture_results.tsv", "utf8");
const slots = s => s === "-" ? [] : s.split(",").map(h => {
  assert.match(h, /^[0-9a-f]{16}$/u);
  return BigInt("0x" + h);
});
const hex = out => {
  const v = new DataView(out.buffer, out.byteOffset, out.byteLength);
  return Array.from({length: out.length}, (_, i) => v.getBigUint64(8 * i, true).toString(16).padStart(16, "0")).join(",") || "-";
};
let count = 0, end = false, differences = 0;
const seen = new Set();
const hostFiles = new Set(["tests/fixtures/values.tsv", "tests/fixtures/fft.tsv", "tests/fixtures/missing.tsv", "tests/fixtures"]);
for (const line of transcript.trimEnd().split("\n")) {
  assert(!end, "data after END");
  if (line.startsWith("END ")) {
    assert.equal(Number(line.slice(4)), count, "END count");
    end = true;
    continue;
  }
  const c = line.split("\t");
  assert.equal(c.length, 8, "R columns");
  const [tag, ty, f, id, input, output, code, detail] = c;
  assert.equal(tag, "R");
  assert(["f64", "f32", "-"].includes(ty));
  const name = m.functionNames[Number(f)];
  assert(name, "unknown function number");
  seen.add(Number(f));
  const args = slots(input);
  slots(output);
  let status = 0, actual = "-", field = "-";
  try { actual = hex(m[ty === "f32" ? "f32" : "f64"].call(name, args)); }
  catch (e) {
    if (!(e instanceof VerifyError)) throw e;
    status = e.status;
    field = e.input || "-";
  }
  let expected = Number(code), expectedOutput = output, expectedField = detail;
  if (name === "read_file") {
    const bytes = new BigUint64Array(args);
    const values = new Float64Array(bytes.buffer);
    const path = String.fromCharCode(...values);
    assert(hostFiles.has(path), "unlisted host-only file");
    expected = 4; expectedOutput = "-"; expectedField = "-";
  }
  if (status !== expected || actual !== expectedOutput || field !== expectedField) {
    if (differences++ < 20) console.error(id, ty, name, {status, expected, actual, expectedOutput, field, expectedField});
  }
  count++;
}
assert(end, "missing END");
assert.equal(seen.size, m.functionNames.length, "function without a fixture row");
assert.equal(differences, 0, "fixture differences");
for (const p of [m.f64, m.f32]) {
  assert.equal(p.absError(1.5, 1.75), p.call("abs_error", [1.5, 1.75])[0]);
  assert.equal(p.class(1.5), p.call("class", [1.5])[0]);
  assert.equal(p.parseF64("1.5"), p.call("parse_f64", [49, 46, 53])[0]);
}
console.log("wasm replay: " + count + " fixture rows with equal bits");

