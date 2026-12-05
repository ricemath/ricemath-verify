import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): { text: string; line: number } {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `docs/excel.md: missing ${after}`);
  const fence = document.indexOf(`\n\`\`\`${language}\n`, start);
  assert.ok(fence >= 0, `docs/excel.md: missing ${language} block`);
  const content = fence + language.length + 5;
  const end = document.indexOf("\n```", content);
  assert.ok(end >= 0, "docs/excel.md: missing closing fence");
  return {
    text: document.slice(content, end) + "\n",
    line: document.slice(0, content).split("\n").length,
  };
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text", marker);
  const lines = expected.text.split("\n");
  const actual = output.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    assert.equal(actual[i], lines[i], `docs/excel.md: line ${String(expected.line + i)}`);
  }
}

await test("Given the guide, when the wasm example runs, then every output line matches", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_VERIFY_WASM;
  assert.ok(wasm, "RICEMATH_VERIFY_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given one changed output line, when compared, then the document line is named", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const expected = block(document, "text", marker);
  const lines = expected.text.split("\n");
  for (let i = 0; i < lines.length - 1; i++) {
    const changed = [...lines];
    changed[i] = `${changed[i] ?? ""} changed`;
    assert.throws((): void => { { { { { { { { { { compareOutput(document, c; }ha; }ng; }ed; }.j; }oi; }n(; }"\; }n"; })); }, {
      message: new RegExp(`docs/excel\\.md: line ${String(expected.line + i)}\\b`,  { u"), {      { );
  { }
   {; } sser {; } .thr {; } ws(( {; } : vo {; } d => {; } compar; }e { utput; }( { ocume; }n { , ""); }, { /docs\/ex { el; }\.md: l { ne; }/u);
   { ss; }ert.thr { ws; }(
    ( { : ; }void => { co; }mpareOutput(; }document, ex; }pected.text ; }+ "extra\n"); },
    /docs\/excel\.md: line/u,
  );
});

await test("Given the example source, when read in the guide, then it is identical", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const source = readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(block(document, "ts", marker).text, source);
});

await test("Given generated metadata, when reading the guide, then every function is documented", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const documented = [...document.matchAll(/^\| `VERIFY\.([A-Z_0-9]+)` \|/gmu)].map(
    (match): string => match[1] ?? "",
  );
  assert.deepEqual(documented.sort(), metadata.functions.map((fn): string => fn.id).sort());
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  assert.match(document, /Owner steps/u);
  assert.doesNotMatch(document, /TODO/u);
});
