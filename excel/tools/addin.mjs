import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(excel, "..");
const read = (path) => readFileSync(resolve(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  const matrix = type === "Range" || type.endsWith("[][]");
  const base = type.replace(/\[\]/gu, "");
  return {
    type: ["number", "string", "boolean"].includes(base) ? base : "any",
    dimensionality: matrix ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(excel, "src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*(?:export\s+)?function\s+(\w+)\s*\(([^)]*)\)\s*:\s*([^\s{]+)\s*\{/gu,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gmu, "").trim();
      const id = /@customfunction\s+(\w+)/u.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split(/\s*@/u)[0].replace(/\s+/gu, " ").trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3]
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [name, type] = p.trim().split(/\s*:\s*/u);
          const text = new RegExp(`@param\\s+${name}\\b([^@]*)`, "u").exec(doc)?.[1].trim();
          if (!text) fail(`${id}: @param ${name} needs text`);
          return { name, description: text.replace(/\s+/gu, " "), ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (!functions.length) fail("No @customfunction blocks found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = `${JSON.stringify(data, null, 2)}\n`;
  const path = resolve(excel, "generated/functions.json");
  if (check) {
    const old = existsSync(path) ? read("generated/functions.json").split("\n") : [];
    const lines = text.split("\n");
    const line = lines.findIndex((value, i) => value !== old[i]);
    if (line >= 0 || old.length !== lines.length) {
      const index = line < 0 ? lines.length : line;
      const id = [
        ...lines
          .slice(0, index + 1)
          .join("\n")
          .matchAll(/"id": "([^"]+)"/gu),
      ].at(-1)?.[1];
      fail(`${id ?? "functions.json"}: first difference at line ${index + 1}`);
    }
  } else {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
}
// This deliberately accepts only the XML subset used by this static manifest.
function xml(text) {
  const stack = [];
  let roots = 0;
  const clean = text.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/gu, "");
  const tokens = clean.match(/<[^>]*>|[^<]+/gu) ?? [];
  if (tokens.join("") !== clean) fail("manifest: malformed XML");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/u.test(token)
      )
        fail("manifest: malformed XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<>]*"|'[^'<>]*'))*)\s*(\/?)>$/u.exec(
      token,
    );
    if (!tag) fail("manifest: malformed XML tag");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("manifest: mismatched XML tag");
    } else {
      if (!stack.length) roots++;
      const attrs = [...tag[3].matchAll(/([\w:.-]+)\s*=/gu)].map((m) => m[1]);
      if (new Set(attrs).size !== attrs.length) fail("manifest: duplicate XML attribute");
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("manifest: incomplete XML");
}
const resources = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function checkManifest() {
  const text = read("manifest.xml");
  xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/iu.test(text))
    fail("manifest: Id must be a GUID");
  const version = JSON.parse(read("package.json")).version;
  if (!text.includes(`<Version>${version}.0</Version>`))
    fail("manifest: Version must equal package version plus .0");
  if (
    !/<bt:String\b[^>]*id="Functions.Namespace"[^>]*DefaultValue="VERIFY"/u.test(text) ||
    !/<Namespace resid="Functions.Namespace"\s*\/>/u.test(text)
  )
    fail("manifest: namespace must be VERIFY");
  for (const match of text.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*DefaultValue="([^"]+)"/gu)) {
    const url = new URL(match[1]);
    const source = resources[url.pathname.slice(1)];
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !source ||
      !existsSync(resolve(excel, source))
    )
      fail(`manifest: missing build resource ${match[1]}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  functionsJson(false);
  checkManifest();
  const target = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(excel, "tsconfig.json"), "--rootDir", root, "--outDir", target],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0)
    fail(`tsc failed: ${result.error?.message ?? result.status}`);
  const files = {
    ...resources,
    "manifest.xml": "manifest.xml",
    "wasm/js/verify.js": "../wasm/js/verify.js",
    "wasm/js/number-types.js": "../wasm/js/number-types.js",
    "wasm/js/number-forms.js": "../wasm/js/number-forms.js",
  };
  for (const [dest, source] of Object.entries(files)) {
    if (source.endsWith(".ts")) continue;
    const path = resolve(target, dest);
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(resolve(excel, source), path);
  }
  const wasm = resolve(root, "target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, resolve(target, "excel/src/ricemath_verify_wasm.wasm"));
  else console.log("SKIPPED: ricemath_verify_wasm.wasm is not built");
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
