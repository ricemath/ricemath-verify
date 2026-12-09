# Worker notes VERIFY-NPM-PUBLISH-JOB-SAFE
- Plan: rewrite .github/workflows/npm.yml (tag + dispatch dry-run, npm env publish), add tools/check_npm_workflow.py with --self-test, call it from tools/gate.sh.
- Why: npm publish must not run on manual runs; checker enforces it.
- Fixed ruff ISC003 in check_npm_workflow.py (only lint failure); npm checker self-test passes. Next: full gate run.
