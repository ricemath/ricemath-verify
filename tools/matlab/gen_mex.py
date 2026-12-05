"""Generate scalar MATLAB wrappers and MEX adapters from the C header."""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPY = "Copyright (c) 2026 Kevin J. Rice"
TYPES = {"double": "mxDOUBLE_CLASS", "float": "mxSINGLE_CLASS",
         "int32_t": "mxINT32_CLASS", "uint64_t": "mxUINT64_CLASS"}


def scalar_signature(params: list[tuple[str, str]]) -> bool:
    """Accept only forms represented by the scalar gateway's readers and writers."""
    inputs = {"double", "float", "const RmVerifyTolerance *", "const RmVerifyTolerance_f32 *"}
    outputs = {f"{t} *" for t in TYPES}
    return any(n == "out" for _, n in params) and all(
        t in outputs if n in {"out", "present"} else t in inputs
        for t, n in params if n != "detail")


def adapter(name: str, params: list[tuple[str, str]]) -> str:
    """Emit a typed adapter with an element loop and exact output storage."""
    inputs = [(t, n) for t, n in params if n not in {"out", "present", "detail"}]
    outputs = [(t.removesuffix(" *").strip(), n) for t, n in params if n in {"out", "present"}]
    lines = [f"static mxArray *call_{name}(const mxArray *const *a, const mxArray *shape) {{"]
    if len(outputs) > 1:
        fields = ", ".join(f'"{n}"' for _, n in outputs)
        lines += [f"  const char *fields[] = {{{fields}}};",
                  f"  mxArray *result = mxCreateStructMatrix(1, 1, {len(outputs)}, fields);"]
    for t, n in outputs:
        lines += [f"  mxArray *{n}_array = numeric(shape, {TYPES[t]});"]
        if len(outputs) > 1:
            lines += [f'mxSetField(result, 0, "{n}", {n}_array);']
    lines += ["  for (size_t i = 0; i < mxGetNumberOfElements(shape); ++i) {"]
    args = []
    for j, (t, _) in enumerate(inputs):
        if "Tolerance" in t:
            base = t.removeprefix("const ").removesuffix(" *")
            scalar = "float" if name.endswith("_f32") else "double"
            lines += [f'    {base} tolerance = {{integer_field(a[{j}], "kind"),',
                      f'      ({scalar})field(a[{j}], "abs"),',
                      f'      ({scalar})field(a[{j}], "rel"), ulps_field(a[{j}])}};']
            args += ["&tolerance"]
        else:
            args += [f"({t})number(a[{j}], i)"]
    lines += [f"    {t} {n} = 0;" for t, n in outputs]
    lines += ["    RmVerifyErrorDetail detail = {0};"]
    args += [f"&{n}" for _, n in outputs] + ["&detail"]
    lines += [f"    checked(rm_verify_{name}({', '.join(args)}), &detail);"]
    lines += [f"    (({t} *)mxGetData({n}_array))[i] = {n};" for t, n in outputs]
    return "\n".join([
        *lines, "  }", f"  return {'result' if len(outputs) > 1 else 'out_array'};",
        "}"]).replace("(double)", "")


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Read declarations, classify unsupported forms, and render all outputs."""
    header = (ROOT / "capi/include/ricemath_verify.h").read_text()
    declarations = re.findall(r"^int32_t rm_verify_(\w+)\(([^;]+)\);", header, re.MULTILINE)
    files, table, bound, skipped = {}, [], [], []
    for name, signature in declarations:
        if name == "parse_f32":
            skipped.append(name)
        if name.endswith("_f32") or name in {"parse_f32", "error_kind"}:
            continue
        params = [tuple(re.fullmatch(r"(.+?)(\w+)", p.strip()).groups())
                  for p in signature.split(",")]
        params = [(re.sub(r"\s*\*\s*", " *", t).strip(), n) for t, n in params]
        if not scalar_signature(params):
            skipped.append(name)
            continue
        inputs = [(t, n) for t, n in params if n not in {"out", "present", "detail"}]
        for export in (name, name + "_f32"):
            typed = dict(declarations)[export]
            parsed = [re.fullmatch(r"(.+?)(\w+)", p.strip()).groups()
                      for p in typed.split(",")]
            table.append(adapter(export, [
                (re.sub(r"\s*\*\s*", " *", t).strip(), n) for t, n in parsed]))
        shape = next(i for i, (t, _) in enumerate(inputs) if "*" not in t)
        table.append(f'ENTRY("{name}", {len(inputs)}, {shape}, call_{name}, call_{name}_f32),')
        bound.append(name)
        arguments = ", ".join(n for _, n in inputs)
        doc = re.search(r"/\* ([^\n]*) \*/\nint32_t rm_verify_" + name + r"\(", header)[1]
        files[f"+ricemath/+verify/{name}.m"] = (
            f"function result = {name}(varargin)\n    % {name.upper()} {doc}\n"
            f"    % Usage: result = ricemath.verify.{name}({arguments})\n"
            "    % Inputs: real arrays in C argument order; singleton dimensions broadcast.\n"
            f"    % Input units: {arguments} follow the C header description above.\n"
            "    % Output: out; optional results have C fields out (uint64), present (int32).\n"
            "    % Errors: ricemath:verify:<kind> contains the C error detail text.\n"
            f"    % {COPY}\n\n    result = ricemath_verify_call('{name}', varargin{{:}});\nend\n")
    for name in ("version", "error_kind", "error_kind_name"):
        bound.append(name)
        files[f"+ricemath/+verify/{name}.m"] = (
            f"function result = {name}(varargin)\n    % {name.upper()} C library {name} helper.\n"
            "    % Usage: result = ricemath.verify." + name + "(code) (version takes no input).\n"
            "    % Input/output: dimensionless int32 code or library-owned text copied to char.\n"
            f"    % Errors: ricemath:verify:invalid_input for invalid arguments.\n    % {COPY}\n\n"
            f"    result = ricemath_verify_call('{name}', varargin{{:}});\nend\n")
    functions = [s for s in table if not s.startswith("ENTRY")]
    entries = [s for s in table if s.startswith("ENTRY")]
    files["ricemath_verify_mex_table.h"] = "\n".join(
        ["/* Generated; do not edit. */", *functions, "static const Entry entries[] = {", *entries,
         "};", "static const char *names[] = {" + ", ".join(f'"{n}"' for n in bound) + "};", ""])
    files["miss_hit.cfg"] = "enable: false\n"
    return files, bound, skipped


def main() -> int:
    """Write generated files or compare their complete set without changing them."""
    files, bound, skipped = generate()
    if sys.argv[1:] in (["--list"], ["--list-skipped"]):
        print("\n".join(skipped if sys.argv[1] == "--list-skipped" else bound))
        return 0
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit("usage: gen_mex.py [--check|--list|--list-skipped]")
    existing = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()}
    changed = False
    for name in sorted(existing | files.keys()):
        path = DEST / name
        old, new = path.read_text() if path.exists() else "", files.get(name, "")
        if old != new or name not in files or not path.exists():
            changed = True
            if "--check" in sys.argv:
                if old == new:
                    print(f"--- {name}\n+++ /dev/null")
                print("".join(difflib.unified_diff(
                    old.splitlines(keepends=True), new.splitlines(keepends=True),
                                                fromfile=name, tofile=name)), end="")
            elif name in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
            else:
                path.unlink()
    return int(changed and "--check" in sys.argv)


if __name__ == "__main__":
    sys.exit(main())
