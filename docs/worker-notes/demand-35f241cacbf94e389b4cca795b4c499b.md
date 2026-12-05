Task: VERIFY-CAPI-MUTANTS-4-CLASS-CODE.
Add an exported C API regression test for positive normal class codes.
Check the listed mutation and inspect the text-copy timeout without changing production behavior.
Run focused tests, workspace tests, and the declared project gate; record limitations.
Confirmed PosNormal tag and fallback both equal 7; the listed deletion is equivalent. Mutation run started (92 mutants); add exported boundary coverage and document the equivalence.
Added optional-detail regression tests for positive normals in both precisions and the equivalence/timeout report. Focused tests started; production code remains unchanged.
Initial checks exposed a redundant cast and a macro safety-comment placement lint; both corrected. Mutation output confirms the equivalent PosNormal deletion and unbounded copy_text division loop.
Both focused tests pass in 0.00 s. Workspace tests and gate are running; the first mutation sweep still has no additional reported survivors.
Validation continues: initial full mutation sweep, workspace compilation, and gate are active. No production changes or new dependencies were needed.
Workspace tests, focused clippy, and formatting pass. Initial full mutation run: 92 tested, 72 caught, 18 unviable, one equivalent missed, one timeout; exit 3. Starting required repeat sweep.
Repeat mutation sweep is active. Gate has passed Rust tests, no_std host tests, lint checks, documentation, and the microcontroller build; language-binding checks continue.
Gate stopped at Go staticcheck: its default cache is read-only in this sandbox. Rerun with XDG_CACHE_HOME under target; no repository configuration changes.
Repeat sweep reproduces the copy_text timeout; cache-redirected gate is running. The only listed survivor is equivalent because both return paths yield tag 7.
Monitoring repeat mutation sweep and cache-redirected gate; no code changes pending. Validation status is recorded from command output.
Monitoring repeat mutation sweep and cache-redirected gate; no code changes pending. Validation status is recorded from command output.
Monitoring repeat mutation sweep and cache-redirected gate; no code changes pending. Validation status is recorded from command output.
Finished: repeat mutation run matches initial results (72 caught, 18 unviable, one equivalent missed, one timeout). Cache-redirected tools/gate.sh exited 0 with final line GATE GREEN. All task work complete; production files unchanged.
