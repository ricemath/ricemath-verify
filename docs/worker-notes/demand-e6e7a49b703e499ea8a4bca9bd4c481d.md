Start: resolve conflict in tools/gate.d/12-number-forms.sh, then look at python test failures (gil_probe, pyo3 wheel).
Resolved gate.d/12 conflict (kept both gen lines); wheel test now compares __wrapped__. Next: check gil_probe collection.
