"""Generate MATLAB wrappers and MEX adapters from the C header."""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPY = "Copyright (c) 2026 Kevin J. Rice"
TYPES = {
    "double": "mxDOUBLE_CLASS",
    "float": "mxSINGLE_CLASS",
    "int32_t": "mxINT32_CLASS",
    "uint64_t": "mxUINT64_CLASS",
    "size_t": "mxUINT64_CLASS",
}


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


def out_buffer(name: str, base: str) -> tuple[str, str]:
    """Return the declaration and the argument of the caller output."""
    if name.startswith("merge_histograms"):
        # The merge writes 35 counts, so the caller buffer is an array and not one value.
        return "  uint64_t out[35] = {0};", "out"
    return f"  {base} out = {{0}};", "&out"


def out_result(name: str, out: str, names: set, structs: dict) -> list[str]:
    """Return the lines that turn the caller output into the MATLAB result."""
    if name.startswith("merge_histograms"):
        return [
            "  mxArray *result = mxCreateNumericMatrix(1, 35, mxUINT64_CLASS, mxREAL);",
            "  memcpy(mxGetData(result), out, sizeof(out));",
        ]
    return slice_result(out, names, structs)


def scalar_input(kind: str, slot: int) -> str:
    """Read a scalar without losing unsigned integer precision."""
    if kind in {"size_t", "uint64_t"}:
        return f"unsigned_scalar(a[{slot}])"
    if kind == "int32_t":
        return f"integer(number(a[{slot}], 0))"
    return f"({kind})number(a[{slot}], 0)"


def slice_adapter(name: str, params: list[tuple[str, str]], structs: dict) -> str:
    """Emit one reduction, text, buffer, or callback adapter."""
    lines = [
        f"static mxArray *call_{name}(const mxArray *const *a, const mxArray *shape) {{",
        "  (void)shape;",
        "  RmVerifyErrorDetail detail = {0};",
    ]
    args, frees, inputs = [], [], []
    for t, n in params:
        base = t.removeprefix("const ").removesuffix(" *")
        slot = len(inputs)
        if n == "detail":
            args.append("&detail")
        elif n == "out":
            decl, arg = out_buffer(name, base)
            lines.append(decl)
            args.append(arg)
        elif n == "w":
            lines.append("  Bytes bytes = {NULL, 0};")
            args.append("append_bytes")
        elif n == "ctx":
            args.append("&bytes")
        elif n == "buffer":
            lines += [
                "  size_t capacity = file_capacity(a[0]);",
                "  uint8_t *buffer = mxCalloc(capacity + 1, 1);",
            ]
            args.append("buffer")
        elif n == "capacity":
            args.append("capacity")
        elif n == "len" or n.endswith("_len"):
            args.append(f"{inputs[-1]}_len")
        elif "*" in t:
            inputs.append(n)
            setup, cleanup, arg = slice_pointer(base, n, slot, structs)
            lines += setup
            frees += cleanup
            args.append(arg)
        else:
            inputs.append(n)
            lines.append(
                f'  if (mxGetNumberOfElements(a[{slot}]) != 1) {{ invalid("Expected scalar"); }}'
            )
            args.append(scalar_input(t, slot))
    lines.append(f"  int32_t code = rm_verify_{name}({', '.join(args)});")
    return "\n".join([*lines, *slice_finish(name, params, frees, structs)])


def slice_finish(name: str, params: list[tuple[str, str]], frees: list[str],
                 structs: dict) -> list[str]:
    """Copy borrowed outputs before releasing their input storage."""
    lines = []
    if name.startswith("parse_expect"):
        lines += [
            "  mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);",
            '  add_number(result, "kind", mxINT32_CLASS, &out.kind, sizeof(out.kind));',
            '  mxAddField(result, "name");',
            '  mxSetField(result, 0, "name", byte_column(out.name.data, out.name.len));',
            '  add_number(result, "line", mxUINT64_CLASS, &out.line, sizeof(out.line));',
        ]
        lines += [f"  {line}" for line in frees]
        return [*lines, "  checked(code, &detail);", "  return result;", "}"]
    lines += [f"  {line}" for line in frees]
    lines.append("  checked(code, &detail);")
    out = next(t.removesuffix(" *") for t, n in params if n == "out")
    lines += out_result(name, out, {n for _, n in params}, structs)
    return [*lines, "  return result;", "}"]


def slice_pointer(base: str, n: str, slot: int, structs: dict) -> tuple[list, list, str]:
    """Convert one text, numeric vector, or struct vector input."""
    lines, frees, args = [], [], []
    if base == "uint8_t":
        lines += [
            f"  mxArray *{n}_bytes = utf8(a[{slot}]);",
            f"  size_t {n}_len = mxGetNumberOfElements({n}_bytes);",
        ]
        args.append(f'({n}_len == 0 ? (const uint8_t *)"" : mxGetData({n}_bytes))')
        frees.append(f"mxDestroyArray({n}_bytes);")
    else:
        lines += [
            f"  size_t {n}_len = vector_length(a[{slot}]);",
            f"  {base} *{n} = mxCalloc({n}_len + 1, sizeof({base}));",
            f"  for (size_t i = 0; i < {n}_len; ++i) {{",
        ]
        if base in structs:
            extra = ", &cases_memory" if "Score" in base else ""
            if extra:
                lines.insert(0, "  void *cases_memory = NULL;")
                lines.insert(2, f'  if ({n}_len != 1) {{ invalid("Expected scalar score"); }}')
            lines.append(f"    {n}[i] = pack_{base}(a[{slot}], i{extra});")
        else:
            lines.append(f"    {n}[i] = ({base})number(a[{slot}], i);")
        lines.append("  }")
        args.append(n)
        if "Score" in base:
            frees.append("mxFree(cases_memory);")
        frees.append(f"mxFree({n});")
    return lines, frees, args[0]


def slice_result(out: str, names: set[str], structs: dict) -> list[str]:
    """Emit typed scalar fields or a byte column."""
    lines = []
    if "w" in names:
        lines += [
            "  mxArray *result = byte_column(bytes.data, bytes.len);",
            "  mxFree(bytes.data);",
        ]
    elif "buffer" in names:
        lines += ["  mxArray *result = byte_column(buffer, out);", "  mxFree(buffer);"]
    else:
        fields = structs.get(out, [(out, "out")])
        if out in structs:
            field_names = ", ".join(f'"{n}"' for _, n in fields)
            lines += [
                f"  const char *fields[] = {{{field_names}}};",
                f"  mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, fields);",
            ]
        for t, n in fields:
            value = f"out.{n}" if out in structs else "out"
            lines.extend((
                f"  mxArray *{n}_array = mxCreateNumericMatrix(1, 1, {TYPES[t]}, mxREAL);",
                f"  (({t} *)mxGetData({n}_array))[0] = {value};",
            ))
            if out in structs:
                lines.append(f'mxSetField(result, 0, "{n}", {n}_array);')
        if out not in structs:
            lines.append("  mxArray *result = out_array;")
    return lines


def struct_adapters(header: str) -> tuple[dict, list[str]]:
    """Render numeric result descriptions and input struct converters."""
    structs, code = {}, []
    for name, body in re.findall(r"typedef struct (\w+) \{(.*?)\}", header, re.DOTALL):
        fields = re.findall(r"^  (double|float|size_t|uint64_t|int32_t) (\w+);", body, re.MULTILINE)
        structs[name] = fields
        if not any(word in name for word in ("Tolerance", "Case", "Axis")):
            continue
        lines = [
            f"static {name} pack_{name}(const mxArray *a, size_t i) {{",
            f"  {name} value = {{0}};",
        ]
        for t, n in fields:
            read = (
                f'uint_field(a, i, "{n}")'
                if t in {"uint64_t", "size_t"}
                else (
                    f'integer(struct_number(a, i, "{n}"))'
                    if t == "int32_t"
                    else f'({t})struct_number(a, i, "{n}")'
                )
            )
            lines.append(f"  value.{n} = {read};")
        code.append("\n".join([*lines, "  return value;", "}"]))
    for suffix in ("", "_f32"):
        score, case, tier = (f"RmVerify{n}{suffix}" for n in ("Score", "Case", "Tolerance"))
        code.append(f"""static {score} pack_{score}(const mxArray *a, size_t i, void **owned) {{
  const mxArray *tiers = member(a, i, "tiers"), *cases = member(a, i, "cases");
  if (mxGetNumberOfElements(tiers) != 3) {{ invalid("Expected three tiers"); }}
  size_t len = vector_length(cases);
  {case} *values = mxCalloc(len + 1, sizeof({case}));
  *owned = values;
  for (size_t j = 0; j < len; ++j) {{ values[j] = pack_{case}(cases, j); }}
  {score} value = {{ {{ {{0}} }}, integer(struct_number(a, i, "axis")),
    struct_number(a, i, "lo"), struct_number(a, i, "hi"), values, len }};
  for (size_t j = 0; j < 3; ++j) {{ value.tiers[j] = pack_{tier}(tiers, j); }}
  return value;
}}""")
    return structs, code


def parameters(signature: str) -> list[tuple[str, str]]:
    """Split a C parameter list and normalize pointer spacing."""
    result = []
    for parameter in signature.split(","):
        match = re.fullmatch(r"(.+?)(\w+)", parameter.strip())
        if match is None:
            raise ValueError(parameter)
        t, n = match.groups()
        result.append((re.sub(r"\s*\*\s*", " *", t).strip(), n))
    return result


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Read declarations and render scalar, vector, text, and writer forms."""
    header = (ROOT / "capi/include/ricemath_verify.h").read_text()
    declarations = re.findall(r"^int32_t rm_verify_(\w+)\(([^;]+)\);", header, re.MULTILINE)
    structs, converters = struct_adapters(header)
    files, table, bound, skipped = {}, converters, [], []
    for name, signature in declarations:
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in dict(declarations):
            # The forms of this language come with its own task.
            skipped.append(name)
            continue
        if name.endswith("_f32") or name in {"parse_f32", "error_kind"}:
            continue
        params = parameters(signature)
        # Caller-owned table batch outputs are exposed through C and Python.
        if name.endswith("_batch"):
            skipped.append(name)
            continue
        reduction = name in {"x_bin", "error_bin"} or any(
            n == "len" or n.endswith("_len") or n == "ctx" for _, n in params)
        # Borrowed text lists need a dedicated array-of-slices adapter.
        if name == "list" or (
            not reduction and not scalar_signature(params)
        ):
            skipped.append(name)
            continue
        inputs = [
            (t, n)
            for t, n in params
            if n not in {"out", "detail", "len", "capacity", "buffer", "ctx", "w"}
            and not (n == "present" and "*" in t)
            and not n.endswith("_len")
        ]
        narrow = "write_repr_f32" if name == "write_repr_f64" else name + "_f32"
        narrow = name if name == "parse_f64" else narrow
        for export in (name,) if narrow == name else (name, narrow):
            typed = dict(declarations)[export]
            table.append(
                (slice_adapter if reduction else adapter)(
                    export,
                    parameters(typed),
                    *([structs] if reduction else []),
                )
            )
        shape = -1 if reduction else next(i for i, (t, _) in enumerate(inputs) if "*" not in t)
        table.append(
            f'ENTRY("{name}", {len(inputs)}, {shape}, call_{name}, '
            f"call_{narrow}),"
        )
        bound.append(name)
        arguments = ", ".join(n for _, n in inputs)
        match = re.search(r"/\* ([^\n]*) \*/\nint32_t rm_verify_" + name + r"\(", header)
        if match is None:
            raise ValueError(name)
        doc = match[1]
        files[f"+ricemath/+verify/{name}.m"] = (
            f"function [result, err] = {name}(varargin)\n    % {name.upper()} {doc}\n"
            f"    % Usage: result = ricemath.verify.{name}({arguments})\n" +
            ("    % Inputs: real vectors, text rows, or C structs; lengths are inferred.\n"
             if reduction else
             "    % Inputs: real arrays in C argument order; singleton dimensions broadcast.\n") +
            f"    % Input units: {arguments} follow the C header description above.\n"
            "    % Output: typed numeric result or C struct; text is a uint8 column.\n"
            "    % Errors: ricemath:verify:<kind> contains the C error detail text.\n"
            "    % Two outputs: [result, err] returns the C status and detail in err"
            " instead of throwing.\n"
            f"    % {COPY}\n\n    err = [];\n    if nargout > 1\n"
            f"        [result, err] = ricemath_verify_call('{name}', varargin{{:}});\n"
            f"    else\n"
            f"        result = ricemath_verify_call('{name}', varargin{{:}});\n"
            "    end\nend\n"
        )
    parsed = [("const uint8_t *", "text"), ("size_t", "len"),
              ("float *", "out"), ("RmVerifyErrorDetail *", "detail")]
    table.extend((
        slice_adapter("parse_f32", parsed, structs),
        'ENTRY("parse_f32", 1, -1, call_parse_f32, call_parse_f32),',
    ))
    files["+ricemath/+verify/parse_f32.m"] = files["+ricemath/+verify/parse_f64.m"].replace(
        "parse_f64", "parse_f32"
    )
    bound.append("parse_f32")
    for name in ("version", "error_kind", "error_kind_name"):
        bound.append(name)
        files[f"+ricemath/+verify/{name}.m"] = (
            f"function result = {name}(varargin)\n    % {name.upper()} C library {name} helper.\n"
            "    % Usage: result = ricemath.verify." + name + "(code) (version takes no input).\n"
            "    % Input/output: dimensionless int32 code or library-owned text copied to char.\n"
            f"    % Errors: ricemath:verify:invalid_input for invalid arguments.\n    % {COPY}\n\n"
            f"    result = ricemath_verify_call('{name}', varargin{{:}});\nend\n"
        )
    functions = [s for s in table if not s.startswith("ENTRY")]
    entries = [s for s in table if s.startswith("ENTRY")]
    files["ricemath_verify_mex_table.h"] = re.sub(
        r"\(double\)(?=(?:struct_)?number)", "", "\n".join(
            ["/* Generated; do not edit. */", *functions, "static const Entry entries[] = {",
             *entries, "};", "static const char *names[] = {" +
             ", ".join(f'"{n}"' for n in bound) + "};", ""]))
    files["miss_hit.cfg"] = "enable: false\n"
    return files, bound, skipped


def main() -> int:
    """Write generated files or compare their complete set without changing them."""
    files, bound, skipped = generate()
    if sys.argv[1:] in (["--list"], ["--list-skipped"]):
        for name in skipped if sys.argv[1] == "--list-skipped" else bound:
            print(name)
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
