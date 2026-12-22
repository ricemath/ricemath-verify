Plan: copy the three pinned template workflows, set the env block for ricemath-verify, keep the old publish job and the fixture replay step.
ci-template.md is not available offline: ask for it with NEEDS_INPUT.json.
tools/check_wheels_workflow.py checks wheels.yml: it needs the publish job text unchanged.
Workflows written, tests skip without python3. Waiting: ci-template.md fetch (NEEDS_INPUT.json). Next: run gate.
