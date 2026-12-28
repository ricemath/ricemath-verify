#!/usr/bin/env bash
# Swift package: build the C library, run the tests, and compare the example with the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-verify-capi
lib="$PWD/target/release/libricemath_verify_capi.so"
[ -f "$lib" ] || { echo "Swift: $lib was not built" >&2; exit 1; }

# The Java step reads tests/fixtures and does not write the replay tables.
# Copy those same files here so this step does not depend on an earlier step.
for data in exact.tsv values.tsv; do
  [ -f "tests/fixtures/$data" ] || { echo "Swift: tests/fixtures/$data is absent" >&2; exit 1; }
done
mkdir -p target/swift/replay target/swift/build target/swift/cache
cp tests/fixtures/exact.tsv tests/fixtures/values.tsv target/swift/replay/

if [ -n "${LD_LIBRARY_PATH:-}" ]; then
  export LD_LIBRARY_PATH="$PWD/target/release:$LD_LIBRARY_PATH"
else
  export LD_LIBRARY_PATH="$PWD/target/release"
fi
export RICEMATH_FIXTURES="$PWD/target/swift/replay"
export RICEMATH_ROOT="$PWD"

link=(
  -Xlinker -L -Xlinker "$PWD/target/release"
  -Xlinker -rpath -Xlinker "$PWD/target/release"
  -Xswiftc -warnings-as-errors
)
log="$PWD/target/swift/test.log"
set +e
swift test --package-path swift \
  --scratch-path "$PWD/target/swift/build" \
  --cache-path "$PWD/target/swift/cache" \
  "${link[@]}" \
  >"$log" 2>&1
status=$?
set -e
cat "$log"
if [ "$status" -ne 0 ]; then
  echo "Swift: swift test failed" >&2
  exit 1
fi
if grep -q 'skipped' "$log"; then
  echo "Swift: a test was skipped" >&2
  exit 1
fi
executed=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests.*/\1/p' "$log" | tail -n 1)
if [ -z "$executed" ] || [ "$executed" -lt 1 ]; then
  echo "Swift: no executed test" >&2
  exit 1
fi
echo "Swift: executed $executed tests"

swift build --package-path swift \
  --scratch-path "$PWD/target/swift/build" \
  --cache-path "$PWD/target/swift/cache" \
  --product RiceMathVerifyExample \
  "${link[@]}"

python3 -I - "$PWD/target/swift" <<'PY'
import re
import sys
from pathlib import Path

out = Path(sys.argv[1])
page = Path("swift/README.md").read_text(encoding="utf-8")
source = re.search(r"```swift\n(.*?)\n```", page, re.DOTALL)
expected = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL)
if source is None or expected is None:
    raise SystemExit("Swift: the page has no example or no output")
(out / "Example.swift").write_text(source.group(1) + "\n", encoding="utf-8")
(out / "expected.out").write_text(expected.group(1) + "\n", encoding="utf-8")
PY
cmp swift/Sources/RiceMathVerifyExample/Example.swift target/swift/Example.swift \
  || { echo "Swift: the example source differs from the page" >&2; exit 1; }

"$PWD/target/swift/build/debug/RiceMathVerifyExample" > target/swift/example.out
cmp target/swift/expected.out target/swift/example.out \
  || { echo "Swift: the example output differs from the page" >&2; exit 1; }
echo "Swift gate passed"
