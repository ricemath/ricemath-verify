"""Check that user-facing text has no internal planning words.

Reads the user pages, the citation fields of spec/ and the doc comments of src/.
Fails, with file and line, on:
  - "plan row" or "plan rows";
  - a task name: VERIFY- followed by at least three more words in capitals;
  - "Row " or "task " before a word that starts with VERIFY-.

Run: python3 -I tools/check_user_text.py          (check the repository)
     python3 -I tools/check_user_text.py --self-test
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry is a path relative to the root and a reason.
# The list is empty: every file under docs/ that the check reads is a page.
WORK_NOTES: dict[str, str] = {}

# Directories that are never read (real COBOL names live there).
EXCLUDED_DIRS = {"cobol"}

CITATION_KEYS = ("source", "via", "read", "locator", "note")

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bVERIFY(?:-[A-Z0-9]+){3,}\b")
TASK_REF = re.compile(r"\b(?:Row|Task|task|row)\s+`?VERIFY-")

PATTERNS = (
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (TASK_REF, "task reference"),
)


def find_hits(path_label: str, lines: list[str]) -> list[tuple[str, int, str, str]]:
    """Return (label, line number, reason, text) for each bad line."""
    hits = []
    for number, line in enumerate(lines, start=1):
        for pattern, reason in PATTERNS:
            if pattern.search(line):
                hits.append((path_label, number, reason, line.strip()))
                break
    return hits


def markdown_lines(text: str) -> list[str]:
    """Return the lines of a Markdown text that are not inside a fenced code block."""
    in_code = False
    out = []
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            in_code = not in_code
            out.append("")
            continue
        out.append("" if in_code else line)
    return out


def page_files() -> list[Path]:
    """Return the user pages that the check reads."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += [p for p in ROOT.glob("*/README.md") if p.parent.name not in EXCLUDED_DIRS]
    files += list((ROOT / "docs").glob("*.md"))
    for sub in ("pages", "guide", "validation"):
        files += [p for p in (ROOT / "docs" / sub).rglob("*") if p.is_file()]
    return sorted(
        p for p in files if p.is_file() and str(p.relative_to(ROOT)) not in WORK_NOTES
    )


def citation_lines(text: str) -> list[str]:
    """Return the lines of a spec file that hold a citation field, others blank."""
    pattern = re.compile(r"^\s*(?:-\s+)?(?:" + "|".join(CITATION_KEYS) + r"):")
    return [line if pattern.match(line) else "" for line in text.splitlines()]


def doc_comment_lines(text: str) -> list[str]:
    """Return the lines of a Rust source that are doc comments, others blank."""
    return [line if re.match(r"^\s*//[!/]", line) else "" for line in text.splitlines()]


def check_repository() -> list[tuple[str, int, str, str]]:
    """Check every file that the user reads and return the bad lines."""
    hits = []
    for path in page_files():
        rel = str(path.relative_to(ROOT))
        text = path.read_text(encoding="utf-8")
        lines = markdown_lines(text) if path.suffix == ".md" else text.splitlines()
        hits += find_hits(rel, lines)
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        rel = str(path.relative_to(ROOT))
        hits += find_hits(rel, citation_lines(path.read_text(encoding="utf-8")))
    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = str(path.relative_to(ROOT))
        hits += find_hits(rel, doc_comment_lines(path.read_text(encoding="utf-8")))
    return hits


def self_test() -> int:
    """Check that the patterns fail on internal text and pass on ordinary text."""
    failures: list[tuple[str, bool]] = []

    def expect(text: str, *, should_fail: bool) -> None:
        found = find_hits("selftest", [text])
        if bool(found) != should_fail:
            failures.append((text, should_fail))

    expect("see the plan row for this", should_fail=True)
    expect("the plan rows are listed", should_fail=True)
    expect("implemented by VERIFY-ERROR-GROWTH-FIT", should_fail=True)
    expect("Row `VERIFY-ERROR-GROWTH-FIT` writes it", should_fail=True)
    expect(
        "task VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-2 builds it", should_fail=True
    )
    expect("the RM-ADD-OK check passes", should_fail=False)
    expect("The specification is in spec/score_growth.yaml.", should_fail=False)
    expect("VERIFY-ONLY-TWO here", should_fail=False)

    if failures:
        for text, should_fail in failures:
            expected = "fail" if should_fail else "pass"
            print(f"self-test: expected {expected} for: {text}")
        return 1
    print("self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the repository and return the exit code."""
    if "--self-test" in argv:
        return self_test()
    hits = check_repository()
    for rel, number, reason, text in hits:
        print(f"{rel}:{number}: {reason}: {text}")
    if hits:
        print(f"check_user_text: {len(hits)} line(s) with internal text")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
