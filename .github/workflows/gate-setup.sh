#!/usr/bin/env bash
# Network provisioning belongs here; tools/gate.sh stays offline.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
export CARGO_BUILD_JOBS=2 GOMAXPROCS=2
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy \
  octave liboctave-dev
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-package-lock \
  typescript@5.9.3 eslint@9 prettier@3 typescript-eslint@8 @types/node@22
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
