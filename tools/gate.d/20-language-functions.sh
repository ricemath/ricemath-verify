step "Languages: same functions as the C header; names of the header equal the names of the library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_verify_capi.so
