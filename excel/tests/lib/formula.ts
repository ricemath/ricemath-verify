import * as f from "../../src/functions.ts";

type Cell = number | string | boolean;
type Argument = Cell | Cell[][];
type Call = (...args: Argument[]) => unknown;

/** Split text at the commas that are outside braces and quotes. */
function splitArguments(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let quoted = false;
  let current = "";
  for (const ch of text) {
    if (ch === '"') quoted = !quoted;
    if (!quoted && ch === "{") depth += 1;
    if (!quoted && ch === "}") depth -= 1;
    if (!quoted && depth === 0 && ch === ",") {
      parts.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  if (current.trim() !== "") parts.push(current.trim());
  return parts;
}

function parseCell(text: string): Cell {
  const t = text.trim();
  if (t.startsWith('"')) return t.slice(1, -1).replaceAll('""', '"');
  if (t === "TRUE") return true;
  if (t === "FALSE") return false;
  return Number(t);
}

/** Read one formula argument: a number, a quoted text or a {a,b;c,d} constant. */
export function parseArgument(text: string): Argument {
  const t = text.trim();
  if (!t.startsWith("{")) return parseCell(t);
  return t
    .slice(1, -1)
    .split(";")
    .map((row): Cell[] => splitArguments(row).map(parseCell));
}

/** Format a number as the page shows it: whole numbers in full, others with 12 digits. */
export function formatNumber(x: number): string {
  if (Number.isInteger(x) && Math.abs(x) < 2 ** 53) return String(x);
  return String(Number(x.toPrecision(12)));
}

function formatValue(value: unknown): string {
  if (typeof value === "number") return formatNumber(value);
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (typeof value === "string") return value === "" ? "(empty text)" : value;
  if (Array.isArray(value)) {
    return value
      .map((row: unknown): string =>
        Array.isArray(row) ? row.map(formatValue).join(", ") : formatValue(row),
      )
      .join("; ");
  }
  return String(value);
}

/** Evaluate a formula such as =VERIFY.ABS_ERROR(1,2) and return the text of the cell. */
export function evaluate(formula: string): string {
  const match = /^=VERIFY\.([A-Z0-9_]+)\((.*)\)$/su.exec(formula.trim());
  if (!match?.[1]) throw new Error(`not a VERIFY formula: ${formula}`);
  const fn = (f as unknown as Record<string, Call | undefined>)[match[1].toLowerCase()];
  if (!fn) throw new Error(`no function for ${formula}`);
  try {
    return formatValue(fn(...splitArguments(match[2] ?? "").map(parseArgument)));
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    return `${String(error.code)} ${error.message}`;
  }
}

/** Return each [code, output] pair of the Example paragraphs of a page. */
export function exampleBlocks(page: string): [string, string][] {
  const pairs: [string, string][] = [];
  const pattern = /\*\*Example:\*\*\n\n```[a-z]*\n(.*?)\n```\n\n```text\n(.*?)\n```/gsu;
  for (const m of page.matchAll(pattern)) pairs.push([m[1] ?? "", m[2] ?? ""]);
  return pairs;
}
