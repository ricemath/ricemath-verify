step "Basics: self-test and check of files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list and pkg-config file of the C library"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-verify-capi "$basics_tmp/sbom.cdx.json"
test -s "$basics_tmp/sbom.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/ricemath_verify.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_verify_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_verify_capi
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_verify_capi > "$basics_tmp/flags"
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(cat "$basics_tmp/flags") -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > "$basics_tmp/example.out"
diff -u target/capi/example.expected "$basics_tmp/example.out"
