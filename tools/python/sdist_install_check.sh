#!/usr/bin/env bash
# Install the Python source package into a new virtual environment and replay the fixtures on it.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# The source package holds no built C library: the ctypes layer must load the pyo3 module file.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
unset RICEMATH_VERIFY_LIB PYTHONPATH
archives=("$sdist_dir"/*.tar.gz)
if [ "${#archives[@]}" -ne 1 ] || [ ! -f "${archives[0]}" ]; then
  echo "need exactly one .tar.gz in $sdist_dir" >&2
  exit 1
fi
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
cd "$work"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation "${archives[0]}"
else
  mkdir unpacked
  tar -xzf "${archives[0]}" -C unpacked
  package=$(find unpacked -mindepth 1 -maxdepth 1 -type d)
  ln -s "$root/vendor" "$package/vendor"
  (cd "$package" && maturin build --release --offline --config "patch.crates-io.ricemath-core.path='$root/vendor/generated/num-core'" --out "$work/wheelhouse")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheelhouse" pyrmathverify
fi
mkdir run
cd run
"$py" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathverify")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"sdist check: _lib/ exists in the install: {package / '_lib'}")
from pyrmathverify import _native

module = pathlib.Path(importlib.util.find_spec("pyrmathverify._native_pyo3").origin).resolve()
loaded = pathlib.Path(_native.LIB._name).resolve()
if loaded != module:
    sys.exit(f"sdist check: ctypes layer loaded {loaded}, expected the module file {module}")
print(f"sdist check: ctypes layer loaded {loaded.name}")
PY
RICEMATH_VERIFY_REQUIRE_PYO3=1 RICEMATH_VERIFY_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
