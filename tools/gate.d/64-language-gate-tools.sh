set -eu

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

for entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  script=${entry%%:*}
  tool=${entry#*:}
  path="$script/gate.sh"
  if grep -Eq 'S[K]IPPED' "$path"; then
    echo "language gate tools: $path contains a skipped-tool check" >&2
    exit 1
  fi
  if output=$(PATH="$bin" bash "$path" 2>&1); then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ] || ! case "
$output
" in *"
MISSING TOOL: $tool
"*) true ;; *) false ;; esac; then
    echo "language gate tools: $path did not report MISSING TOOL: $tool with status 1" >&2
    exit 1
  fi
done

echo "language gate tools: all four missing-tool checks passed"
