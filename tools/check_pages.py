"""Check the user pages of ricemath-verify. Standard library only. Use --self-test to test it."""

import glob
import os
import re
import sys
import tempfile

LANGUAGES = "**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb)"
FOOTER = """---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->"""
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
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
FUNCTIONS = "docs/pages/functions.md"
SPECIAL = {FUNCTIONS, "docs/pages/under-construction.md"}
PLAIN = "**In plain words:**"


def norm(name):
    return name.replace("_", "").lower()


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8") as handle:
        return handle.read()


def root_functions(root):
    names = []
    for use in re.findall(r"^pub use [^;]*;", read(root, "src/lib.rs"), re.MULTILINE):
        names += [
            n
            for n in re.findall(r"\b[a-z][a-z0-9_]*\b", use.split("::", 1)[-1])
            if n not in ("pub", "use", "crate", "self")
        ]
    return sorted(set(names) - {"error", "float", "metric"})


def sections(text):
    """Return (header name, body) for each ## to #### header."""
    parts = re.split(r"^#{2,4} +(.*)$", text, flags=re.MULTILINE)
    out = []
    for i in range(1, len(parts), 2):
        word = parts[i].replace("`", "").strip().split("(")[0].split(" ")[0]
        out.append((re.split(r"::|\.", word)[-1], parts[i + 1]))
    return out


def plain(body):
    if PLAIN not in body:
        return None
    after = body.split(PLAIN, 1)[1].lstrip(" \n")
    return " ".join(after.split("\n\n")[0].split())


def documented(text, names):
    found = {}
    for head, body in sections(text):
        for fn in names:
            key = norm(head)
            if key == norm(fn) or key == "new" + norm(fn):
                found.setdefault(fn, plain(body))
    return found


def check_functions(root, names, errors):
    found = documented(read(root, FUNCTIONS), names)
    for fn in names:
        if fn not in found:
            errors.append(FUNCTIONS + ": no ### header for function " + fn)
        elif not found[fn]:
            errors.append(
                FUNCTIONS + ": function " + fn + " has no In plain words paragraph"
            )
    return found


def check_page(root, rel, names, reference, errors):
    text = read(root, rel)
    if LANGUAGES not in text:
        errors.append(rel + ": the Languages line is missing")
    if FOOTER not in text:
        errors.append(rel + ": the footer is missing")
    if rel in SPECIAL:
        return
    if "\n## Release notes" not in text:
        errors.append(rel + ": the ## Release notes section is missing")
    head = text
    if "\n## Technical notes" in text:
        before, tail = text.rsplit("\n## Technical notes", 1)
        if "\n## " not in tail:
            head = before
    for word in BANNED:
        if word in head:
            errors.append(rel + ": banned text " + repr(word))
    mine = documented(text, names)
    for fn, para in mine.items():
        if para != reference.get(fn):
            errors.append(
                rel
                + ": the In plain words paragraph of "
                + fn
                + " differs from functions.md"
            )
    skipped = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(n) for n in re.split(r"[\s,`]+", line) if n}
    for fn in names:
        if fn not in mine and norm(fn) not in skipped:
            errors.append(
                rel
                + ": function "
                + fn
                + " has no section and is not in a Not in this language line"
            )


def check(root):
    errors = []
    names = root_functions(root)
    reference = check_functions(root, names, errors)
    for pattern in PAGES:
        for path in sorted(glob.glob(os.path.join(root, pattern))):
            rel = os.path.relpath(path, root)
            if MARKER in read(root, rel):
                check_page(root, rel, names, reference, errors)
    return errors


def put(root, rel, text):
    path = os.path.join(root, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def make_tree(
    root, page_fn="### Foo\n\n" + PLAIN + " It foos.\n\n", footer=FOOTER, extra=""
):
    put(root, "src/lib.rs", "pub use a::{Thing, foo};\n")
    put(
        root,
        FUNCTIONS,
        "# x\n\n"
        + LANGUAGES
        + "\n\n## G\n\n### foo\n\n"
        + PLAIN
        + " It foos.\n\n"
        + FOOTER
        + "\n",
    )
    put(
        root,
        "README.md",
        "# x\n\n"
        + LANGUAGES
        + "\n\n"
        + page_fn
        + "## Release notes\n\n"
        + extra
        + "\n"
        + footer
        + "\n",
    )


def self_test():
    cases = [
        ("ok", {}, None),
        ("missing section", {"page_fn": ""}, "no section"),
        (
            "changed words",
            {"page_fn": "### Foo\n\n" + PLAIN + " It bars.\n\n"},
            "differs",
        ),
        ("missing footer", {"footer": MARKER}, "footer"),
        ("banned text", {"extra": "see PLAN.md"}, "banned"),
        ("not in language", {"page_fn": "Not in this language: foo\n\n"}, None),
    ]
    for name, kwargs, want in cases:
        with tempfile.TemporaryDirectory() as root:
            make_tree(root, **kwargs)
            errors = check(root)
            if want is None:
                ok = not errors
            else:
                ok = any(want in e and "README.md" in e for e in errors)
            if not ok:
                print("self-test failed: " + name + ": " + str(errors))
                return 1
    with tempfile.TemporaryDirectory() as root:
        make_tree(root)
        put(root, FUNCTIONS, "# x\n\n" + LANGUAGES + "\n\n" + FOOTER + "\n")
        if not any("no ### header" in e for e in check(root)):
            print("self-test failed: functions.md without a header")
            return 1
    print("check_pages self-test ok")
    return 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    errors = check(root)
    for error in errors:
        print("check_pages: " + error)
    if not errors:
        print("check_pages ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
