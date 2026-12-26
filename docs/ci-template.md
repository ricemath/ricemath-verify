# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files come from ricemath-roots commit `15fc77b485c44db343662499f8178473234f911f`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. This library uses these values.

| Name | Value | Meaning | Files |
| --- | --- | --- | --- |
| `LIB_CRATE` | `ricemath-verify` | Name of the main crate | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-verify-capi` | Cargo package of the C library | all three |
| `LIB_CAPI_FILE` | `ricemath_verify_capi` | File stem of the C library | `release-ci.yml`, `wheels.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_verify.h` | Name of the C header | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-verify-wasm` | Cargo package of the wasm crate | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathverify` | Name of the Python package | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | Example that writes the fixture replay | `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
This library keeps its existing publish job, package name and URL.

The wheel tests use `fixture_results.tsv`, `test_replay.py` and `test_pyo3_wheel.py`.
They do not use the template library's catalog feature.
The wheel workflow installs stable Rust with rustup.
The local wheel checker requires a version tag comment on each action pin.
The template toolchain action has a `stable` comment.
The shell step keeps that checker green.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Package test

`release-ci.yml` tests the unpacked `.crate` file of `LIB_CRATE` on every system (native, Alpine, emulated). The other crates keep only their function tests.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-verify`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
