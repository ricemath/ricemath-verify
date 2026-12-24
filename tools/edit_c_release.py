"""One-time edit of .github/workflows/c-release.yml for the level and Windows ARM64 archives."""

P = ".github/workflows/c-release.yml"
s = open(P).read()


def sub(old, new):
    global s
    assert old in s, old
    s = s.replace(old, new, 1)


start = s.index("        include:\n") + len("        include:\n")
end = s.index("    runs-on: ${{ matrix.os }}")
base = [
    ("x86_64-unknown-linux-gnu", "ubuntu-24.04", "so", "a"),
    ("aarch64-unknown-linux-gnu", "ubuntu-24.04-arm", "so", "a"),
    ("x86_64-apple-darwin", "macos-15-intel", "dylib", "a"),
    ("aarch64-apple-darwin", "macos-15", "dylib", "a"),
    ("x86_64-pc-windows-msvc", "windows-2025", "dll", "lib"),
    ("aarch64-pc-windows-msvc", "windows-11-arm", "dll", "lib"),
]


def ent(t, o, sh, st, lv):
    r = f"          - target: {t}\n            os: {o}\n            shared: {sh}\n            static: {st}\n            level: {lv}\n"
    if lv != "baseline":
        r += f"            rustflags: -C target-cpu={lv} -C target-feature=-fma\n"
    return r


out = "".join(ent(*b, "baseline") for b in base)
for b in (base[0], base[4]):
    for lv in ("x86-64-v3", "x86-64-v4"):
        out += ent(*b, lv)
s = s[:start] + out + s[end:]

sub("      TARGET: ${{ matrix.target }}\n", "      TARGET: ${{ matrix.target }}\n      LEVEL: ${{ matrix.level }}\n")
sub("  LIB_HEADER: ricemath_verify.h\n", "  LIB_HEADER: ricemath_verify.h\n  LIB_WASM_PACKAGE: ricemath-verify-wasm\n  LIB_REPLAY_EXAMPLE: fixture_results\n")
sub(
    '      - name: Build the C libraries\n        run: cargo build',
    '''      - name: Check the processor level of this runner
        run: |
          mkdir -p dist target
          echo "RUN_LEVEL=yes" >> "$GITHUB_ENV"
          if [[ "$LEVEL" != baseline ]]; then
            rustc tests/c-archives/cpu.rs -o target/cpu
            if ! target/cpu "$LEVEL"; then
              if [[ "$LEVEL" == x86-64-v4 ]]; then
                echo "RUN_LEVEL=no" >> "$GITHUB_ENV"
                echo "$TARGET $LEVEL: built and not run" > "dist/not-run-${TARGET}-${LEVEL}.txt"
              else
                echo "ERROR: this runner has no $LEVEL" >&2
                exit 1
              fi
            fi
          fi
      - name: Make the fixture results with the baseline build
        if: env.RUN_LEVEL == 'yes'
        env:
          RUSTFLAGS: ''
        run: cargo run --locked --release --quiet -p "$LIB_WASM_PACKAGE" --example "$LIB_REPLAY_EXAMPLE" > fixture_results.tsv
      - name: Build the C libraries
        env:
          RUSTFLAGS: ${{ matrix.rustflags }}
        run: cargo build''',
)
sub(
    '          package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n',
    '          package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n          if [[ "$LEVEL" != baseline ]]; then package="${package}-${LEVEL}"; fi\n',
)
sub("        if: runner.os != 'Windows'\n", "        if: runner.os != 'Windows' && env.RUN_LEVEL == 'yes'\n")
sub("        if: runner.os == 'Windows'\n", "        if: runner.os == 'Windows' && env.RUN_LEVEL == 'yes'\n")
sub(
    "          $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath",
    "          $arch = if ($env:TARGET -like 'aarch64*') { 'arm64' } else { 'x64' }\n"
    "          $component = if ($arch -eq 'arm64') { 'Microsoft.VisualStudio.Component.VC.Tools.ARM64' } else { 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64' }\n"
    "          $vs = & $vswhere -latest -products '*' -requires $component -property installationPath",
)
sub("-arch=x64 &&", "-arch=$arch -host_arch=$arch &&")
sub(
    "      - name: Pack with stable",
    '''      - name: Replay the fixture results through the library of the archive
        if: env.RUN_LEVEL == 'yes'
        run: |
          python -m pip install pytest
          PYTHONPATH="$PWD/python" RICEMATH_VERIFY_LIB="$PWD/$PACKAGE/lib/$SHARED" \\
            RICEMATH_VERIFY_RESULTS="$PWD/fixture_results.tsv" \\
            python -m pytest -q -p no:cacheprovider -k ctypes python/tests/test_replay.py
      - name: Pack with stable''',
)
sub("name: c-archive-${{ matrix.target }}", "name: c-archive-${{ matrix.target }}-${{ matrix.level }}")
sub(
    "x86_64-pc-windows-msvc; do\n            extension=tar.gz",
    "x86_64-pc-windows-msvc aarch64-pc-windows-msvc; do\n            extension=tar.gz",
)
sub(
    '          archives=(*.tar.gz *.zip)\n          test "${#archives[@]}" -eq 5\n',
    '''          for target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
            for level in x86-64-v3 x86-64-v4; do
              extension=tar.gz
              if [[ "$target" == *windows* ]]; then extension=zip; fi
              test -s "${LIB_CAPI_PACKAGE}-${version}-${target}-${level}.${extension}"
            done
          done
          archives=(*.tar.gz *.zip)
          test "${#archives[@]}" -eq 10
          { echo 'Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'; cat not-run-*.txt 2>/dev/null || true; } > ../release-notes.txt
''',
)
sub("--notes 'Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'", "--notes-file release-notes.txt")
open(P, "w").write(s)
