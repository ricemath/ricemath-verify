#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
for d in "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.alire/bin" "$HOME/.local/ada/bin"; do case ":$PATH:" in *":$d:"*) ;; *) PATH="$PATH:$d" ;; esac; done
export PATH
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tools() {
  local missing=0 tool installed target module component package
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
        case $'\n'"$installed"$'\n' in
          *$'\n'"$target"$'\n'*) ;;
          *) printf 'MISSING TOOL: Rust target %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    else
      printf 'MISSING TOOL: Rust targets (rustup target list --installed failed)\n' >&2
      missing=1
    fi
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl "-M$module" -e1 2>/dev/null; then
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest pip venv; do
      if ! python3 -c "import $module" 2>/dev/null; then
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "quit(status = !requireNamespace('$module', quietly = TRUE))" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R module %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      if ! cargo "$component" --version >/dev/null 2>&1; then
        if [ "$component" = fmt ]; then component=rustfmt; fi
        printf 'MISSING TOOL: Rust component %s\n' "$component" >&2; missing=1
      fi
    done
  fi
  for package in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$package" ]; then
      printf 'MISSING TOOL: JavaScript package %s\n' "$package" >&2; missing=1
    fi
  done
  if [ "$missing" -ne 0 ]; then exit 1; fi
}
require_tool() { command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }; }

require_tools alr c++ cargo cc clang-tidy cppcheck eslint fpm g++ gcc gfortran gnatcheck gnatformat gnatprove go gprbuild gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prettier prove python3 R Rscript ruff rustc rustup staticcheck tsc awk bash cat cmp cobc cp cut diff dirname dotnet env find git gofmt grep head jar java javac javadoc kotlinc ls make maturin mkdir mktemp mv nice php pkg-config podchecker pyright readlink rm sed sh sort swift tar tee touch tr uname wc wine x86_64-w64-mingw32-gcc

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must use a full commit hash and tag comment: $workflow: $line"
      fi
    fi
  done < "$workflow"
done
shopt -u nullglob

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "npm workflow: tag npm-v* publishes from environment npm, manual run is a dry run, pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "third-party notices: NOTICE carries the licence text of each compiled crate"
python3 -I tools/third_party_notices.py --check

step "user text: no plan row, no task name, no task reference in pages, citations or doc comments"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "action pins: no pin of the nonexistent pypi-publish commit, sha is 40 hex"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path


def require(condition, message):
    if not condition:
        sys.exit(f"release files: {message}")


citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"([a-z-]+):\s*(.*?)\s*", line)
    if match:
        key, value = match.groups()
        require(key not in fields, f"duplicate CITATION.cff {key}")
        fields[key] = value
    owner = re.fullmatch(r'\s*(?:-\s+)?(orcid|doi|date-released):\s*(.*?)\s*', line)
    if owner:
        key, value = owner.groups()
        require(value in ("", '""'), f"CITATION.cff {key} must be empty")

require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff title is required")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
PREFIXES = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list beyond the fixed ones; a final "/" allows a folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    sys.exit(f"crates.io package: {message}")


def allowed(path):
    if path in ALLOWED or path.startswith(PREFIXES):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline", "--config", f"patch.crates-io.ricemath-core.path='{Path.cwd() / 'vendor/generated/num-core'}'"], capture_output=True, text=True, check=False
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    Path(archive).unlink()
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: tests run from the unpacked package with no python3, node or git"
python3 -I - <<'PY'
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

root = Path.cwd()
target = root / "target" / "package-test"
packed = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", f"patch.crates-io.ricemath-core.path='{root / 'vendor/generated/num-core'}'"], capture_output=True, text=True, check=False
)
if packed.returncode != 0:
    sys.exit(f"package test: cargo package failed: {packed.stderr.strip()}")
crates = sorted((root / "target" / "package").glob("ricemath-verify-*.crate"))
if len(crates) != 1:
    sys.exit(f"package test: need exactly one .crate file, found {len(crates)}")
# A test binary keeps the folder of its build (CARGO_MANIFEST_DIR): a build from an old folder must not be reused.
shutil.rmtree(target, ignore_errors=True)
work = Path(tempfile.mkdtemp(prefix="package-test-"))
try:
    with tarfile.open(crates[0]) as tar:
        tar.extractall(work, filter="data")
    unpacked = [d for d in work.iterdir() if d.name.startswith("ricemath-verify-")]
    if len(unpacked) != 1:
        sys.exit("package test: the .crate file has no single folder")
    bin_dir = work / "bin"
    bin_dir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            (bin_dir / tool).symlink_to(found)
    for tool in ("python3", "node", "git"):
        stub = bin_dir / tool
        stub.write_text(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        stub.chmod(0o755)
    env = dict(os.environ, PATH=str(bin_dir), CARGO_TARGET_DIR=str(target))
    # This is a standalone package run, outside the repository prerequisite contract.
    env.pop("RICEMATH_REPO_TESTS", None)
    if "CARGO_HOME" not in env:
        env["CARGO_HOME"] = str(Path.home() / ".cargo")
    if "RUSTUP_HOME" not in env and (Path.home() / ".rustup").is_dir():
        env["RUSTUP_HOME"] = str(Path.home() / ".rustup")
    env["HOME"] = str(Path.home())
    run = subprocess.run(["cargo", "test", "--offline", "--config", f"patch.crates-io.ricemath-core.path='{root / 'vendor/generated/num-core'}'"], cwd=unpacked[0], env=env, capture_output=True, text=True, check=False)
    if run.returncode != 0:
        print(run.stdout)
        print(run.stderr)
        sys.exit("package test: cargo test failed in the unpacked package")
    counts = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout)]
    total = sum(counts)
    print(f"package test: {total} tests passed in {crates[0].name}")
    if total == 0:
        sys.exit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check

step "user pages: function sections, plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "report harness: self-test with a standard-library target (standard-library check)"
python3 -I tools/verify/harness.py self-test

step "reports match docs/reports/MANIFEST and re-render from their results (standard-library check)"
python3 -I tools/verify/harness.py check

step "test-run-only Fourier transform crates: no published package names them (standard-library check)"
python3 -I tools/check_fft_targets.py --self-test
python3 -I tools/check_fft_targets.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet ./...)
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || { echo "fixture differs: $copy and $original" >&2; exit 1; }
done
for original in tests/fixtures/*; do
  copy="go/testdata/fixtures/$(basename "$original")"
  cmp -s "$copy" "$original" || { echo "fixture differs: $copy and $original" >&2; exit 1; }
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
# Several worktrees share one golangci-lint lock file: wait for the lock, do not fail on it.
(cd go && golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$tmp/go.tar"
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/verify
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "Python source package: keep list is current, contents, install without a built C library, free-threaded check"
python3 -I tools/gen_keep.py --check
sdist_out="$PWD/target/sdist-gate"
mkdir -p "$sdist_out"
find "$sdist_out" -maxdepth 1 -name '*.tar.gz' -delete
bash tools/python/build_sdist.sh "$sdist_out"
python3 -I - "$sdist_out" <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"source package: need one .tar.gz, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
required = (
    "src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
    "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE",
)
missing = [name for name in required if name not in names]
if missing:
    sys.exit(f"source package: missing files {missing}")
built = [name for name in names if name.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if built:
    sys.exit(f"source package: built files {built}")
print(f"source package: {len(names)} files, no built library")
PY
cargo run --offline --locked $J --release --quiet -p ricemath-verify-wasm --example fixture_results > "$sdist_out/fixture_results.tsv"
bash tools/python/sdist_install_check.sh "$sdist_out" "$sdist_out/fixture_results.tsv"
(cd python/pyo3 && cargo check --offline --no-default-features --features free-threaded)

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-verify-capi
step "Java: required JDK, release 22, strict lint, oracle replay, callbacks and threads"
for tool in javac java javadoc; do require_tool "$tool"; done
mkdir -p target/java
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/c/reference.c target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/java/c-reference
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/verify/*.java java/src/test/java/com/ricemath/verify/*.java java/src/test/java/Example.java
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/verify/*.java
for test in BindingTest CoverageTest ReplayTest HistogramTest BoundaryTest LoaderTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.verify.lib="$PWD/target/release/libricemath_verify_capi.so" -cp target/java "com.ricemath.verify.$test"
done
java --enable-native-access=ALL-UNNAMED -Dricemath.verify.lib="$PWD/target/release/libricemath_verify_capi.so" -cp target/java Example > target/java/example.out

step "C#: required .NET SDK, restore with no package source, strict build, format, replay and threads"
require_tool dotnet
dotnet restore csharp/tests/RiceMath.Verify.Tests.csproj --configfile csharp/NuGet.config
dotnet build csharp/tests/RiceMath.Verify.Tests.csproj --no-restore -warnaserror
dotnet format csharp/tests/RiceMath.Verify.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Verify.csproj --verify-no-changes --no-restore
RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so" dotnet target/csharp/RiceMath.Verify.Tests/bin/Debug/net10.0/RiceMath.Verify.Tests.dll
if [ -n "$(git ls-files csharp | grep -E '(^|/)(obj|bin)/' || true)" ]; then fail "csharp has tracked obj or bin files"; fi
step "C#: csharp/pack.sh builds the package, checks it and replays the fixtures from it"
bash csharp/pack.sh
step "nuget workflow: builds and tests only, no publish job, no secret, artifact nuget-package"
python3 -I - .github/workflows/nuget.yml <<'PY'
import sys, re
text = open(sys.argv[1]).read()
def need(cond, what):
    if not cond:
        sys.exit("nuget.yml check failed: " + what)
need("tags: ['v*']" in text, "tag trigger v*")
need("workflow_dispatch:" in text, "manual start")
need("\n  publish:" not in text, "no publish job")
need("environment:" not in text, "no environment")
need("secrets." not in text and "NUGET_API_KEY" not in text, "no secret")
need("dotnet nuget push" not in text, "no push")
need("id-token" not in text and "write" not in re.sub(r"(?m)^\s*#.*$", "", text).replace("fail-fast", ""), "no permission above contents: read")
need("name: nuget-package" in text, "artifact nuget-package")
need("bash csharp/pack.sh" in text, "package replayed on each platform")
for line in text.splitlines():
    m = re.match(r"\s*(?:-\s+)?uses:\s+(\S+)", line)
    if m:
        need(re.search(r"@[0-9a-f]{40}$", m.group(1)), "full commit id: " + line)
        need(not m.group(1).startswith("ricemath/") and not m.group(1).startswith("./"), "no own-repository uses: " + line)
print("nuget.yml ok")
PY
step "C#: NuGet package with the C library for this platform, replay from the package with no library variable"
cs_version=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)
[ -n "$cs_version" ] || fail "no version in Cargo.toml"
grep -q "<Version>$cs_version</Version>" csharp/src/RiceMath.Verify.csproj || fail "csharp project version is not the Cargo.toml version $cs_version"
case "$(uname -m)" in
  aarch64|arm64) cs_arch=arm64 ;;
  *) cs_arch=x64 ;;
esac
cs_stage="$PWD/target/nuget-stage"
cs_rid="linux-$cs_arch"
rm -rf "$cs_stage" target/nupkg target/nuget-packages target/csharp/RiceMath.Verify.Tests"$cs_version"
mkdir -p "$cs_stage/runtimes/$cs_rid/native" target/nupkg
cp target/release/libricemath_verify_capi.so "$cs_stage/runtimes/$cs_rid/native/"
dotnet restore csharp/src/RiceMath.Verify.csproj --configfile csharp/NuGet.config
dotnet pack csharp/src/RiceMath.Verify.csproj -c Release --no-restore -p:NativeStage="$cs_stage" -o target/nupkg
cs_package="target/nupkg/RiceMath.Verify.$cs_version.nupkg"
[ -f "$cs_package" ] || fail "dotnet pack did not write $cs_package"
python3 -I - "$cs_package" "$cs_version" "$cs_rid" <<'PY'
import sys, zipfile, re
path, version, rid = sys.argv[1:4]
z = zipfile.ZipFile(path)
names = z.namelist()
nuspec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode()
def need(cond, what):
    if not cond:
        sys.exit("package check failed: " + what)
need(re.search(r"<id>RiceMath\.Verify</id>", nuspec), "id")
need("<version>%s</version>" % version in nuspec, "version equals Cargo.toml")
need('<license type="expression">MIT OR Apache-2.0</license>' in nuspec, "licence expression")
need("<readme>README.md</readme>" in nuspec, "readme field")
need(re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-verify"', nuspec), "repository url")
need("<projectUrl>https://ricemath.com/</projectUrl>" in nuspec, "project url")
need("<dependency " not in nuspec, "no package dependency")
need("README.md" in names, "README.md file")
need("lib/net10.0/RiceMath.Verify.xml" in names, "XML documentation")
need("runtimes/%s/native/libricemath_verify_capi.so" % rid in names, "native library for " + rid)
print("package ok:", path)
PY
dotnet restore csharp/tests/RiceMath.Verify.Tests.csproj --source target/nupkg --packages target/nuget-packages -p:VerifyPackageVersion="$cs_version"
dotnet build csharp/tests/RiceMath.Verify.Tests.csproj --no-restore -warnaserror -p:VerifyPackageVersion="$cs_version"
env -u RICEMATH_VERIFY_LIB dotnet "target/csharp/RiceMath.Verify.Tests$cs_version/bin/Debug/net10.0/RiceMath.Verify.Tests.dll"
step "Java: jar with the C library, replay from the jar with no property and no library path, pom.xml"
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) echo "unsupported architecture for the jar check" >&2; exit 1 ;;
esac
rm -rf target/java-jar
mkdir -p "target/java-jar/stage/native/linux-$java_arch" target/java-jar/tests
cp target/release/libricemath_verify_capi.so "target/java-jar/stage/native/linux-$java_arch/"
jar --create --file target/java-jar/ricemath-verify.jar -C target/java-jar/stage native \
  $(cd target/java && ls com/ricemath/verify/Native*.class com/ricemath/verify/Verify*.class | sed 's|^|-C target/java |')
javac --release 22 -Xlint:all -Werror -cp target/java-jar/ricemath-verify.jar -d target/java-jar/tests java/src/test/java/com/ricemath/verify/BindingTest.java java/src/test/java/com/ricemath/verify/CoverageTest.java java/src/test/java/com/ricemath/verify/ReplayTest.java
for test in BindingTest CoverageTest ReplayTest; do
  env -u RICEMATH_VERIFY_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp "target/java-jar/ricemath-verify.jar:target/java-jar/tests" "com.ricemath.verify.$test"
done
python3 -I - <<'JAVA_POM'
import re
import xml.etree.ElementTree as ET
from pathlib import Path

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()


def text(path):
    node = root.find(path, ns)
    assert node is not None and node.text and node.text.strip(), path
    return node.text.strip()


cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
assert text("m:version") == cargo
assert text("m:groupId") == "com.ricemath" and text("m:artifactId") == "ricemath-verify"
for field in ("m:name", "m:description", "m:url", "m:developers/m:developer/m:name", "m:scm/m:url", "m:scm/m:connection"):
    text(field)
assert text("m:url") == "https://ricemath.com"
names = {n.text for n in root.findall("m:licenses/m:license/m:name", ns)}
assert names == {"MIT License", "Apache License, Version 2.0"}, names
assert root.find("m:dependencies", ns) is None
plugins = {n.text for n in root.findall("m:build/m:plugins/m:plugin/m:artifactId", ns)}
assert {"maven-source-plugin", "maven-javadoc-plugin"} <= plugins
JAVA_POM

python3 -I - <<'JAVA_EXAMPLE'
import re
from pathlib import Path

page = Path("java/README.md").read_text(encoding="utf-8")
source = re.search(r"```java\n(.*?)\n```", page, re.DOTALL).group(1) + "\n"
assert Path("java/src/test/java/Example.java").read_text(encoding="utf-8") == source
expected = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL).group(1) + "\n"
assert Path("target/java/example.out").read_text(encoding="utf-8") == expected
JAVA_EXAMPLE

mkdir -p target/capi

step "C library: header names equal the exported symbols"
diff -u <(grep -oE '\brm_verify_[a-z0-9_]+\(' capi/include/ricemath_verify.h | tr -d '(' | sort -u) \
<(nm -D --defined-only target/release/libricemath_verify_capi.so | awk '{print $3}' | grep '^rm_verify_' | sort -u)

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_verify.h"\nint main(void) { return RM_VERIFY_OK; }\n' | tee target/capi/check.c > target/capi/check.cpp
for spec in cc:c99:c c++:c++11:cpp; do
  IFS=: read -r cmd std ext <<< "$spec"
  "$cmd" "-std=$std" -Wall -Wextra -Werror -pedantic -I capi/include -c "target/capi/check.$ext" -o "target/capi/check_$ext.o"
done

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "Fortran: fpm build and test (fortran/), against the C library"
root=$PWD
(export LD_LIBRARY_PATH="$root/target/release"; cd fortran && fpm build --link-flag "-L$root/target/release" && fpm test --link-flag "-L$root/target/release")

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ {m=1; next} m && /^```text$/ {b=1; next} b && /^```$/ {exit} b {print}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/capi/example_static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_verify_capi -lm -o target/capi/example_shared
target/capi/example_static > target/capi/example.static.out
LD_LIBRARY_PATH=target/release target/capi/example_shared > target/capi/example.shared.out
diff -u target/capi/example.expected target/capi/example.static.out
diff -u target/capi/example.expected target/capi/example.shared.out

step "COBOL: build, replay the result rows, rejected input, example output (cobol/)"
require_tool cobc
cobc_version=$(cobc --version) || fail "cobc --version failed"
[[ "$cobc_version" =~ ^cobc\ \(GnuCOBOL\)\ ([0-9]+)\. ]] && [ "${BASH_REMATCH[1]}" -ge 3 ] \
  || fail "required tool cobc must be GnuCOBOL 3 or later"
bash cobol/tests/run.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-verify-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-verify-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm > target/wasm/example.out
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {m=1; next} m && /^```text$/ {b=1; next} b && /^```$/ {exit} b {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.out

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-verify-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so" RICEMATH_VERIFY_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: pyrmathverify public names are fully typed (pyright --verifytypes, 100 percent)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathverify --ignoreexternal
step "Python: pyo3 module pyrmathverify._native_pyo3 (python/pyo3): fmt, clippy, cargo test, build, pytest"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
cargo test --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
mkdir -p target/pyo3/site/pyrmathverify
cp python/pyrmathverify/*.py target/pyo3/site/pyrmathverify/
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/site/pyrmathverify/_native_pyo3.abi3.so
PYTHONPATH=target/pyo3/site PYTHONDONTWRITEBYTECODE=1 RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
step "python/pyproject.toml version equals the root Cargo.toml version"
first_version() {
  local line
  while IFS= read -r line; do
    if [[ "$line" =~ ^version\ =\ \"(.*)\"$ ]]; then printf '%s' "${BASH_REMATCH[1]}"; return 0; fi
  done <"$1"
}
crate_version=$(first_version "${GATE_CRATE_TOML:-Cargo.toml}")
py_version=$(first_version "${GATE_PYPROJECT_TOML:-python/pyproject.toml}")
[ -n "$crate_version" ] && [ "$crate_version" = "$py_version" ] \
  || fail "python/pyproject.toml version '$py_version' differs from Cargo.toml version '$crate_version'"
step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
require_tool maturin
bash tools/python/stage_licences.sh
[ -s python/README.md ] || fail "python/README.md is missing or empty: it is the PyPI page of the package"
mkdir -p python/pyrmathverify/_lib target/wheel-run
cp target/release/libricemath_verify_capi.so python/pyrmathverify/_lib/
find target/wheels -maxdepth 1 -name 'pyrmathverify-*.whl' -delete 2>/dev/null || true
(cd python && CARGO_TARGET_DIR=../target/pyo3 maturin build --quiet --release --locked --offline $J --out ../target/wheels) \
  || fail "maturin build of the pyrmathverify wheel failed"
python3 -I tools/python/check_wheel_licences.py target/wheels || fail "wheel licence check failed"
shopt -s nullglob
wheels=(target/wheels/pyrmathverify-0.1.2-cp311-abi3-*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || fail "expected one pyrmathverify-0.1.2-cp311-abi3-*.whl in target/wheels, found ${#wheels[@]}"
wheel_file="$PWD/${wheels[0]}"
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$wheel_file"
(
  cd target/wheel-run
  unset RICEMATH_VERIFY_LIB PYTHONPATH
  venv="$OLDPWD/target/wheel-venv/bin/python"
  location=$("$venv" -c 'import pyrmathverify, pyrmathverify._native_pyo3 as n; assert pyrmathverify._backend is n; print(n.__file__)') \
    || fail "the installed wheel does not use pyrmathverify._native_pyo3"
  case "$location" in *"/target/wheel-venv/"*) ;; *) fail "pyrmathverify._native_pyo3 was imported from $location, not from the wheel" ;; esac
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_VERIFY_REQUIRE_PYO3=1 RICEMATH_VERIFY_WHEEL="$wheel_file" \
    RICEMATH_VERIFY_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$venv" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
)


PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if out=$(podchecker -warnings -warnings "$f" 2>&1); then
      if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then
        printf '%s\n' "$out"; exit 1
      fi
    else
      printf '%s\n' "$out"; exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do
  perl -ne '
    if (/##\s*no\s+critic\b/ &&
        !/## no critic \([A-Za-z][A-Za-z0-9_]*(?:::[A-Za-z][A-Za-z0-9_]*)+\) -- \S/) {
      die "$ARGV:$.: lint exception needs a named policy and reason\n";
    }
  ' "$f"
done
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-verify-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-verify-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so" RICEMATH_VERIFY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test"
perl_dist_tmp=$(mktemp -d)
perl_unpack_tmp=$(mktemp -d)
cp -R perl/. "$perl_dist_tmp/"
perl_native_lib=$(perl -Iperl/lib -MMath::RiceMath::Verify -MFile::Spec -e '
  for my $name (Math::RiceMath::Verify::platform_libraries($^O)) {
    my $file = File::Spec->rel2abs(File::Spec->catfile(qw(target release), $name));
    if (-f $file) { print $file; exit 0; }
  }
  die "built C shared library is missing from target/release\n";
')
(
  cd "$perl_dist_tmp"
  perl Makefile.PL
  make -j 2 distcheck
  make -j 2 dist
)
tar -xzf "$perl_dist_tmp/Math-RiceMath-Verify-v0.1.2.tar.gz" -C "$perl_unpack_tmp"
(
  cd "$perl_unpack_tmp/Math-RiceMath-Verify-v0.1.2"
  unset RICEMATH_VERIFY_RESULTS
  export RICEMATH_VERIFY_LIB="$perl_native_lib"
  perl Makefile.PL
  make -j 2 test
)

step "R: package build, install and testthat tests (r/)"
cargo build --offline --locked $J --release -p ricemath-verify-capi
r_lib_tmp=$(mktemp -d)
RICEMATH_VERIFY_LIBDIR="$PWD/target/release" RICEMATH_VERIFY_INCLUDE="$PWD/capi/include" R CMD INSTALL --no-docs -l "$r_lib_tmp" r
RICEMATH_VERIFY_FIXTURES="$PWD/tests/fixtures" R_LIBS="$r_lib_tmp" Rscript -e 'library(testthat); library(ricemathverify); res <- as.data.frame(test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)); if (sum(res$failed) > 0 || any(res$error)) quit(status = 1)'

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for f in $(find matlab -name '*.m' | sort); do
  perl -ne 'if (/mh:ignore_style/ && !/mh:ignore_style -- \S/ || /pragma Justify/ && !/pragma Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);/) { die "$ARGV:$.: lint exception needs a reason\n"; }' "$f"
done
for tool in mh_style mh_lint; do "$tool" matlab/; done
mh_metric --ci matlab/
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
MATLAB_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $MATLAB_WARN $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -U__cplusplus $MATLAB_INC -I"$OCTAVE_INC" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-verify-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_verify_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-verify-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_VERIFY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "Absent repository file: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
while IFS= read -r -d '' f; do
  perl -ne 'if (/eslint-disable/ && !m{^\s*// eslint-disable-next-line [A-Za-z@][\w/.-]*(?:,\s*[A-Za-z@][\w/.-]*)* -- \S}) { die "$ARGV:$.: lint exception needs a named rule and reason\n"; }' "$f"
done < <(find excel -type f -print0)
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "Absent repository file: excel/manifest.xml is not present"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_VERIFY_WASM="$PWD/target/wasm/ricemath_verify_wasm.wasm" \
  RICEMATH_VERIFY_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "Absent repository file: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-verify-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-verify-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
for pair in src/xll.c:ricemath_verify.xll tests/harness.c:harness.exe; do
  XLL_SHARED=
  if [[ "$pair" == src/* ]]; then XLL_SHARED=-shared; fi
  # Keep the emulated TLS runtime in the XLL; Excel does not ship MinGW DLLs.
  XLL_SOURCES=("excel-xll/${pair%:*}")
  if [[ "$pair" == tests/harness.c:* ]]; then XLL_SOURCES+=(excel-xll/tests/replay.c excel-xll/tests/docs.c); fi
  $XLL_CC $XLL_FLAGS -static-libgcc $XLL_SHARED "${XLL_SOURCES[@]}" "target/$XLL_TARGET/release/libricemath_verify_capi.a" $NATIVE -o "target/xll/${pair#*:}"
done
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$($XLL_CC -print-sysroot)/mingw/include
if [ ! -d "$XLL_INCLUDE" ]; then XLL_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
for f in excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c; do
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet "$f" -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src "$f"
done
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-verify-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_verify.xll target/xll/fixture_results.tsv tests/fixtures

step "Ada: build with warnings as errors (ada/)"
RICEMATH_VERIFY_OBJ="${TMPDIR:-/tmp}/ricemath-verify-ada-obj"
export RICEMATH_VERIFY_OBJ
(cd ada && gprbuild -P ricemath_verify.gpr -p -q -j2)
step "Ada: gnatformat --check"
(cd ada && gnatformat --check -P ricemath_verify.gpr)
(cd ada && gnatformat --check --no-project --width=100 tests/src/*.ads tests/src/*.adb)
step "Ada: gnatprove (SPARK units)"
(cd ada && gnatprove -P ricemath_verify.gpr -j2 --level=1 --warnings=error)
step "Ada: AUnit tests (alr; AUnit must be installed, a missing crate is an error)"
(cd ada/tests && RICEMATH_FIXTURES="$PWD/../../tests/fixtures" alr --non-interactive build --release -- -j2 && RICEMATH_FIXTURES="$PWD/../../tests/fixtures" ./bin/tests_main)
step "Ada: example output equals the example block of docs/ada.md"
ADA_EX_OBJ="${TMPDIR:-/tmp}/ricemath-verify-ada-example"
(cd ada/examples && RICEMATH_VERIFY_OBJ="$ADA_EX_OBJ" gprbuild -P ricemath_example.gpr -q -j2)
ADA_EX_TMP=$(mktemp -d)
"$ADA_EX_OBJ/example/ricemath_example" > "$ADA_EX_TMP/actual"
awk '/^<!-- ada-example-output -->$/{f=1;next} f&&/^```text$/{g=1;next} g&&/^```$/{exit} g{print}' docs/ada.md > "$ADA_EX_TMP/expected"
diff -u "$ADA_EX_TMP/expected" "$ADA_EX_TMP/actual" || fail "Ada example output differs from docs/ada.md"
rm -rf "$ADA_EX_TMP"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# Blood runs after the language tests and before the final repository checks.
. ./tools/gate.d/65-blood.sh

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ "$part" != tools/gate.d/65-blood.sh ] || continue
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
