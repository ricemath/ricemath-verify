"""Register of the sources and methods of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail when the register and the generated files are wrong
python3 -I tools/bibliography.py --write   write the generated files

Inputs: docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/methods/*.md,
docs/missing-citations.txt, docs/bibliography/first-gaps.txt, src/*.rs, spec/*.yaml.
Outputs: docs/bibliography/works.bib, docs/pages/bibliography.md, the `# References` part of the
rustdoc of each public function, a Sources line for each function in docs/pages/functions.md and
one line in README.md. The form is explained in docs/bibliography/README.md.
"""

import argparse
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
FN_KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"none": 0, "via": 1, "direct": 2}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
SELF_CONTAINED = {"definition", "derived"}
BIB_TYPES = {"paper": "article", "book": "book", "report": "techreport"}
README_BEGIN = "<!-- bibliography:begin -->"
README_END = "<!-- bibliography:end -->"
PAGE = "docs/pages/bibliography.md"
FUNCTIONS_PAGE = "docs/pages/functions.md"
READ_WORDS = {
    "direct": "read directly",
    "via": "not read; taken from another work that was read",
    "none": "nobody read it",
}


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.lower()).strip().replace(" ", "-")


def load_toml(root: pathlib.Path, rel: str, errors: list[str]) -> dict:
    """Read a TOML file; report a missing or bad file."""
    try:
        return tomllib.loads((root / rel).read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        errors.append(f"{rel}: cannot read: {error}")
        return {}


def load_lines(root: pathlib.Path, rel: str) -> list[str]:
    """Return the non-empty lines of a text file, or an empty list."""
    path = root / rel
    if not path.is_file():
        return []
    return [x for x in path.read_text(encoding="utf-8").splitlines() if x.strip()]


def scan(lines: list[str]) -> list[tuple[int, str, str]]:
    """Return (line index, indent, name) of each public function before the test module."""
    found, owner = [], None
    for i, line in enumerate(lines):
        if line.startswith("#[cfg(test)]"):
            break
        if line.startswith("impl"):
            match = re.match(r"impl\b(?:<[^{]*?>)?\s*(\w+)", line)
            owner = None if " for " in line or not match else match[1]
        elif line.startswith("}"):
            owner = None
        match = re.match(r"(\s*)pub (?:const )?fn (\w+)", line)
        if match and (match[1] == "" or owner):
            found.append((i, match[1], match[2] if match[1] == "" else f"{owner}::{match[2]}"))
    return found


def public_functions(root: pathlib.Path) -> dict[str, str]:
    """Map each public function name (`name` or `Type::name`) to its module."""
    found: dict[str, str] = {}
    for path in sorted((root / "src").glob("*.rs")):
        for _, _, name in scan(path.read_text(encoding="utf-8").splitlines()):
            found[name] = path.stem
    return found


def lookup(entries: dict, name: str) -> dict | None:
    """Return the entry of a function, or the entry of its type."""
    if name in entries:
        return entries[name]
    return entries.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None


def method_headings(root: pathlib.Path, cache: dict[str, set[str]], target: str) -> bool:
    """Return True when `docs/methods/<module>.md#<heading>` exists."""
    path, _, anchor = target.partition("#")
    if not path.startswith("docs/methods/") or not anchor:
        return False
    if path not in cache:
        file = root / path
        text = file.read_text(encoding="utf-8") if file.is_file() else ""
        cache[path] = {slug(h) for h in re.findall(r"^#{2,4} +(.+?)\s*$", text, re.MULTILINE)}
    return anchor in cache[path]


class Register:
    """The register read from the repository."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read every input file."""
        self.root = root
        self.errors: list[str] = []
        self.works = load_toml(root, "docs/bibliography/works.toml", self.errors)
        self.entries = load_toml(root, "docs/bibliography/functions.toml", self.errors)
        self.public = public_functions(root)
        self.gaps = {}
        for line in load_lines(root, "docs/missing-citations.txt"):
            name, _, reason = line.partition("\t")
            self.gaps[name] = reason.strip()
        self.first = set(load_lines(root, "docs/bibliography/first-gaps.txt"))
        self.cache: dict[str, set[str]] = {}

    def err(self, text: str) -> None:
        """Record an error."""
        self.errors.append(text)

    def complete(self, name: str, seen: tuple[str, ...] = ()) -> bool:
        """Return True when the function is complete by the rule of the README."""
        entry = lookup(self.entries, name)
        if entry is None or name in seen:
            return False
        if entry.get("kind") == "same-as":
            return self.complete(entry.get("of", ""), (*seen, name))
        if not method_headings(self.root, self.cache, entry.get("method", "")):
            return False
        if entry.get("kind") in SELF_CONTAINED:
            return True
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator", "missing") not in ("", "missing")
            for r in entry.get("refs", [])
        )

    def check_works(self) -> None:
        """Check the works table."""
        for key, work in self.works.items():
            for field in ("kind", "authors", "title", "year", "checked"):
                if field not in work:
                    self.err(f"works.toml [{key}]: write the key {field}")
            if work.get("kind") not in WORK_KINDS:
                self.err(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")

    def check_entry(self, name: str, entry: dict) -> None:
        """Check one entry of functions.toml."""
        kind = entry.get("kind")
        if kind not in FN_KINDS:
            self.err(f"functions.toml [{name}]: kind must be one of {sorted(FN_KINDS)}")
        if kind == "same-as":
            if entry.get("of") not in self.entries and entry.get("of") not in self.public:
                self.err(f"functions.toml [{name}]: `of` must name a public function")
            if entry.get("refs"):
                self.err(f"functions.toml [{name}]: a same-as entry has no refs")
            return
        if not method_headings(self.root, self.cache, entry.get("method", "")):
            self.err(
                f"functions.toml [{name}]: write method = docs/methods/<module>.md#<heading> "
                "and add that heading to the file"
            )
        for ref in entry.get("refs", []):
            self.check_ref(name, ref)

    def check_ref(self, name: str, ref: dict) -> None:
        """Check one ref of an entry."""
        work, read = ref.get("work"), ref.get("read")
        if work not in self.works:
            self.err(f"functions.toml [{name}]: ref names the work {work!r}; add it to works.toml")
        if read not in READS:
            self.err(f"functions.toml [{name}]: read must be direct, via or none")
        if ref.get("role") not in ROLES:
            self.err(f"functions.toml [{name}]: role must be one of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            self.err(f"functions.toml [{name}]: read = via needs `via` = the key of a work")
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            self.err(f"functions.toml [{name}]: a {read} ref to {work} needs a locator")

    def check_names(self) -> None:
        """Check coverage, the gap list and the first list."""
        types = {n.split("::")[0] for n in self.public if "::" in n}
        for name, entry in self.entries.items():
            exists = name in self.public or (name.endswith("::*") and name[:-3] in types)
            if not exists:
                self.err(f"functions.toml [{name}]: no such public function in src/")
            self.check_entry(name, entry)
        self.check_gaps()
        self.check_coverage()

    def check_gaps(self) -> None:
        """Check the gap list and the first list."""
        for name in self.gaps:
            if name not in self.public:
                self.err(f"missing-citations.txt: {name} is not a public function in src/")
            if name not in self.first:
                self.err(
                    f"missing-citations.txt: {name} is not in first-gaps.txt; "
                    "fix the entry instead of adding a gap"
                )
            if self.complete(name):
                self.err(f"missing-citations.txt: {name} is complete; delete its line")
        for name in self.first - set(self.public):
            self.err(f"first-gaps.txt: {name} is not a public function in src/")

    def check_coverage(self) -> None:
        """Check that each public function has an entry or a gap."""
        for name in sorted(self.public):
            if lookup(self.entries, name) is None and name not in self.gaps:
                self.err(
                    f"{name}: no entry in functions.toml; add an entry and a method section, "
                    "or add `name<TAB>reason` to missing-citations.txt"
                )
            elif lookup(self.entries, name) and not self.complete(name) and name not in self.gaps:
                self.err(
                    f"{name}: not complete; give it a locator and a read ref, or add "
                    "`name<TAB>reason` to missing-citations.txt"
                )

    def check_specs(self) -> None:
        """Check that a spec `work:` names a work and does not claim more than the register."""
        for spec in sorted((self.root / "spec").glob("*.yaml")):
            work = None
            for line in spec.read_text(encoding="utf-8").splitlines():
                if re.match(r"\s*- source:", line):
                    work = None
                if m := re.match(r"\s+work:\s*(\S+)", line):
                    work = m[1].strip("\"'")
                    if work not in self.works:
                        self.err(f"{spec.name}: work {work} is not in works.toml")
                if (m := re.match(r"\s+read:\s*(\w+)", line)) and work in self.works:
                    best = max(
                        (
                            READS.get(r.get("read"), 0)
                            for e in self.entries.values()
                            for r in e.get("refs", [])
                            if r.get("work") == work
                        ),
                        default=0,
                    )
                    if READS.get(m[1], 0) > best:
                        self.err(
                            f"{spec.name}: read {m[1]} of {work} is more than the register says"
                        )


def read_state(reg: Register, key: str) -> str:
    """Return the best read state of a work in words."""
    reads = [
        r.get("read", "none")
        for e in reg.entries.values()
        for r in e.get("refs", [])
        if r.get("work") == key
    ]
    return READ_WORDS[max(reads, key=lambda r: READS.get(r, 0), default="none")]


def users(reg: Register, key: str) -> list[str]:
    """Return the entries that cite a work."""
    return sorted(
        n for n, e in reg.entries.items() if any(r.get("work") == key for r in e.get("refs", []))
    )


def render_bib(reg: Register) -> str:
    """Return works.bib."""
    out = ["% Generated by tools/bibliography.py --write from docs/bibliography/works.toml.\n"]
    for key, w in sorted(reg.works.items()):
        out.extend(
            (
                f"@{BIB_TYPES.get(w.get('kind'), 'misc')}{{{key},",
                f"  author = {{{' and '.join(w.get('authors', []))}}},",
                f"  title = {{{w.get('title', '')}}},",
                f"  year = {{{w.get('year', '')}}},",
            )
        )
        for field in (
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        ):
            name = "journal" if field == "container" else field
            if field in w:
                out.append(f"  {name} = {{{w[field]}}},")
        out.append("}\n")
    return "\n".join(out)


def status_of(reg: Register, name: str) -> str:
    """Return the status text of a function."""
    if reg.complete(name):
        return "complete"
    return f"gap: {reg.gaps.get(name, 'no reason')}"


def render_page(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
        "## Works",
        "",
    ]
    if not reg.works:
        out += ["No work is registered.", ""]
    for key, w in sorted(reg.works.items()):
        authors = ", ".join(w.get("authors", []))
        out += [
            f"### {key}",
            "",
            f"{authors}, {w.get('title', '')} ({w.get('year', '')}), kind {w.get('kind')}.",
            "",
        ]
        out += [f"- Read state: {read_state(reg, key)}.", f"- Checked: {w.get('checked')}."]
        used = users(reg, key)
        out += [f"- Functions that cite it: {', '.join(f'`{n}`' for n in used) or 'none'}.", ""]
    out += ["## Functions", "", "| Function | Kind | Method | Status |", "|---|---|---|---|"]
    for name in sorted(reg.public):
        entry = lookup(reg.entries, name)
        kind = entry.get("kind", "") if entry else ""
        method = f"`{entry['method']}`" if entry and "method" in entry else ""
        out.append(f"| `{name}` | {kind} | {method} | {status_of(reg, name)} |")
    return "\n".join(out) + "\n"


def reference_lines(reg: Register, name: str) -> list[str]:
    """Return the rustdoc lines of the References part of one function."""
    entry = lookup(reg.entries, name)
    out = []
    if entry is None:
        out.append("- Method: not written yet.")
    elif entry["kind"] == "same-as":
        out.append(f"- Same as `{entry['of']}`; see its References.")
    else:
        out.append(f"- Method: `{entry.get('method')}`.")
        for r in entry.get("refs", []):
            locator = r.get("locator", "missing")
            via = f", via `{r['via']}`" if r.get("via") else ""
            out.append(
                f"- Source: `{r.get('work')}`, locator {locator}, read {r.get('read')}{via}."
            )
        if not entry.get("refs"):
            what = "derivation" if entry["kind"] == "derived" else entry["kind"]
            out.append(f"- Source: none; the method section states the {what}.")
    if not reg.complete(name):
        out.append(f"- Gap: {reg.gaps.get(name, 'incomplete')}.")
    return out


def doc_start(lines: list[str], end: int) -> int:
    """Return the line where the References part starts, or where it goes."""
    start = end
    while start >= 0 and lines[start].strip().startswith("///"):
        start -= 1
    start += 1
    for j in range(start, end + 1):
        if lines[j].strip() == "/// # References":
            return j - 1 if j > start and lines[j - 1].strip() == "///" else j
    return end + 1


def render_source(reg: Register, text: str) -> str:
    """Return a source file with the References part of each public function."""
    lines = text.split("\n")
    edits = []
    for i, pad, name in scan(lines):
        end = i - 1
        while end >= 0 and lines[end].strip().startswith("#["):
            end -= 1
        block = [f"{pad}///", f"{pad}/// # References", f"{pad}///"]
        block += [f"{pad}/// {x}" for x in reference_lines(reg, name)]
        edits.append((doc_start(lines, end), end + 1, block))
    for start, stop, block in reversed(edits):
        lines[start:stop] = block
    return "\n".join(lines)


def strip_sources(body: list[str]) -> list[str]:
    """Remove the Sources text that an earlier `--write` added."""
    out: list[str] = []
    for line in body:
        if line.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            continue
        out.append(line.split(" **Sources:**")[0])
    return out


def render_functions_page(reg: Register, text: str) -> str:
    """Return functions.md with a Sources line in each function section."""
    lines = text.split("\n")
    heads = [i for i, x in enumerate(lines) if re.match(r"### ", x)]
    for i in reversed(heads):
        name = lines[i][4:].strip().strip("`")
        if name not in reg.public:
            continue
        end = next((k for k in range(i + 1, len(lines)) if lines[k].startswith("#")), len(lines))
        body = strip_sources(lines[i + 1 : end])
        entry = lookup(reg.entries, name)
        method = f" Method: `{entry['method']}`." if entry and "method" in entry else ""
        state = "complete" if reg.complete(name) else f"gap, {reg.gaps.get(name, 'incomplete')}"
        sources = f"**Sources:** {state}.{method} All sources: [bibliography](bibliography.md)."
        marks = ("**How it fits:**", "**More detail:**")
        found = [k for k, x in enumerate(body) if x.startswith(marks)]
        if found:
            body[found[-1]] = f"{body[found[-1]]} {sources}"
        else:
            body += ["", sources]
        lines[i + 1 : end] = body
    return "\n".join(lines)


def render_readme(reg: Register, text: str) -> str:
    """Return README.md with the line of true counts."""
    total = len(reg.public)
    done = sum(1 for n in reg.public if reg.complete(n))
    line = (
        f"Sources and methods: {done} of {total} public functions are complete; "
        f"the others are in [the gap list](docs/missing-citations.txt). "
        f"See [the bibliography](docs/pages/bibliography.md)."
    )
    block = f"{README_BEGIN}\n{line}\n{README_END}"
    if README_BEGIN in text:
        return re.sub(
            re.escape(README_BEGIN) + r".*?" + re.escape(README_END),
            lambda _: block,
            text,
            flags=re.DOTALL,
        )
    return re.sub(
        r"^(## Functions\n)", lambda m: f"{m[1]}\n{block}\n", text, count=1, flags=re.MULTILINE
    )


def outputs(reg: Register) -> dict[str, str]:
    """Return the generated text of each generated file."""
    root = reg.root
    out = {"docs/bibliography/works.bib": render_bib(reg), PAGE: render_page(reg)}
    for path in sorted((root / "src").glob("*.rs")):
        text = path.read_text(encoding="utf-8")
        out[f"src/{path.name}"] = render_source(reg, text)
    for rel, func in ((FUNCTIONS_PAGE, render_functions_page), ("README.md", render_readme)):
        if (root / rel).is_file():
            out[rel] = func(reg, (root / rel).read_text(encoding="utf-8"))
    return out


def main() -> int:
    """Run the check or the write."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(ROOT))
    args = parser.parse_args()
    if args.check == args.write:
        parser.error("use exactly one of --check and --write")
    root = pathlib.Path(args.root)
    reg = Register(root)
    reg.check_works()
    reg.check_names()
    reg.check_specs()
    if reg.errors:
        print("\n".join(f"bibliography: {e}" for e in reg.errors))
        return 1
    for rel, text in outputs(reg).items():
        path = root / rel
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if args.write and old != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        elif args.check and old != text:
            print(f"bibliography: {rel} differs from the generated text; run --write")
            reg.errors.append(rel)
    if reg.errors:
        return 1
    print("bibliography ok" if args.check else "bibliography written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
