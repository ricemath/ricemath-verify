# pyrmathverify wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each runner below.
All wheels are abi3 wheels for CPython 3.11 and later (`cp311-abi3`).

| Operating system | CPU     | Runner           | Wheel platform tag               |
|------------------|---------|------------------|----------------------------------|
| Linux            | x86_64  | `ubuntu-24.04`     | `manylinux` (`manylinux: auto`)  |
| Linux            | aarch64 | `ubuntu-24.04-arm` | `manylinux` (`manylinux: auto`)  |
| macOS            | x86_64  | `macos-15-intel`   | `macosx_11_0_x86_64`             |
| macOS            | arm64   | `macos-15`         | `macosx_11_0_arm64`              |
| Windows          | x64     | `windows-2022`     | `win_amd64`                      |

The workflow builds no `musllinux` wheel and no 32-bit wheel.
It sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`, so the macOS wheels need macOS 11.0 or later.
The workflow sets no glibc version by hand. The `manylinux: auto` option picks it.
The workflow builds no source distribution.

Each job installs its wheel in a new virtual environment.
It then replays the fixtures through both layers.

## What is inside a wheel

- The compiled pyo3 module `pyrmathverify._native_pyo3`.
- The C library in `pyrmathverify/_lib/` (`.so`, `.dylib` or `.dll`).
- The ctypes layer: the Python files of `pyrmathverify/`.
- The marker file `py.typed` and the `.pyi` stub file.

The wheel has no runtime dependency (`dependencies = []`).
The package uses the pyo3 module when it is present.
The ctypes layer loads the bundled C library only when the module is not present.

## How a release is made

1. Set `version` in `python/pyproject.toml`.
2. Push a tag with the name `py-v<version>`.
3. The workflow builds and tests the wheels.
4. The job `publish` uploads them to PyPI with trusted publishing.

The Rust tag `v*` does not start this workflow.
A run that you start by hand builds the wheels and publishes nothing.
The [release guide](python-release.md) has the steps.
