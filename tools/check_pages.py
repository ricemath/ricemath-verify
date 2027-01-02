"""Check the user pages of ricemath-verify. Standard library only. Use --self-test to test it."""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-verify/blob/main/"
LINKS = [
    ("Rust", "README.md"), ("Go", "go/README.md"),
    ("Python", "python/README.md"), ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"), ("R", "r/README.md"),
    ("Perl", "docs/perl.md"), ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"), ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"), ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"), ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"), ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
    ("COBOL", "cobol/README.md"), ("Blood", "blood/README.md"),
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
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
]
PAGES = [
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
    "fortran/README.md", "cobol/README.md", "java/README.md", "csharp/README.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
    "blood/README.md",
]
FUNCTIONS = "docs/pages/functions.md"
SPECIAL = {FUNCTIONS, "docs/pages/under-construction.md"}
PREP = "<!-- package: in preparation -->"
LANG_PAGES = {"kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"}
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
    words = [p.replace("`", "").strip().split("(")[0].split(" ")[0] for p in parts[1::2]]
    return [(re.split(r"::|\.", w)[-1], b) for w, b in zip(words, parts[2::2], strict=True)]


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    if PLAIN not in body:
        return None
    return " ".join(body.split(PLAIN, 1)[1].lstrip(" \n").split("\n\n")[0].split())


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
    errors += [f"{FUNCTIONS}: no ### header for function {fn}" for fn in names if fn not in found]
    errors += [f"{FUNCTIONS}: function {fn} has no In plain words paragraph"
               for fn in names if fn in found and not found[fn]]
    return found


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
    before, _, tail = text.rpartition("\n## Technical notes")
    head = before if before and "\n## " not in tail else text
    errors += [f"{rel}: banned text {w!r}" for w in BANNED if w in head]
    for line in head.splitlines():
        if not line.lstrip().startswith("|") and re.search(
            r"\b(?:not\s+(?:yet\s+)?on|not\s+in)\b.*\b"
            r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
            line,
            re.IGNORECASE,
        ):
            errors.append(f"{rel}: registry-absence text: {line.strip()}")
    if rel in LANG_PAGES and PREP in text:
        return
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
    paths = {root / p for p in PAGES} | set(root.glob("docs/*.md"))
    paths |= set(root.glob("docs/pages/*.md"))
    for path in sorted(paths):
        if path.is_file() and MARKER in path.read_text(encoding="utf-8"):
            check_page(root, path.relative_to(root).as_posix(), names, reference, errors)
    return errors


def make_tree(
    root: Path, page_fn: str, footer: str, extra: str, functions: str = ""
) -> None:
    """Build a small page tree for the self-test."""
    files = {
        "src/lib.rs": "pub use a::Thing;\npub use a::foo;\n",
        FUNCTIONS: functions
        or f"# x\n\n{LANGUAGES}\n\n## G\n\n### foo\n\n{PLAIN} It foos.\n\n{FOOTER}\n",
        "README.md": f"# x\n\n{LANGUAGES}\n\n{page_fn}## Release notes\n\n{extra}\n{footer}\n",
    }
    for rel, text in files.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")


def self_test() -> int:
    """Run each fault case and one good case."""
    good = f"### Foo\n\n{PLAIN} It foos.\n\n"
    cases = [
        ("ok", good, FOOTER, "", None),
        ("missing section", "", FOOTER, "", "no section"),
        ("changed words", f"### Foo\n\n{PLAIN} It bars.\n\n", FOOTER, "", "differs"),
        ("missing footer", good, MARKER, "", "footer"),
        ("banned text", good, FOOTER, "see PLAN.md", "banned"),
        ("registry absence", good, FOOTER, "The package is not on NuGet yet.", "registry-absence"),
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
        make_tree(Path(tmp), good, FOOTER, "", f"# x\n\n{LANGUAGES}\n\n{FOOTER}\n")
        if not any("no ### header" in e for e in check(Path(tmp))):
            print("self-test failed: functions.md without a header")
            return 1
    for rel, marked in (("kotlin/README.md", True), ("kotlin/README.md", False)):
        with tempfile.TemporaryDirectory() as tmp:
            make_tree(Path(tmp), good, FOOTER, "")
            page = Path(tmp, rel)
            page.parent.mkdir(parents=True, exist_ok=True)
            mark = PREP + "\n\n" if marked else ""
            page.write_text(
                f"# x\n\n{LANGUAGES}\n\n{mark}Text.\n\n## Release notes\n\nNone.\n\n{FOOTER}\n",
                encoding="utf-8",
            )
            faults = [e for e in check(Path(tmp)) if e.startswith(rel)]
            if bool(faults) == marked:
                print(f"self-test failed: language page, marker {marked}: {faults}")
                return 1
    print("check_pages self-test ok")
    return 0


def main() -> int:
    """Run the self-test or check the pages of this repository."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(Path(__file__).resolve().parent.parent)
    print("\n".join(f"check_pages: {e}" for e in errors) or "check_pages ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
