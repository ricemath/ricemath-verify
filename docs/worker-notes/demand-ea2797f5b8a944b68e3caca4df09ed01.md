# VERIFY-SWIFT-1-PACKAGE-TESTS-AND-PAGE

I will add a Swift 6 package over ricemath-verify-capi: Package.swift, C module map, throwing Double/Float wrappers, XCTest (coverage, replay, errors, four threads), gate.sh, and swift/README.md.

The page follows java/README.md and docs/pages/functions.md. Replay uses the same data and tolerances as the Java tests. Coverage reads C headers at run time and fails on an unwrapped name.

Next: read AGENTS.md, the C header, Java replay, check_pages.py, and an existing language gate so the Swift files match.
- Header has 71 `rm_verify_*` calls. Swift 6.1.3 is installed. C library release build is done. Writing Package.swift, the module map, throwing Double/Float wrappers, XCTest, gate.sh, and the page.
- `bash swift/gate.sh` exits 0: 4 XCTest cases, 7439 replay rows, example output matches the page. A PATH with no swift prints `SKIPPED: Swift:` and exits 0. `python3 -I tools/check_pages.py` prints `check_pages ok`. Full `tools/gate.sh` was not run here; it calls `swift/gate.sh` at the end.
- 2026-12-28T00:41:59Z launcher: no commit for 60 s; 94 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:43:02Z launcher: no commit for 61 s; 158 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:44:09Z launcher: no commit for 60 s; 224 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:45:11Z launcher: no commit for 60 s; 286 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:46:11Z launcher: no commit for 60 s; 347 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:47:13Z launcher: no commit for 60 s; 408 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:48:14Z launcher: no commit for 60 s; 469 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md.
- 2026-12-28T00:50:23Z launcher: no commit for 63 s; 598 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md, swift/Package.swift, swift/Sources/CRiceMathVerify/module.modulemap, swift/Sources/RiceMathVerifyExample/Example.swift, swift/not-in-this-package.tsv.
- 2026-12-28T00:53:58Z launcher: no commit for 60 s; 813 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md, swift/Package.swift, swift/Sources/CRiceMathVerify/module.modulemap, swift/Sources/RiceMathVerify/Verify.swift, swift/Sources/RiceMathVerifyExample/Example.swift, swift/not-in-this-package.tsv, swift/tests/RiceMathVerifyTests/SmokeTests.swift.
- 2026-12-28T00:54:59Z launcher: no commit for 60 s; 874 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md, swift/Package.swift, swift/Sources/CRiceMathVerify/module.modulemap, swift/Sources/RiceMathVerify/Verify.swift, swift/Sources/RiceMathVerifyExample/Example.swift, swift/not-in-this-package.tsv, swift/tests/RiceMathVerifyTests/SmokeTests.swift.
- 2026-12-28T01:01:21Z launcher: no commit for 60 s; 1256 s elapsed. Files changed so far: docs/worker-notes/demand-ea2797f5b8a944b68e3caca4df09ed01.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathVerify/module.modulemap, swift/Sources/RiceMathVerify/Verify.swift, swift/Sources/RiceMathVerifyExample/Example.swift, swift/gate.sh, swift/not-in-this-package.tsv, swift/tests/RiceMathVerifyTests/CoverageTests.swift, swift/tests/RiceMathVerifyTests/ErrorTests.swift, swift/tests/RiceMathVerifyTests/ReplayTests.swift, swift/tests/RiceMathVerifyTests/SmokeTests.swift.
