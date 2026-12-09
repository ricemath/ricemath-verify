Plan: write docs/python-install.md, python-wheels.md, python-notes.md from wheels.yml, _native.py, pyproject, pyo3 code.
Add [project.urls] keys, one README sentence, python/tests/test_pypi_docs.py.
Done: all six files written. Ruff check and format pass. 5 of 6 doc tests pass here.
Not run: test_python_blocks_run and tools/gate.sh. This machine has no cargo, so the C library is not built.
Test file needs the exec bit (ruff INP001 with shebang); set in git index with update-index.
