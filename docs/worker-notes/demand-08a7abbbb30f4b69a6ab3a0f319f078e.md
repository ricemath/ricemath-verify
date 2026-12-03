# Worker notes, VERIFY-WASM-1

- Plan: workspace member wasm/ (plain C ABI, call over f64 slots), docs/wasm.md, AGENTS.md exception, root members.
- Wrote wasm/src/lib.rs with 36 numbered functions (26 C export lines, then 10 core-only functions).
- Not done by design of the time budget: the C exports of the 10 core-only functions in capi/ (owner rule 1).
- Next: build, fix lint, run tests, write docs/wasm.md, run tools/gate.sh.
