step "Assistant descriptions: self-test of the check, then each entry, example and question"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so" python3 tools/check_assistant.py pyrmathverify --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so" python3 tools/check_assistant.py pyrmathverify
