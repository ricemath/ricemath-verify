# Worker notes VERIFY-NPM-PUBLISH-JOB-SAFE
- Plan: rewrite .github/workflows/npm.yml (tag + dispatch dry-run, npm env publish), add tools/check_npm_workflow.py with --self-test, call it from tools/gate.sh.
- Why: npm publish must not run on manual runs; checker enforces it.
- Fixed ruff ISC003 in check_npm_workflow.py (only lint failure); npm checker self-test passes. Next: full gate run.
- 2026-12-09T04:50:09Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-f7dd29ba83e54972bc688eb48ceaec36.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:51:10Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-f7dd29ba83e54972bc688eb48ceaec36.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:52:10Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-f7dd29ba83e54972bc688eb48ceaec36.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_npm_workflow.py, tools/gate.sh.
- 2026-12-09T04:53:11Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-f7dd29ba83e54972bc688eb48ceaec36.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_npm_workflow.py, tools/gate.sh.
