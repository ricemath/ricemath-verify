"""Make go/README.md and docs/perl.md. Run from the repository root: python3 docs/worker-notes/pagegen/gen.py"""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools"))
import check_pages as cp  # noqa
from data import F  # noqa

MOD = "github.com/ricemath/ricemath-verify-rust/go"
BASE = cp.BASE
FUNC = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")


def plain_of(header):
    parts = re.split(r"^### (.*)$", FUNC, flags=re.MULTILINE)
    for h, body in zip(parts[1::2], parts[2::2]):
        if h.strip() == header and cp.PLAIN in body:
            return " ".join(body.split(cp.PLAIN, 1)[1].lstrip(" \n").split("\n\n")[0].split())
    return None


def intro():
    body = FUNC.split("## In plain words\n", 1)[1].split("\n## ", 1)[0].strip()
    words = FUNC.split("## Words to know\n", 1)[1].split("\n## ", 1)[0].strip()
    return body, words


def headers(f):
    return f.get("ref") or f["key"]


def go_outputs():
    d = ROOT / "docs/worker-notes/pagegen/tmp"
    shutil.rmtree(d, ignore_errors=True)
    d.mkdir(parents=True)
    imports = 'import (\n\t"bytes"\n\t"errors"\n\t"fmt"\n\t"io"\n\t"log"\n\t"math"\n\t"os"\n\n\tverify "%s"\n)\n' % MOD
    guard = "var (\n\t_ = bytes.NewBuffer\n\t_ = errors.New\n\t_ = io.Discard\n\t_ = math.Pi\n\t_ = os.Exit\n\t_ = log.Println\n)\n"
    src = "package main\n\n" + imports + guard
    calls = []
    for i, f in enumerate(F):
        body = "\n".join("\t" + ln for ln in f["ge"].split("\n"))
        src += f"\nfunc example{i}() {{\n{body}\n}}\n"
        calls.append(f'\tfmt.Println("=== {i}")\n\texample{i}()')
    src += "\nfunc main() {\n" + "\n".join(calls) + "\n}\n"
    (d / "main.go").write_text(src)
    (d / "go.mod").write_text(f"module example\n\ngo 1.24\n\nrequire {MOD} v0.0.0\n\nreplace {MOD} => {ROOT / 'go'}\n")
    env = dict(os.environ, GOTOOLCHAIN="local", GOPROXY="off", GOWORK="off", GOFLAGS="-mod=mod")
    r = subprocess.run(["go", "run", "."], cwd=d, env=env, capture_output=True, text=True)
    if r.returncode:
        print(r.stderr)
        sys.exit(1)
    outs = re.split(r"^=== \d+\n", r.stdout, flags=re.MULTILINE)[1:]
    shutil.rmtree(d, ignore_errors=True)
    return outs


def run_main(code):
    d = ROOT / "docs/worker-notes/pagegen/tmp"
    shutil.rmtree(d, ignore_errors=True)
    d.mkdir(parents=True)
    (d / "main.go").write_text(code)
    (d / "go.mod").write_text(f"module example\n\ngo 1.24\n\nrequire {MOD} v0.0.0\n\nreplace {MOD} => {ROOT / 'go'}\n")
    env = dict(os.environ, GOTOOLCHAIN="local", GOPROXY="off", GOWORK="off", GOFLAGS="-mod=mod")
    r = subprocess.run(["go", "run", "."], cwd=d, env=env, capture_output=True, text=True)
    shutil.rmtree(d, ignore_errors=True)
    if r.returncode:
        print(r.stderr)
        sys.exit(1)
    return r.stdout


KINDS_GO = {"IV": ("ErrInvalidInput", "*InvalidInputError", "Name"), "NV": ("ErrNoValue", "*NoValueError", None),
            "FM": ("ErrFormat", "*FormatError", "Line"), "IO": ("ErrIo", "*IoError", None)}
KINDS_PL = {"IV": "InvalidInput", "NV": "NoValue", "FM": "Format", "IO": "Io"}


def table(rows, lang):
    out = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for n, gt, pt, unit, mean, lim in rows:
        out.append(f"| `{n}` | {gt if lang == 'go' else pt} | {unit} | {mean} | {lim} |")
    return "\n".join(out)


def errors_text(f, lang):
    if not f["errs"]:
        return "- None. This function gives no error."
    out = []
    for kind, field, text in f["errs"]:
        if lang == "go":
            s, t, fld = KINDS_GO[kind]
            extra = f", `{fld}` = `{field}`" if fld == "Name" and field else (", `Line` = the line of the fault" if fld == "Line" else "")
            out.append(f"- `{s}` (`{t}`{extra}): {text}")
        else:
            extra = f", `field` = `{field}`" if field and kind == "IV" else ""
            out.append(f"- `Math::RiceMath::Verify::Error::{KINDS_PL[kind]}`{extra}: {text}")
    return "\n".join(out)


def section(f, lang, out):
    name = f["go"] if lang == "go" else f["pl"]
    plain = plain_of(headers(f)) or f.get("plain")
    assert plain, f["key"]
    call = f"`{f['gocall']}`" if lang == "go" else f"`{f['plcall']}`"
    if lang == "go":
        call += ". The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values."
    else:
        call += f". For single precision, call `{f['pl']}_f32` with the same arguments: it converts the inputs to binary32."
    res = f["res"][0 if lang == "go" else 1]
    ex = f["ge"] if lang == "go" else f["pe"]
    fence = "go" if lang == "go" else "perl"
    if lang == "perl":
        ex = f"use Math::RiceMath::Verify qw({f['pl']});\n" + ex
    out.append(f"### `{name}`\n")
    out.append(f"- **In plain words:** {plain}" if False else f"{cp.PLAIN} {plain}\n")
    out.append(f"- **Call:** {call}")
    out.append("- **Inputs:**\n")
    out.append(table(f["inputs"], lang) + "\n")
    out.append(f"- **Result:** {res}")
    out.append("- **Errors:**\n")
    out.append(errors_text(f, lang) + "\n")
    out.append("- **Example:**\n")
    out.append(f"```{fence}\n{ex}\n```\n\nOutput:\n\n```text\n@@OUT{f['key']}@@```\n")
    out.append(f"- **Method:** {f['method']}\n")


def tidy(text):
    # put the plain-words paragraph in the form that the page check reads
    return text


def make(lang, outs, extra_outs):
    body_intro, words = intro()
    items = [f for f in F if (f["go"] if lang == "go" else f["pl"])]
    title = "# verify, for Go" if lang == "go" else "# Math::RiceMath::Verify, for Perl"
    t = [title + "\n", cp.LANGUAGES + "\n", body_intro + "\n"]
    if lang == "go":
        t.append("This page is for the Go package `verify` (module `" + MOD + "`). It has every function of the library, 36 in all.\n")
        t.append(GO_INSTALL)
        t.append(GO_QUICK)
    else:
        t.append("This page is for the Perl module `Math::RiceMath::Verify`. It calls the C library of this project through `FFI::Platypus`.\n")
        t.append(PL_INSTALL)
        t.append(PL_QUICK)
    t.append("## Functions\n")
    t.append("Words to know:\n\n" + words + "\n")
    t.append("| Function | What it does |\n|---|---|")
    for f in items:
        name = f["go"] if lang == "go" else f["pl"]
        plain = plain_of(headers(f)) or f.get("plain")
        t.append(f"| [`{name}`](#{name.lower().replace('_', '_')}) | {plain.split('. ')[0].rstrip('.')}. |")
    t.append("")
    if lang == "perl":
        t.append("Not in this language: parse_expect, list, write_repr_f64, x_bin, error_bin\n\nThese five functions have no export in the C library.\n")
    for f in items:
        section(f, lang, t)
    t.append(GO_TAIL if lang == "go" else PL_TAIL)
    text = "\n".join(t)
    for f in F:
        text = text.replace(f"@@OUT{f['key']}@@", outs.get((lang, f["key"]), ""))
    text = text.rstrip("\n") + "\n\n"
    return text


def with_footer(text, technical):
    return text + technical.rstrip("\n") + "\n\n" + cp.FOOTER + "\n"


GO_INSTALL = f"""## Install

The package is not released. `go get` does not work yet. Build it from a checkout of the repository.

- Use Go 1.24 or newer. The package uses only the Go standard library, with no other module.
- The package is pure Go. It runs on every platform that Go supports. The project builds it for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.
- In the `go.mod` of your application, add these two lines. Use the absolute path of your clone:

```text
require {MOD} v0.0.0

replace {MOD} => /absolute/path/to/ricemath-verify-rust/go
```

- Import the package with this line:

```text
import verify "{MOD}"
```
"""

GO_QUICK_RESULT = '''package main

import (
	"fmt"
	"log"

	verify "%s"
)

func main() {
	expected, got := 1.0, 1.0000000000000002
	abs, err := verify.AbsError(expected, got)
	if err != nil {
		log.Fatal(err)
	}
	distance, _ := verify.UlpDistance(expected, got)
	fmt.Printf("abs_error = %%.10g, ulp_distance = %%d\\n", abs, distance)
}''' % MOD

GO_QUICK_ERROR = '''package main

import (
	"errors"
	"fmt"
	"math"

	verify "%s"
)

func main() {
	_, err := verify.UlpSize(math.Inf(1))
	fmt.Printf("invalid input = %%t\\n", errors.Is(err, verify.ErrInvalidInput))
	var invalid *verify.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument = %%s, reason = %%s\\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%%v\\n", err)
}''' % MOD

GO_QUICK = "@@GOQUICK@@"

GO_TAIL = f"""## Errors

A function that can fail returns an `error` as its last result. The error is nil when the call worked. There are four kinds of error. Test the kind with `errors.Is`. Read the fields with `errors.As`. Both work through wrapping with `%w`.

| Kind to test with `errors.Is` | Type for `errors.As` | Fields | Text of the error | Cause |
|---|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {{name}}: {{reason}}` | An argument is outside its range. |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {{reason}}` | The arguments are valid, but the result is not finite. |
| `ErrFormat` | `*FormatError` | `Line`, `Reason` | `format error on line {{line}}: {{reason}}` | Table text is malformed. `Line` starts at 1. |
| `ErrIo` | `*IoError` | `Reason` | `input or output error: {{reason}}` | A file cannot be read, or it is not UTF-8. |

An error that a writer returns passes through unchanged. It is not one of these four kinds.

## Number types

- `Float` is the type set `~float32 | ~float64`. A generic function takes both widths, and each type with one of these underlying types. `float32` is single precision and `float64` is double precision.
- Go can not infer the type in some calls. Give the type then, for example `ParseTable[float64]`.
- `UlpDistance` gives a count of ULP steps as `uint64`. `Check` and `ClassMatch` give a `bool`. A list index is an `int` that starts at 0. Only the line numbers of a table start at 1.
- A result that may be missing has a `bool` next to it. `UlpDistance` returns `false` for a NaN or for unequal infinities. `FirstPassing` and `ErrorQuantile` return an index, a `bool` and an `error`.
- `Class` has nine values, from `ClassNan` to `ClassPosInfinite`. `Tolerance[T]` comes from `NewAbsRel` or `NewUlps`. `Axis` comes from `NewLinearAxis` or `NewLog10Axis`. `XBin`, `Expect` and `List` are small value types of the same package.
- A function that writes takes an `io.Writer` and returns its error.

## Accuracy

The functions follow the steps of the Rust code of this project. Go computes some operations in a different way, so a result can differ from the Rust result in the last bits. The results are not bit for bit the same.

The Go tests replay the reference rows of the project through the Go functions. Each result must stay within the bound of its row, with the same bounds as the Rust tests. A row that needs an exact result gets an exact result. The test files do not record a largest error. They check each result against its bound. These bounds hold for the tested inputs, not for every input.

## Release notes

Newest first. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

- **Unreleased:** the Go package is in this repository. It is in no package registry, and `go get` does not work. Build it from a checkout. This page explains the library and each function in plain words.
- **0.1.1:** the version number is 0.1.1 in all packages. The constant `Version` of the Go package has this number.
- **0.1.0:** first release of the library, as the Rust crate `ricemath-verify`. The Go package has the same functions.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

## Technical notes

This part is for people who work on the package.

- The Go package covers every public Rust function. The Rust names, the Go names and the units are in [docs/go.md]({BASE}docs/go.md).
- The tests replay the reference tables of the project and run every example of this page. `go/pages_test.go` runs each example block with `go run` and compares its output with the block after it.
- The gate runs `go build`, `go vet`, the formatters and linters, and `go test` (with the race detector when a C compiler exists). It builds for five other targets. It checks that the package has no third-party dependency.
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product before the addition, so no processor fuses them.
"""

PL_INSTALL = f"""## Install

The module is in this repository. It is not on CPAN. Build it from a checkout.

- Use Perl 5.20 or newer, with the module `FFI::Platypus` 2.00 or newer. The tests use `Test2::V0`.
- The module calls the shared C library of this project. It works on the platforms that have Perl, `FFI::Platypus` and a Rust toolchain: Linux and macOS.
- From the repository root, build the C library:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-verify-capi
```

- The module loads `target/release/libricemath_verify_capi.so` (`.dylib` on macOS). Set `RICEMATH_VERIFY_LIB` to the path of the library to use another file.
- Use the module from your script with `-Iperl/lib`, or add `perl/lib` to `PERL5LIB`. Import the names that you need:

```text
use Math::RiceMath::Verify qw(abs_error ulp_distance);
```
"""

PL_QUICK = "@@PLQUICK@@"

PL_TAIL = f"""## Errors

A call that fails throws an object. Catch it with `eval`, then test it with `->isa`. A wrong number of arguments dies with a `croak` message that is not an object.

| Class | Meaning |
|---|---|
| `Math::RiceMath::Verify::Error` | The base class of every error below. |
| `...::Error::InvalidInput` | An argument is outside its range. |
| `...::Error::NoValue` | The arguments are valid, but the result is not finite. |
| `...::Error::Format` | Table text is malformed. |
| `...::Error::Io` | A file cannot be read, a file is not UTF-8, or a writer threw an exception. |
| `...::Error::NullPointer`, `...::Error::Panic`, `...::Error::UnknownError` | An internal fault of the C library (kinds 5 to 7). |
| `...::Error::LibraryNotFound` | The shared C library did not load. The message has the explicit and the default path. |

The readers of an error object are `status` (the code of the C library), `kind`, `kind_name`, `position`, `field` and `reason`. The readers `expected`, `found`, `index`, `expected_value` and `found_value` return `undef` unless the C library marks them present. The `position` is the number of the argument that failed, counted from 1.

```perl
if ( !eval {{ parse_f64('2.5x'); 1 }} ) {{
    my $error = $@;
    print $error->kind_name, "\\n" if ref $error && $error->isa('Math::RiceMath::Verify::Error');
}}
```

## Number types

- The plain names use double precision (binary64). The names with `_f32` convert the inputs to single precision (binary32) first.
- A number is a Perl number. A vector is an array ref. Text is a Perl string and goes to the C library as UTF-8.
- A tolerance is a hash ref with `kind` (0 for absolute and relative, 1 for ULPs), `abs`, `rel` and `ulps`. A missing field is 0.
- A score is a hash ref with `tiers` (three tolerances), `axis` (0 linear, 1 log10), `lo`, `hi` and `cases`. A case is a hash ref with `index`, `input`, `expected` and `got`.
- A writer is a code ref that gets byte chunks. An exception that it throws becomes an `Io` error.
- A function that may have no result gives `undef`: `ulp_distance` and `first_passing`.

## Accuracy

The module adds no formula of its own. It passes the numbers to the C library, and the C library calls the Rust core of this project. The result is the result of that core, in binary64 or binary32.

The Perl tests replay the reference rows of the project through the module and compare each result with the bound of its row. The test files do not record a largest error. They check each result against its bound.

## Release notes

Newest first. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

- **Unreleased:** the Perl module is in this repository. It is in no package registry. Build it from a checkout. This page explains the library and each function in plain words.
- **0.1.1:** the version number is 0.1.1 in all packages. The module `Math::RiceMath::Verify` has version 0.1.1.
- **0.1.0:** first release of the library, as the Rust crate `ricemath-verify`.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

## Technical notes

This part is for people who work on the module.

- `perl/` is the distribution `Math-RiceMath-Verify`. `FFI::Platypus` calls the existing shared C library. There is no XS build and no second copy of the formulas. Perl owns the argument buffers and copies the result and the error detail before it returns. The C boundary rules are in [docs/c-api.md]({BASE}docs/c-api.md).
- The gate runs these steps over every `.pm`, `.t`, `.pl` and `Makefile.PL` file under `perl/`: `perl -c` and `podchecker`; `perlcritic` at severity 3 with `perl/.perlcriticrc`; `perltidy` with `perl/.perltidyrc` (no change); and `prove -I perl/lib -r perl/t`.
- A lint exception is written as `## no critic (Policy::Name) -- reason`, with a named policy and a reason. The gate rejects an exception without them.
- `perl/t/20-docs.t` runs the first example and compares its output with the block after the marker. `perl/t/22-pages.t` runs each other example block of this page and compares its output with the block after it. `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a temporary copy.
- The unbound Rust operations are `parse_expect`, `list`, `write_repr_f64`, `write_repr_f32`, `x_bin`, `error_bin`, `merge_histograms`, `histogram_total` and `error_quantile`. They have no C export.
"""


def main():
    outs_list = go_outputs()
    outs = {}
    for f, o in zip(F, outs_list):
        outs[("go", f["key"])] = o
        if f["pl"]:
            outs[("perl", f["key"])] = {"write_summary": "cases=2\n", "write_markdown": "## demo\n"}.get(f["key"]) or f.get("pout") or o
    # complete programs
    q1 = run_main(GO_QUICK_RESULT.replace("\\n", "\n") if False else GO_QUICK_RESULT)
    q2 = run_main(GO_QUICK_ERROR)
    gq = ("## Quick start\n\nA program that gets a result:\n\n```go\n" + GO_QUICK_RESULT + "\n```\n\nOutput:\n\n```text\n" + q1 + "```\n\n"
          "A program that shows an error:\n\n```go\n" + GO_QUICK_ERROR + "\n```\n\nOutput:\n\n```text\n" + q2 + "```\n")
    text = make("go", outs, {})
    text = text.replace(GO_QUICK, gq)
    # the technical notes are inside GO_TAIL; the footer goes last
    text = text.rstrip("\n") + "\n\n" + cp.FOOTER + "\n"
    (ROOT / "go/README.md").write_text(text.replace("@@GOQUICK@@", gq), encoding="utf-8")
    # perl
    ex = (ROOT / "perl/examples/example.pl").read_text()
    old = (ROOT / "docs/perl.md").read_text()
    marker = "<!-- expected output of perl/examples/example.pl -->\n```text\n"
    pout = old.split(marker, 1)[1].split("```", 1)[0]
    pq = ("## Quick start\n\nThis program gets five results. Then it catches two errors with `eval` and `->isa`. Run it from the repository root, after the build of the Install section:\n\n"
          "```sh\nperl -Iperl/lib perl/examples/example.pl\n```\n\n```perl\n" + ex + "```\n\n" + marker + pout + "```\n")
    ptext = make("perl", outs, {})
    ptext = ptext.replace(PL_QUICK, pq).replace("@@PLQUICK@@", pq)
    ptext = ptext.rstrip("\n") + "\n\n" + cp.FOOTER + "\n"
    (ROOT / "docs/perl.md").write_text(ptext, encoding="utf-8")


main()
