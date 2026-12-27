"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
Jobs = list[tuple[str, list[str]]]
RETIRED = re.compile(r"macos-1[34](?![0-9])")
WORKFLOWS = pathlib.Path(".github/workflows")

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathverify\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathverify",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, publish, found {names}")
        return
    for name, lines in jobs[:-1]:
        if "id-token" in "\n".join(lines):
            errors.append("id-token permission must be only on publish")
        if name != "wheels":
            check_extra_job(name, lines, errors)
    publish_lines = jobs[-1][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)
    check_wheel_build_steps(jobs, errors)


def check_extra_job(name: str, lines: list[str], errors: list[str]) -> None:
    """Check that every artifact of a job that publish does not read is named extra-*."""
    text = "\n".join(lines)
    names = re.findall(r"^\s+name: (\S.*?)\s*$", text, ML)
    uploads = [n for n in names if n.startswith(("extra-", "wheels-"))]
    if not uploads or any(not n.startswith("extra-") for n in uploads):
        errors.append(f"every artifact of job {name} must be named extra-*")
    if name == "freethreaded" and "workflow_dispatch" not in text:
        errors.append("freethreaded must run only for workflow_dispatch and tags ending .0.0")


def step_lines(lines: list[str], number: int) -> list[str]:
    """Return the lines from `number` to the start of the next step."""
    end = number + 1
    while end < len(lines) and not lines[end].startswith("      - "):
        end += 1
    return lines[number:end]


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(step_lines(lines, number))
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if "pyrmathverify-*) ;;" not in text:
        errors.append("publish must check that every file in dist starts with pyrmathverify-")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")



def build_steps(lines: list[str]) -> list[tuple[int, list[str]]]:
    """Return complete workflow steps that contain maturin builds."""
    builds = []
    for index, line in enumerate(lines):
        if "maturin build" not in line or line.lstrip().startswith("#"):
            continue
        start = next(
            (pos for pos in range(index, -1, -1) if lines[pos].startswith("      - ")),
            index,
        )
        end = next(
            (pos for pos in range(index + 1, len(lines)) if lines[pos].startswith("      - ")),
            len(lines),
        )
        builds.append((index, lines[start:end]))
    return builds


def check_wheel_uploads(
    name: str, lines: list[str], builds: list[tuple[int, list[str]]], errors: list[str]
) -> None:
    """Require built wheels to pass licence checks before artifact upload."""
    uploads = [
        index for index, line in enumerate(lines) if "actions/upload-artifact@" in line
    ]
    errors.extend(
        f"wheel job {name} must check wheel licences before upload"
        for index in uploads
        if "tools/python/check_wheel_licences.py" not in "\n".join(lines[:index])
    )
    for build_index, _ in builds:
        checked = any(
            build_index < upload_index
            and "tools/python/check_wheel_licences.py" in "\n".join(
                lines[build_index:upload_index]
            )
            for upload_index in uploads
        )
        if uploads and not checked:
            errors.append(f"wheel job {name} must check built wheels before upload")


def check_wheel_build_steps(jobs: Jobs, errors: list[str]) -> None:
    """Require licence staging and checks in every wheel build job step."""
    for name, lines in jobs:
        if name not in {"wheels", "freethreaded"}:
            continue
        builds = build_steps(lines)
        if not builds:
            errors.append(f"wheel job {name} has no maturin build")
        errors.extend(
            f"wheel job {name} maturin build step must call tools/python/stage_licences.sh"
            for _, step in builds
            if "tools/python/stage_licences.sh" not in "\n".join(step)
        )
        check_wheel_uploads(name, lines, builds, errors)
    sdist = next((lines for name, lines in jobs if name == "sdist"), [])
    if "tools/python/stage_licences.sh" in "\n".join(sdist):
        errors.append("source package job must not stage wheel licence files")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


def check_runners(text: str, name: str) -> list[str]:
    """Return one error per line that names a retired macOS runner (macos-13 or macos-14)."""
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        match = RETIRED.search(line)
        if match:
            errors.append(
                f"{name}:{number}: retired runner {match.group(0)}, use macos-15-intel or macos-15"
            )
    return errors


def check_all_runners() -> list[str]:
    """Return the retired-runner errors of every workflow file under .github/workflows/."""
    errors: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        errors.extend(check_runners(path.read_text(encoding="utf-8"), str(path)))
    return errors


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_pins(lines, errors)
    return errors


MUTATIONS = (
    ("tags: ['py-v*']", "tags: ['v*']"),
    ("tags: ['py-v*']", "tags: ['py-v*', 'v*']"),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pyrmathverify-*) ;;", "*) ;;"),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    (" # v7.0.2", ""),
    ("  publish:\n", "  upload:\n"),
    ("name: extra-sdist", "name: wheels-sdist"),
    ("name: extra-freethreaded-", "name: wheels-freethreaded-"),
)


def test_mutations(text: str) -> list[str]:
    """Return mutation failures for workflow requirements."""
    mutations = (*MUTATIONS, ("tools/python/stage_licences.sh", "tools/python/missing_stage.sh"),
                 ("tools/python/check_wheel_licences.py", "tools/python/missing_check.py"))
    failures = []
    for old, new in mutations:
        mutated = text.replace(old, new)
        if old == "tools/python/check_wheel_licences.py":
            mutated = text.replace(old, new)
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(mutated):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    return failures


def self_test(text: str) -> list[str]:
    """Return failures when a workflow rule or mutation check is not enforced."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    if not check_runners("    runs-on: macos-13\n", "sample"):
        failures.append("retired runner macos-13 is not rejected")
    if not check_runners("    runs-on: macos-14\n", "sample"):
        failures.append("retired runner macos-14 is not rejected")
    if check_runners("    runs-on: macos-15-intel\n    runs-on: macos-15\n", "sample"):
        failures.append("current runners macos-15-intel and macos-15 are rejected")
    if check_all_runners():
        failures.append("a workflow file under .github/workflows names a retired runner")
    failures.extend(test_mutations(text))
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text)
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(f"check_wheels_workflow self-test: {len(MUTATIONS) + 2} mutations rejected")
        return 0
    errors = check(text) + check_all_runners()
    for error in errors:
        print(f"gate: ERROR: {WORKFLOW}: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check and pins are correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
