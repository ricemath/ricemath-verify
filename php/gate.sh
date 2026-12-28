#!/usr/bin/env bash
# Gate of the PHP package: declarations, syntax, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

echo "== PHP: version and FFI extension"
php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "ERROR: PHP is older than 8.2: " . PHP_VERSION . "\n"); exit(1); }'
php -r 'if (!extension_loaded("ffi")) { fwrite(STDERR, "ERROR: the PHP extension ffi is not loaded\n"); exit(1); }'

echo "== PHP: declarations come from the headers"
python3 -I tools/gen_php.py --check

echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-verify-capi
lib="$PWD/target/release/libricemath_verify_capi.so"
[ -f "$lib" ] || { echo "ERROR: $lib was not built" >&2; exit 1; }
mkdir -p target/php

# The replay data is the committed tables that the Java replay step reads (tests/fixtures/exact.tsv and
# values.tsv). No command of the Java step writes them, so there is nothing to run here.
echo "== PHP: syntax"
while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -not -path 'php/vendor/*' | sort)

echo "== PHP: tests and the example of the page"
for test in coverage replay errors loader page; do
  echo "-- $test"
  RICEMATH_VERIFY_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP gate passed"
