#!/usr/bin/env bash
# Visual Basic: build the C# assembly with two Visual Basic programs, run the tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-verify-capi
lib="$PWD/target/release/libricemath_verify_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: $lib was not built" >&2; exit 1; }

# The replay data is the set of files under tests/fixtures that the C# replay reads.
for data in exact.tsv values.tsv MANIFEST; do
  [ -f "tests/fixtures/$data" ] || { echo "Visual Basic: tests/fixtures/$data is absent" >&2; exit 1; }
done

out=target/vb
mkdir -p "$out/nosrc"
for project in vb/tests/RiceMath.Verify.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/$out/nosrc"
  dotnet build "$project" -c Release --no-restore -warnaserror
done

RICEMATH_VERIFY_LIB="$lib" dotnet "$out/RiceMath.Verify.Vb.Tests/bin/Release/net10.0/RiceMath.Verify.Vb.Tests.dll"

# The example and its output come from the page: the file of the example must equal the page.
python3 -I - "$out" <<'PAGE'
import re
import sys
from pathlib import Path

page = Path("vb/README.md").read_text(encoding="utf-8")
source = re.search(r"```vb\n(.*?)\n```", page, re.DOTALL).group(1) + "\n"
expected = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL).group(1) + "\n"
if Path("vb/example/Program.vb").read_text(encoding="utf-8") != source:
    sys.exit("Visual Basic: vb/example/Program.vb differs from the example of vb/README.md")
Path(sys.argv[1], "expected.out").write_text(expected, encoding="utf-8")
PAGE
RICEMATH_VERIFY_LIB="$lib" dotnet "$out/Example/bin/Release/net10.0/Example.dll" > "$out/actual.out"
cmp "$out/expected.out" "$out/actual.out" || { echo "Visual Basic: the example output differs from the page" >&2; exit 1; }
echo "Visual Basic gate passed"
