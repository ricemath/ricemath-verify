# Worker notes: VERIFY-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES
- Done: ci.yml trigger and concurrency text (point 1); CHANGELOG line (point 3).
- Review finding: .github/workflows/gate-prerequisites.mjs changed outside packet scope. Restored to base text (point 2 needs it changed, so it is blocked).
- Blocked: base gate-prerequisites.mjs line 191 asserts the old `on: [push, pull_request]` text; gate.sh line 45 runs it. Its one test fails with the new ci.yml (verified: `node --test`, 1 fail, 124 pass).
- Needs owner: packet permission for .github/workflows/gate-prerequisites.mjs (see NEEDS_OWNER.json).
- Gate not run to GATE GREEN: it fails at that node step until the owner decides.
