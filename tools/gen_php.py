"""Make php/src/declarations.h from the C header of the library."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_verify.h"
OUTPUT = ROOT / "php" / "src" / "declarations.h"
NOTE = "/* Made by tools/gen_php.py from capi/include/ricemath_verify.h. Do not edit by hand. */"


def strip_comments(text: str) -> str:
    """Return the text without C comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def keep(line: str) -> bool:
    """Tell if a header line belongs in the declarations."""
    stripped = line.strip()
    if not stripped or stripped.startswith("#"):
        return False
    return stripped not in ('extern "C" {', "}")


def type_names(lines: list[str]) -> list[str]:
    """Return the name of each typedef in the lines."""
    names: list[str] = []
    for line in lines:
        closing = re.match(r"^\} (\w+);$", line)
        simple = re.match(r"^typedef .*\(\*(\w+)\)", line) or re.match(r"^typedef .* (\w+);$", line)
        found = closing or simple
        if found:
            names.append(found.group(1))
    return names


def build(header_text: str) -> str:
    """Return the text of the declarations file."""
    lines = [ln.rstrip() for ln in strip_comments(header_text).splitlines() if keep(ln)]
    names = type_names(lines)
    if not names or not any(ln.startswith("int32_t rm_verify_") for ln in lines):
        message = "the header has no types or no functions"
        raise ValueError(message)
    if len(names) != len(set(names)):
        message = "a type is declared twice"
        raise ValueError(message)
    return NOTE + "\n" + "\n".join(lines) + "\n"


def main(argv: list[str]) -> int:
    """Write the file, or with --check compare it."""
    text = build(HEADER.read_text(encoding="utf-8"))
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != text:
            message = "php/src/declarations.h is not current: run python3 tools/gen_php.py\n"
            sys.stderr.write(message)
            return 1
        return 0
    OUTPUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
