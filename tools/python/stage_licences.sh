#!/usr/bin/env bash
set -euo pipefail

cd "${BASH_SOURCE[0]%/*}/../.."
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    printf 'licence staging: missing repository-root file %s\n' "$name" >&2
    exit 1
  fi
done
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$name" "python/$name"
done
