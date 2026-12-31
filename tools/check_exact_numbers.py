# Exact numbers: in each file of tools/exact_scope.txt a decimal literal must be exact
# (an integer or a fraction with a power of two as denominator: 2.0, 0.125, 1e3) or carry a mark
# in a `//` comment that starts with it: `cited: SOURCE` (one line), `cited-begin: SOURCE` ...
# `cited-end` (many lines), `exact-ok: REASON` (a tolerance or a limit),
# `exact-ok-begin: REASON` ... `exact-ok-end` (a table of constants with its formula).
# A mark needs text after the colon.
# Code after a line `#[cfg(test)]` is not read. Use: python3 -I tools/check_exact_numbers.py
# with the option --self-test for the test.
"""Check that decimal literals in the Rust files of the exact scope are exact or marked."""

import re
import sys
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
MARK = re.compile(r"(cited-begin|cited-end|exact-ok-begin|exact-ok-end|cited|exact-ok)(:|$)(.*)")
TOKEN = re.compile(
    r"(?P<ident>[A-Za-z_][A-Za-z0-9_]*)"
    r"|(?P<radix>0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<dec>\d[\d_]*(?:\.(?!\.)(?![A-Za-z_])[\d_]*)?(?:[eE][+-]?[\d_]+)?"
    r"(?:_?(?:f32|f64|i8|i16|i32|i64|i128|isize|u8|u16|u32|u64|u128|usize))?)"
)
FLOAT_SUFFIX = re.compile(r"_?f(?:32|64)$")


def skip_block(text: str, i: int, code: list[str]) -> int:
    """Return the index after a nested block comment that starts at i; keep newlines."""
    depth = 0
    n = len(text)
    while i < n:
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            code.append("\n" if text[i] == "\n" else " ")
            i += 1
    return i


def skip_raw(text: str, i: int, code: list[str]) -> int:
    """Return the index after a raw string at i, or -1 when none starts there."""
    m = re.compile(r'b?r(#*)"').match(text, i)
    if not m or (i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_")):
        return -1
    end = text.find('"' + m.group(1), m.end())
    end = len(text) if end < 0 else end + 1 + len(m.group(1))
    code.extend("\n" if c == "\n" else " " for c in text[i:end])
    return end


def skip_string(text: str, i: int, code: list[str]) -> int:
    """Return the index after a string literal whose quote is at i."""
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    j = min(j + 1, len(text))
    code.extend("\n" if c == "\n" else " " for c in text[i:j])
    return j


def skip_char(text: str, i: int, code: list[str]) -> int:
    """Return the index after a character literal at i, or i when it is a lifetime."""
    m = re.compile(r"'(?:\\.[^']*|[^'\\])'").match(text, i)
    if not m:
        return i
    code.extend(" " * (m.end() - i))
    return m.end()


def skip_line_comment(text: str, i: int, comments: dict[int, str], line: int) -> int:
    """Store the text of a `//` comment at i and return the index of its newline."""
    end = text.find("\n", i)
    end = len(text) if end < 0 else end
    comments[line] = text[i + 2 : end].strip()
    return end


def strip(text: str) -> tuple[list[str], dict[int, str]]:
    """Return the code lines (comments and literals blanked) and the `//` comment of each line."""
    code: list[str] = []
    comments: dict[int, str] = {}
    i = 0
    while i < len(text):
        line = text.count("\n", 0, i) + 1
        j = skip_raw(text, i, code) if text[i] in "rb" else -1
        if j < 0 and text.startswith("//", i):
            j = skip_line_comment(text, i, comments, line)
        elif j < 0 and text.startswith("/*", i):
            j = skip_block(text, i, code)
        elif j < 0 and text[i] == '"':
            j = skip_string(text, i, code)
        elif j < 0 and text[i] == "'":
            j = skip_char(text, i, code)
        if j > i:
            i = j
            continue
        code.append(text[i])
        i += 1
    return "".join(code).split("\n"), comments


def is_decimal(tok: str) -> bool:
    """Tell whether a number token is a decimal literal."""
    return "." in tok or "e" in tok or "E" in tok or bool(FLOAT_SUFFIX.search(tok))


def is_exact(tok: str) -> bool:
    """Tell whether the decimal value is an integer or has a power of two as denominator."""
    body = FLOAT_SUFFIX.sub("", tok).replace("_", "")
    if body.endswith("."):
        body += "0"
    den = Fraction(Decimal(body.replace(".e", ".0e").replace(".E", ".0E"))).denominator
    return den & (den - 1) == 0


def literals(line: str) -> list[str]:
    """Return the decimal literals of one code line."""
    found = []
    for m in TOKEN.finditer(line):
        tok = m.group("dec")
        if not tok or not is_decimal(tok):
            continue
        before = line[: m.start()]
        if before.endswith(".") and not before.endswith(".."):
            continue
        found.append(tok)
    return found


def read_mark(comment: str) -> tuple[str, str] | None:
    """Return (name, text) when the comment starts with a mark."""
    m = MARK.match(comment)
    return (m.group(1), m.group(3).strip()) if m else None


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the Rust text."""
    lines, comments = strip(text)
    errors: list[str] = []
    cited = exact = False
    for no, line in enumerate(lines, 1):
        if line.strip() == "#[cfg(test)]":
            break
        mark = read_mark(comments.get(no, ""))
        ok = cited or exact
        if mark:
            kind, why = mark
            if not why and not kind.endswith("-end"):
                errors.append(f"{name}:{no}: mark {kind} has no text")
            ok = ok or kind in ("cited", "exact-ok")
            cited = {"cited-begin": True, "cited-end": False}.get(kind, cited)
            exact = {"exact-ok-begin": True, "exact-ok-end": False}.get(kind, exact)
            ok = ok or cited or exact
        if not ok:
            errors.extend(
                f"{name}:{no}: literal {tok} is not exact; use a fraction or mark"
                for tok in literals(line)
                if not is_exact(tok)
            )
    return errors


PASS_CASES = [
    "let x = 1.0 / 3.0;",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.1 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\nlet x = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = 'x'; let d = '\\n'; 0.5",
]
FAIL_CASES = [
    ("0.3333333333333333", "t:1: literal 0.3333333333333333 is not exact; use a fraction or mark"),
    ("0.1_f64", None),
    ("0.1f32", None),
    ("1e-7", None),
    ("2.5e-3", None),
    ("3.1_41", None),
    ("1_000.1", None),
    ("1.1e0", None),
    ("0.1; // cited:", None),
    ("0.1; // exact-ok:", None),
    ("// cited-begin:\n1", None),
    ("// cited-begin: a\n// cited-end\n0.1", None),
    ("0.1; // note: cited: x", None),
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"pass case failed: {c!r}" for c in PASS_CASES if check_text("t", c)]
    for case, message in FAIL_CASES:
        errs = check_text("t", case)
        if not errs or (message and errs[0] != message):
            bad.append(f"fail case not caught: {case!r} -> {errs}")
    print("\n".join(bad) if bad else "check_exact_numbers self-test: ok")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Check the files of the scope; return the exit code."""
    if "--self-test" in argv:
        return self_test()
    errors: list[str] = []
    paths = [p.strip() for p in Path(SCOPE).read_text(encoding="utf-8").splitlines() if p.strip()]
    for path in paths:
        try:
            errors.extend(check_text(path, Path(path).read_text(encoding="utf-8")))
        except OSError:
            errors.append(f"{path}: not a file")
            break
    print("\n".join(errors) if errors else "check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
