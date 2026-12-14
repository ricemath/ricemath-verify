"""Check the user pages of ricemath-verify. Standard library only. Use --self-test to test it."""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-verify/blob/main/"
UC = "docs/pages/under-construction.md#"
LINKS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R (under construction)", UC + "r"),
    ("Perl", "docs/perl.md"),
    ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"),
    ("Excel", "docs/excel.md"),
    ("PHP (under construction)", UC + "php"),
    ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in LINKS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARKER = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGE_DIRS = ["docs", "docs/pages"]
FUNCTIONS = "docs/pages/functions.md"
SPECIAL = {FUNCTIONS, "docs/pages/under-construction.md"}
PLAIN = "**In plain words:**"


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def read(root: Path, rel: str) -> str:
    """Read a text file below root."""
    return (root / rel).read_text(encoding="utf-8")


def root_functions(root: Path) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names: list[str] = []
    for use in re.findall(r"^pub use [^;]*;", read(root, "src/lib.rs"), re.MULTILINE):
        words = re.findall(r"\b[a-z][a-z0-9_]*\b", use.split("::", 1)[-1])
        names += [n for n in words if n not in ("pub", "use", "crate", "self")]
    return sorted(set(names) - {"error", "float", "metric"})


def sections(text: str) -> list[tuple[str, str]]:
    """Return (header name, body) for each ## to #### header."""
    parts = re.split(r"^#{2,4} +(.*)$", text, flags=re.MULTILINE)
    out = []
    for i in range(1, len(parts), 2):
        word = parts[i].replace("`", "").strip().split("(")[0].split(" ")[0]
        out.append((re.split(r"::|\.", word)[-1], parts[i + 1]))
    return out


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    if PLAIN not in body:
        return None
    after = body.split(PLAIN, 1)[1].lstrip(" \n")
    return " ".join(after.split("\n\n")[0].split())


def documented(text: str, names: list[str]) -> dict[str, str | None]:
    """Map each documented function to its plain-words paragraph."""
    found: dict[str, str | None] = {}
    for head, body in sections(text):
        for fn in names:
            if norm(head) in (norm(fn), "new" + norm(fn)):
                found.setdefault(fn, plain(body))
    return found


def check_functions(root: Path, names: list[str], errors: list[str]) -> dict[str, str | None]:
    """Check that functions.md documents every function."""
    found = documented(read(root, FUNCTIONS), names)
    for fn in names:
        if fn not in found:
            errors.append(f"{FUNCTIONS}: no ### header for function {fn}")
        elif not found[fn]:
            errors.append(f"{FUNCTIONS}: function {fn} has no In plain words paragraph")
    return found


def banned_text(text: str) -> list[str]:
    """Return the banned words found outside a last Technical notes section."""
    head = text
    if "\n## Technical notes" in text:
        before, tail = text.rsplit("\n## Technical notes", 1)
        if "\n## " not in tail:
            head = before
    return [w for w in BANNED if w in head]


def check_page(
    root: Path, rel: str, names: list[str], reference: dict[str, str | None], errors: list[str]
) -> None:
    """Check one user page."""
    text = read(root, rel)
    if LANGUAGES not in text:
        errors.append(f"{rel}: the Languages line is missing")
    if FOOTER not in text:
        errors.append(f"{rel}: the footer is missing")
    if rel in SPECIAL:
        return
    if "\n## Release notes" not in text:
        errors.append(f"{rel}: the ## Release notes section is missing")
    errors += [f"{rel}: banned text {w!r}" for w in banned_text(text)]
    mine = documented(text, names)
    errors += [
        f"{rel}: the In plain words paragraph of {fn} differs from functions.md"
        for fn, para in mine.items()
        if para != reference.get(fn)
    ]
    skipped: set[str] = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(n) for n in re.split(r"[\s,`]+", line) if n}
    errors += [
        f"{rel}: function {fn} has no section and is not in a Not in this language line"
        for fn in names
        if fn not in mine and norm(fn) not in skipped
    ]


def check(root: Path) -> list[str]:
    """Return all faults of the pages below root."""
    errors: list[str] = []
    names = root_functions(root)
    reference = check_functions(root, names, errors)
    paths = {root / p for p in PAGES}
    for folder in PAGE_DIRS:
        paths |= set((root / folder).glob("*.md"))
    for path in sorted(paths):
        if path.is_file() and MARKER in path.read_text(encoding="utf-8"):
            check_page(root, path.relative_to(root).as_posix(), names, reference, errors)
    return errors


def put(root: Path, rel: str, text: str) -> None:
    """Write a file below root."""
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def make_tree(root: Path, page_fn: str, footer: str, extra: str) -> None:
    """Build a small page tree for the self-test."""
    put(root, "src/lib.rs", "pub use a::Thing;\npub use a::foo;\n")
    body = f"# x\n\n{LANGUAGES}\n\n## G\n\n### foo\n\n{PLAIN} It foos.\n\n{FOOTER}\n"
    put(root, FUNCTIONS, body)
    page = f"# x\n\n{LANGUAGES}\n\n{page_fn}## Release notes\n\n{extra}\n{footer}\n"
    put(root, "README.md", page)


def self_test() -> int:
    """Run each fault case and one good case."""
    good = f"### Foo\n\n{PLAIN} It foos.\n\n"
    cases = [
        ("ok", good, FOOTER, "", None),
        ("missing section", "", FOOTER, "", "no section"),
        ("changed words", f"### Foo\n\n{PLAIN} It bars.\n\n", FOOTER, "", "differs"),
        ("missing footer", good, MARKER, "", "footer"),
        ("banned text", good, FOOTER, "see PLAN.md", "banned"),
        ("not in language", "Not in this language: foo\n\n", FOOTER, "", None),
    ]
    for name, page_fn, footer, extra, want in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_tree(root, page_fn, footer, extra)
            errors = check(root)
            bad = bool(errors) if want is None else not any(want in e for e in errors)
            if bad:
                print(f"self-test failed: {name}: {errors}")
                return 1
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        make_tree(root, good, FOOTER, "")
        put(root, FUNCTIONS, f"# x\n\n{LANGUAGES}\n\n{FOOTER}\n")
        if not any("no ### header" in e for e in check(root)):
            print("self-test failed: functions.md without a header")
            return 1
    print("check_pages self-test ok")
    return 0


def main() -> int:
    """Run the self-test or check the pages of this repository."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(Path(__file__).resolve().parent.parent)
    for error in errors:
        print(f"check_pages: {error}")
    if not errors:
        print("check_pages ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
