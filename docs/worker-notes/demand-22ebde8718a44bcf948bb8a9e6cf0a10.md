Start: inspect r/ and gate.sh; failure: libricemath_verify_capi.so not found at R install time.
Cause: stale r/src/*.o/.so tracked in git; untracked, added r/.gitignore. Next: run gate.
