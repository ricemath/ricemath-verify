#!/usr/bin/env bash
# Kotlin package: compile, run the tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: $tool is not installed" >&2; exit 1; }
done
stdlib="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$stdlib")" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-verify-capi
lib="$PWD/target/release/libricemath_verify_capi.so"
[ -f "$lib" ] || { echo "Kotlin: $lib was not built" >&2; exit 1; }

# The replay data is the set of files under tests/fixtures that the Java replay reads.
for data in exact.tsv values.tsv; do
  [ -f "tests/fixtures/$data" ] || { echo "Kotlin: tests/fixtures/$data is absent" >&2; exit 1; }
done

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/verify/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/verify/kotlin/*.kt kotlin/src/test/kotlin/*.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.verify.lib="$lib" -cp "$out/classes:$out/java:$stdlib" "$@"
}
for test in coverage replay errors page; do
  echo "Kotlin test: $test"
  run TestMainKt "$test"
done

# The example and its output come from the page.
python3 -I - "$out/example" <<'PAGE'
import re
import sys
from pathlib import Path

page = Path("kotlin/README.md").read_text(encoding="utf-8")
source = re.search(r"```kotlin\n(.*?)\n```", page, re.DOTALL).group(1) + "\n"
expected = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL).group(1) + "\n"
Path(sys.argv[1], "Example.kt").write_text(source, encoding="utf-8")
Path(sys.argv[1], "expected.out").write_text(expected, encoding="utf-8")
PAGE
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.verify.lib="$lib" \
  -cp "$out/example/classes:$out/classes:$out/java:$stdlib" ExampleKt > "$out/example/actual.out"
cmp "$out/example/expected.out" "$out/example/actual.out" || { echo "Kotlin: the example output differs from the page" >&2; exit 1; }
echo "Kotlin gate passed"
