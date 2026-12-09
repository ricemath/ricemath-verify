# Notes demand-22f6c7d6f0e043fda916fc4c0b6de3c3
- Plan: fix npm.yml triggers/jobs (tag npm-v*, dry-run on dispatch, publish only on tag with environment npm).
- Add tools/check_npm_workflow.py (stdlib, --self-test), call from tools/gate.sh.
- Run actionlint and gate.sh.
- Wrote npm.yml (test + publish jobs), check_npm_workflow.py, gate call. Checker self-test ok. chmod 644 denied (file is 664). actionlint not installed. Next: gate.
