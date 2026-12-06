Investigate the retained XLL load error 126 in the existing implementation.
Inspect the gate build and Windows imports without reading SDK files or changing the task plan.
Make the smallest permitted fix and prove it with the XLL harness and full project gate.
The existing XLL implementation and prerequisite tests are present; reproducing its cross build and Wine load before selecting a fix.
The cross-built XLL imports libgcc_s_seh-1.dll for compiler-emulated thread-local storage; the gate does not deploy that runtime. Checking Wine reproduction before linking it statically.
Added -static-libgcc to the two Windows link commands. Rebuilding and running prerequisite regressions; Wine currently cannot create its server directory in the sandbox's read-only runtime path.
The rebuilt XLL no longer imports libgcc_s_seh-1.dll; both binaries link with -Werror. All 66 prerequisite regressions pass. Full gate is running; Wine still fails before loading the harness because /run/user/1000 is read-only.
- 2026-12-06T16:52:29Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: docs/worker-notes/demand-cb2d16edc93047a9b3d46ca8ea40ab53.md, tools/gate.sh.
Full gate passed prerequisite, provenance-related fixture/spec/report checks, Rust lint, C lint, JavaScript lint, Python lint, and shell lint; remaining runtime checks are in progress.
The full gate continues through the existing project checks; no further source changes are needed for the missing MinGW runtime import.
The full gate passed Rust standard/no_std tests, docs and microcontroller build, then stopped when staticcheck tried to write its cache outside the writable checkout. Retrying with XDG_CACHE_HOME inside target; Wine remains separately blocked by /run/user/1000.
Retried the full gate using a writable local cache; monitoring its remaining checks and preserving the existing acceptance criteria.
Retried the full gate using a writable local cache; monitoring its remaining checks and preserving the existing acceptance criteria.
Retried the full gate using a writable local cache; monitoring its remaining checks and preserving the existing acceptance criteria.
Retried the full gate using a writable local cache; monitoring its remaining checks and preserving the existing acceptance criteria.
Retried the full gate using a writable local cache; monitoring its remaining checks and preserving the existing acceptance criteria.
Retried the full gate using a writable local cache; monitoring its remaining checks and preserving the existing acceptance criteria.
Final: statically linked the MinGW GCC runtime for the XLL and harness, removing the XLL's libgcc_s_seh-1.dll import. All 66 prerequisite tests pass; the full gate with a writable local cache passes every step through XLL cross compilation, clang-tidy and cppcheck, then Wine fails creating its server directory under read-only /run/user/1000. Harness execution, fresh/kept prefix timings, and GATE GREEN require a host with writable Wine runtime storage; no acceptance criterion was weakened.
