"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The rules: a step that runs `npm publish` without `--dry-run` must sit in a job that runs only
on a tag `npm-v*` and uses the environment npm; the push tag pattern must be `npm-v*`; the job
must compare the tag with `npm-v` plus the version of wasm/js/package.json; every uses: line
must pin a 40-hex commit with a version comment. Run with --self-test to check that each rule
rejects a bad file and that the good file passes.

Usage: python3 -I tools/check_npm_workflow.py [--self-test] [WORKFLOW]
"""

import pathlib
import re
import sys
import tempfile

WORKFLOW = pathlib.Path(".github/workflows/npm.yml")
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^\s*-\s")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_LINE = re.compile(r"^\s*tags:\s*(.*?)\s*$")
TAG_OK = ("['npm-v*']", '["npm-v*"]')
TAG_CHECK = "require('./package.json').version"
TAG_PREFIX = 'expected="npm-v$('


def split_jobs(lines):
    """Return a list of (job name, first line index, last line index) for the jobs: map."""
    jobs = []
    in_jobs = False
    current = None
    for index, line in enumerate(lines):
        if re.match(r"^\S", line):
            if current is not None:
                jobs.append(current)
                current = None
            in_jobs = line.rstrip() == "jobs:"
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            if current is not None:
                jobs.append(current)
            current = (match.group(1), index, index)
        elif current is not None:
            current = (current[0], current[1], index)
    if current is not None:
        jobs.append(current)
    return jobs


def step_start(lines, index, job_start):
    """Return the index of the step line that holds the line at index."""
    for back in range(index, job_start, -1):
        if STEP.match(lines[back]):
            return back
    return job_start


def check(text, name):
    """Return a list of 'name:line: rule' messages; empty when the file passes."""
    lines = text.splitlines()
    errors = []

    push_tags = [(i, m.group(1)) for i, m in ((i, TAG_LINE.match(line)) for i, line in enumerate(lines)) if m]
    if not push_tags:
        errors.append(f"{name}:1: tag pattern: push must list the tag pattern npm-v*")
    for i, value in push_tags:
        if value.strip() not in TAG_OK:
            errors.append(f"{name}:{i + 1}: tag pattern must be exactly npm-v* (found {value.strip()})")

    jobs = split_jobs(lines)
    job_names = {job[0]: job for job in jobs}
    if "publish" not in job_names:
        errors.append(f"{name}:1: publish job is missing")

    for job_name, start, end in jobs:
        body = lines[start:end + 1]
        job_if = next((line for line in body if line.startswith("    if:")), "")
        has_env = any(line.strip() == "environment: npm" and line.startswith("    environment:") for line in body)
        for offset, line in enumerate(body):
            index = start + offset
            if not PUBLISH.search(line) or "--dry-run" in line:
                continue
            step = step_start(lines, index, start)
            step_if = lines[step + 1] if step + 1 < len(lines) and "if:" in lines[step + 1] else ""
            tag_gate = ("github.ref_type == 'tag'" in job_if and "startsWith(github.ref_name, 'npm-v')" in job_if) or (
                "github.ref_type == 'tag'" in step_if and "startsWith(github.ref_name, 'npm-v')" in step_if
            )
            if not tag_gate:
                errors.append(
                    f"{name}:{index + 1}: publish runs without --dry-run and is not limited to a tag npm-v* "
                    "(it can run on workflow_dispatch)"
                )
            if not has_env:
                errors.append(f"{name}:{index + 1}: publish has no environment: npm")

    if not any(TAG_CHECK in line for line in lines):
        errors.append(f"{name}:1: tag/version check is missing: compare the tag with npm-v plus package.json version")
    elif not any(TAG_PREFIX in line for line in lines):
        errors.append(f"{name}:1: tag/version check must build expected=\"npm-v$(...)\"")

    for index, line in enumerate(lines):
        if USES.match(line) and not PIN.match(line):
            errors.append(f"{name}:{index + 1}: action is not pinned by a 40-character sha with a version comment")
    return errors


def good_text():
    return WORKFLOW.read_text(encoding="utf-8")


def self_test():
    good = good_text()
    if check(good, "good"):
        sys.exit("check_npm_workflow self-test: the good workflow was rejected: " + "; ".join(check(good, "good")))

    def mutate(old, new, count=1):
        assert good.count(old) >= 1, f"self-test fixture text not found: {old!r}"
        return good.replace(old, new, count)

    cases = {
        "publish without dry-run on dispatch": (
            mutate("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "    if: always()\n"),
            "publish runs without --dry-run",
        ),
        "publish without environment npm": (
            mutate("    environment: npm\n", ""),
            "publish has no environment: npm",
        ),
        "tag pattern not npm-v*": (
            mutate("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern",
        ),
        "tag/version check missing": (
            mutate("          expected=\"npm-v$(node -p \"require('./package.json').version\")\"\n", "          expected=x\n"),
            "tag/version check is missing",
        ),
        "action not pinned by sha": (
            mutate("actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0", "actions/setup-node@v4"),
            "not pinned by a 40-character sha",
        ),
    }
    with tempfile.TemporaryDirectory() as tmp:
        for label, (text, expected) in cases.items():
            path = pathlib.Path(tmp) / "npm.yml"
            path.write_text(text, encoding="utf-8")
            errors = check(path.read_text(encoding="utf-8"), str(path))
            matched = [error for error in errors if expected in error]
            if not matched:
                sys.exit(f"check_npm_workflow self-test: '{label}' was not rejected as expected: {errors}")
            if not any(re.search(r":\d+:", error) for error in matched):
                sys.exit(f"check_npm_workflow self-test: '{label}' does not name a line")
    print("check_npm_workflow self-test: ok")


def main(argv):
    if argv[1:2] == ["--self-test"]:
        self_test()
        return 0
    path = pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOW
    errors = check(path.read_text(encoding="utf-8"), str(path))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"check_npm_workflow: {path} ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
