step "Blood: offline native package, fresh tests and bit-for-bit replay"
require_tool blood
node --test --test-reporter=dot blood/check/gate-tests.mjs
blood_tests=$(node tools/blood_gate.mjs --check)
node tools/blood_gate.mjs --names
node tools/blood_gate.mjs --prepare
nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table > target/blood/table.tsv
nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table > target/blood/table-again.tsv
cmp target/blood/table.tsv target/blood/table-again.tsv
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
# Keep stdout live and validate its summary in the pipe; pipefail preserves compiler failures.
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test) | tee /dev/stderr | node tools/blood_gate.mjs --summary "$blood_tests"
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood lint)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build check.main -o ../check)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build example.main -o ../example)
target/blood/example > target/blood/example.out
node tools/blood_gate.mjs --page target/blood/example.out
node blood/check/replay-tests.mjs target/blood/table.tsv target/blood/check
