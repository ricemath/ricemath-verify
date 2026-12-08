# Milestone VERIFY-MS-RELEASE-6f33572c: Release: the next version

- VERIFY-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/verify: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | ddc2a08e4dccae440f5a10dc6f953b8ff8ae87d6
- VERIFY-PYTHON-PYO3-PYRMATHVERIFY | Python pyrmathverify by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - VERIFY-PYTHON-PYO3-PYRMATHVERIFY-1 | pyo3 package python/pyo3 with module pyrmathverify._native_pyo3 and the error classes of _errors.py | 40b203be3af6fe8169f30614cbb346f32353fb37
    - VERIFY-PYTHON-WHEEL-PYRMATHVERIFY | Python wheel pyrmathverify: the Rust C library inside a platform wheel, import package pyrmathverify, gate step, wheel workflow | f6ede41871cf9ebba1da9c83d728d83944dad0b7
  - VERIFY-PYTHON-PYO3-PYRMATHVERIFY-2 | pyo3 functions with the ctypes signatures, the import switch in __init__.py, and updated .pyi stubs | 97d84fff2ef1222641ba0abafdab82478b9184f6
  - VERIFY-PYTHON-PYO3-PYRMATHVERIFY-3 | pyo3 replay with equal bits, maturin wheel build, wheels.yml, gate wheel step and docs/python.md | 5ca361ac2316225fa302e52930473bc12e1f96bb
