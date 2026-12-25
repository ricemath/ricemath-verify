#!/usr/bin/env bash
# Network provisioning belongs here; tools/gate.sh stays offline.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
export CARGO_BUILD_JOBS=2 GOMAXPROCS=2
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  binutils build-essential clang-tidy cppcheck \
  perl libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy \
  octave octave-dev r-base r-cran-testthat python3 python3-pip python3-venv \
  gcc-mingw-w64-x86-64 wine wine64 gfortran gnat gprbuild unzip
# fpm: pinned release binary from the fpm project, put in the folder the gate adds to PATH.
mkdir -p "$HOME/.local/rlang/bin"
curl -fsSL -o "$HOME/.local/rlang/bin/fpm" https://github.com/fortran-lang/fpm/releases/download/v0.12.0/fpm-0.12.0-linux-x86_64-gcc-12
chmod +x "$HOME/.local/rlang/bin/fpm"
# alr: pinned release binary from the Alire project; it installs the Ada tools the gate needs.
mkdir -p "$HOME/.local/alire/bin"
curl -fsSL -o "$HOME/.local/alire/alr.zip" https://github.com/alire-project/alire/releases/download/v2.1.0/alr-2.1.0-bin-x86_64-linux.zip
unzip -o -q "$HOME/.local/alire/alr.zip" -d "$HOME/.local/alire"
export PATH="$HOME/.local/alire/bin:$PATH"
alr --non-interactive toolchain --select gnat_native gprbuild
alr --non-interactive install gnatformat gnatprove gnatcheck
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-package-lock \
  typescript@5.9.3 eslint@9.39.5 prettier@3.10.1 typescript-eslint@8.74.0 @types/node@22.20.7
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Fetch each locked package, including packages outside the workspace.
git ls-files -z -- 'Cargo.lock' '**/Cargo.lock' | while IFS= read -r -d '' lock; do
  cargo fetch --locked --manifest-path "${lock%Cargo.lock}Cargo.toml"
done
