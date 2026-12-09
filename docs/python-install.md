# Install pyrmathverify

## Install with pip

```sh
pip install pyrmathverify
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels are abi3 wheels with the tag `cp311-abi3`.
One wheel works with CPython 3.11 and all later CPython versions.
The wheel has no runtime dependency.
See [the wheel notes](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathverify
```

On Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathverify
```

## Check the install

Run this command:

```sh
python -c "import pyrmathverify as verify; print(verify.abs_error(1.0, 1.25))"
```

The command prints `0.25`.
The same check in a Python file:

```python
import pyrmathverify as verify

print(verify.abs_error(1.0, 1.25))
print(verify.l2_norm([3.0, 4.0]))
```

## When no wheel matches your platform

The workflow builds no source distribution.
Build the wheel from a clone of the repository.
Use these tools:

- The Rust toolchain of `rust-toolchain.toml`: the `stable` channel, with `clippy` and `rustfmt`.
- `maturin`, version 1.9 or later and before 2.
- Python 3.11 or later.

Build the C library, copy it into the package, and build the wheel:

```sh
cargo build --locked --release -p ricemath-verify-capi
mkdir -p python/pyrmathverify/_lib
cp target/release/libricemath_verify_capi.so python/pyrmathverify/_lib/
cd python
CARGO_TARGET_DIR=../target/pyo3 maturin build --release --locked --out ../target/wheels
```

On macOS, the library is `libricemath_verify_capi.dylib`.
On Windows, it is `ricemath_verify_capi.dll`.
The gate of the repository builds the wheel with these commands.
Install the wheel in `target/wheels` with `pip install`.

## Use a C library that you built

The ctypes layer loads the C library when the compiled pyo3 module is not present.
Set the environment variable `RICEMATH_VERIFY_LIB` to the path of the library file:

```sh
export RICEMATH_VERIFY_LIB=/opt/libs/libricemath_verify_capi.so
```

The package looks in this order:

1. The file in `RICEMATH_VERIFY_LIB`, when the variable is set.
2. The copy in `pyrmathverify/_lib/` inside the installed package.
3. The file `target/release/` of a repository checkout.

When it finds no library, it raises `LibraryNotFoundError`.
The message has this form:

```text
Library not found: RICEMATH_VERIFY_LIB=(unset); installed wheel=<path>; repository build=<path>
```

`LibraryNotFoundError` is a subclass of `OSError`.

## Uninstall

```sh
pip uninstall pyrmathverify
```
