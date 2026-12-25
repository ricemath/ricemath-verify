#!/usr/bin/env bash
# Build the Python source package into the folder given as argument.
# Usage: build_sdist.sh <output folder>
# The root crate already puts LICENSE-MIT and LICENSE-APACHE at the top of the package, and maturin
# stops when python/ holds the same names. The two copies in python/ move aside for the build only
# (a wheel build needs them there) and come back when the script ends.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
root=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
park=$(mktemp -d "${TMPDIR:-/tmp}/sdist-licences.XXXXXX")
restore() {
  for name in LICENSE-MIT LICENSE-APACHE; do
    if [ -f "$park/$name" ]; then mv "$park/$name" "$root/python/$name"; fi
  done
  rmdir "$park"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE; do
  [ ! -f "$root/python/$name" ] || mv "$root/python/$name" "$park/$name"
done
cd "$root/python"
if python3 -c 'import maturin' 2>/dev/null; then
  python3 -m maturin sdist --out "$out"
else
  maturin sdist --out "$out"
fi
