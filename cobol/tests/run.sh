#!/usr/bin/env bash
# Build and test cobol/ against the C library. Run after:
#   cargo build --release -p ricemath-verify-capi
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
out=target/cobol
mkdir -p "$out"
flags=(-x -free -fstatic-call -Wno-unfinished -Wno-others -I cobol/copy -I cobol/tests)
libs=(target/release/libricemath_verify_capi.a -ldl -lpthread -lm)
cobc "${flags[@]}" -o "$out/replay" cobol/tests/replay.cob cobol/tests/support.c "${libs[@]}"
cobc "${flags[@]}" -o "$out/checks" cobol/tests/checks.cob "${libs[@]}"
cobc "${flags[@]}" -o "$out/example" cobol/examples/example.cob "${libs[@]}"
cargo run --offline --locked -j 2 --quiet -p ricemath-verify-wasm --example fixture_results > "$out/results.tsv"
"$out/replay" "$out/results.tsv"
"$out/checks"
awk '/^<!-- expected output of cobol\/examples\/example.cob -->$/ {m=1; next} m && /^```text$/ {b=1; next} b && /^```$/ {exit} b {print}' cobol/README.md > "$out/example.expected"
test -s "$out/example.expected"
"$out/example" > "$out/example.out"
diff -u "$out/example.expected" "$out/example.out"
