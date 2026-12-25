"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
No option: write matlab/generated/. --check: regenerate in memory, fail with a diff.
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_sections.h"
UHEADER = ROOT / "capi/include/ricemath_sections_uncertain.h"
OUT = ROOT / "matlab/generated"
WRAPPERS = "+ricemath/+sections"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
FUNC = re.compile(r"^int32_t rm_sections_(\w+)\((.*)\);$", re.MULTILINE)
STRUCT = re.compile(r"(?:typedef )?struct rm_sections_(\w+) \{([^}]*)\}")
SLICE_TYPES = ("const double *", "const rm_sections_part *")
OUT_KINDS = ("section", "moments", "principal", "plastic")
ANGLES = ("angle", "half_angle")
FOURTH = ("ixx", "iyy", "ixy")

Inputs = list[tuple[str, str]]


def parse_fields(text: str) -> dict[str, list[str]]:
    """Field names of the result structs, in C order."""
    fields: dict[str, list[str]] = {}
    for name, body in STRUCT.findall(text):
        if name in OUT_KINDS:
            names: list[str] = []
            for decl in (d.strip() for d in body.split(";")):
                if decl:
                    names += [
                        n.strip() for n in decl.replace("double ", "", 1).split(",")
                    ]
            fields[name] = names
    return fields


def classify(args: str) -> tuple[Inputs, str | None]:
    """Split C arguments into MATLAB inputs and the result kind (None: not bound)."""
    raw = [a.strip() for a in args.split(",")]
    inputs = [(p.rsplit(" ", 1)[0].strip(), p.rsplit(" ", 1)[1]) for p in raw[:-2]]
    inputs = [(t + " *", n[1:]) if n.startswith("*") else (t, n) for t, n in inputs]
    inputs = [(t, n) for t, n in inputs if t != "size_t"]
    kind = None
    for key in OUT_KINDS:
        if f"rm_sections_{key} *" in raw[-2]:
            kind = key
    if raw[-2].startswith("double *"):
        kind = "scalar"
    simple = all(t in ("double", "uint32_t", *SLICE_TYPES) for t, _ in inputs)
    return inputs, (kind if simple else None)


def parse() -> tuple[dict[str, tuple[Inputs, str]], list[str], dict[str, list[str]]]:
    """Bound functions, skipped functions and result fields."""
    text = HEADER.read_text()
    bound: dict[str, tuple[Inputs, str]] = {}
    skipped: list[str] = []
    for name, args in FUNC.findall(text):
        if name.endswith("_f32") or name.startswith("error_"):
            continue
        inputs, kind = classify(args)
        if kind is None:
            skipped.append(name)
        else:
            bound[name] = (inputs, kind)
    return bound, skipped, parse_fields(text)


def unit_of(arg: str) -> str:
    """Return the unit text of an input, from its name."""
    if arg == "parts":
        return "packed parts (see below)"
    if arg == "sides":
        return "count"
    if arg in ANGLES:
        return "radians"
    if arg in FOURTH:
        return "length^4"
    return "length^2" if arg in ("area", "enclosed_area") else "length"


def adapter(
    name: str, suffix: str, entry: tuple[Inputs, str], fields: dict[str, list[str]]
) -> str:
    """One C adapter: array of inputs in, array of results out."""
    inputs, kind = entry
    ctype = "float" if suffix else "double"
    args = ", ".join(
        "parts, count"
        if t == "const rm_sections_part *"
        else "slice, count"
        if t == "const double *"
        else f"(uint32_t)in[{i}]"
        if t == "uint32_t"
        else f"in[{i}]"
        for i, (t, _) in enumerate(inputs)
    )
    head = f"static int32_t rm_call_{name}{suffix}(const {ctype} *in, const {ctype} *slice,\n"
    head += f"    size_t count, {ctype} *res,\n"
    head += "    rm_sections_error_detail *detail)\n{\n"
    if not any(t in SLICE_TYPES for t, _ in inputs):
        head += "    (void)slice;\n    (void)count;\n"
    elif len(inputs) == 1:
        head += "    (void)in;\n"
    composite = any(t == "const rm_sections_part *" for t, _ in inputs)
    if composite:
        head += f"    rm_sections_part{suffix} empty = {{0}};\n"
        head += f"    rm_sections_part{suffix} *parts = &empty;\n"
        head += "    if (count != 0) {\n"
        head += "        parts = mxCalloc(count, sizeof *parts);\n    }\n"
        head += "    for (size_t k = 0; k < count; k++) {\n"
        head += "        parts[k].shape = (uint32_t)slice[11 * k];\n"
        head += "        for (size_t j = 0; j < 6; j++) {\n"
        head += "            parts[k].params[j] = slice[11 * k + 1 + j];\n        }\n"
        for j, field in enumerate(("dx", "dy", "angle", "weight"), 7):
            head += f"        parts[k].{field} = slice[11 * k + {j}];\n"
        head += "    }\n"
    if kind == "scalar":
        return (
            head + f"    return rm_sections_{name}{suffix}({args}, res, detail);\n}}\n"
        )
    tag = "struct " if kind == "principal" else ""
    body = f"    {tag}rm_sections_{kind}{suffix} tmp;\n"
    body += f"    int32_t status = rm_sections_{name}{suffix}({args}, &tmp, detail);\n"
    if composite:
        body += "    if (count != 0) { mxFree(parts); }\n"
    body += "    if (status == 0) {\n"
    body += "".join(
        f"        res[{i}] = tmp.{f};\n" for i, f in enumerate(fields[kind])
    )
    return head + body + "    }\n    return status;\n}\n"


UFUNC = re.compile(r"^int32_t rm_sections_(\w+)_u\(([^;]*)\);$", re.MULTILINE)


def uncertain_table() -> str:
    """C table of the uncertain (propagate) exports: name, input count, output names."""
    out = 'static const char *rm_uout_j[] = {"j"};\n'
    out += 'static const char *rm_uout_moments[] = {"ixx", "iyy", "ixy"};\n'
    out += 'static const char *rm_uout_principal[] = {"i1", "i2", "theta"};\n'
    rows = ""
    for name, args in UFUNC.findall(UHEADER.read_text()):
        if name.endswith("_f32"):
            continue
        n_in = args.count("rm_measured ")
        moments = "rm_sections_moments_u" in args
        if name == "principal":
            outs, n_out = "rm_uout_principal", 3
        else:
            outs = "rm_uout_moments" if moments else "rm_uout_j"
            n_out = 3 if moments else 1
        rows += (
            f'    {{"{name}", {n_in}, {n_out}, {outs}, '
            f"rm_sections_{name}_propagate}},\n"
        )
    return out + "static const rm_uentry rm_utable[] = {\n" + rows + "};\n"


def c_table(bound: dict[str, tuple[Inputs, str]], fields: dict[str, list[str]]) -> str:
    """Return the generated C header: adapters and the function table."""
    out = "/* Generated by tools/matlab/gen_mex.py. Do not edit. */\n"
    for kind, names in fields.items():
        items = ", ".join(f'"{n}"' for n in names)
        out += f"static const char *rm_fields_{kind}[] = {{{items}}};\n"
    for suffix in ("", "_f32"):
        for name, entry in bound.items():
            out += adapter(name, suffix, entry, fields)
    out += "static const rm_entry rm_table[] = {\n"
    for name, (inputs, kind) in bound.items():
        mask = sum(1 << i for i, (t, _) in enumerate(inputs) if t == "uint32_t")
        nout = 1 if kind == "scalar" else len(fields[kind])
        flds = "NULL" if kind == "scalar" else f"rm_fields_{kind}"
        slice_index = next(
            (i for i, (t, _) in enumerate(inputs) if t in SLICE_TYPES), -1
        )
        stride = 11 if name == "composite" else 2
        out += f'    {{"{name}", {len(inputs)}, {mask}, {nout}, {slice_index}, {stride}, {flds},\n'
        out += f"     rm_call_{name}, rm_call_{name}_f32}},\n"
    return out + "};\n" + uncertain_table()


def wrapper(name: str, entry: tuple[Inputs, str], fields: dict[str, list[str]]) -> str:
    """Return the MATLAB wrapper file of one function."""
    inputs, kind = entry
    sliced = any(t in SLICE_TYPES for t, _ in inputs)
    args = ", ".join(a for _, a in inputs)
    call = "".join(f", {a}" for _, a in inputs)
    lines = [
        f"function [out, err] = {name}({args})",
        f"% {name.upper()} Result of the C function rm_sections_{name}.",
        "%",
        f"%   out = ricemath.sections.{name}({args})",
        "%",
        "% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):",
    ]
    lines += [f"%   {a}  {unit_of(a)}" for _, a in inputs]
    if sliced:
        lines[5] = (
            "% Inputs: real vectors of interleaved pairs; other arguments are scalars."
        )
        lines += [
            "% Slice pairs: xy = [x1 y1 x2 y2 ...], segments = [length1 thickness1 ...].",
            "% Row and column vectors are accepted, including empty vectors.",
            "% Any single input selects single precision. Output fields are scalars.",
        ]
    if name == "composite":
        lines[5] = "% Input: a real row or column vector of packed parts."
        lines = [line for line in lines if not line.startswith("% Slice pairs:")]
        lines += [
            "% Each part: [shape params(1:6) dx dy angle weight] (11 values).",
            "% Shape codes and parameter order follow capi/include/ricemath_sections.h.",
            "% Unused parameters are zero; angles are radians, weight is dimensionless.",
        ]
    if kind == "scalar":
        lines.append("% Output: out, the result, same shape as the inputs.")
    else:
        lines.append(
            "% Output: struct out with the fields of the C result, each the input shape:"
        )
        lines.append("%   " + ", ".join(fields[kind]))
    if sliced:
        lines = [
            line.replace("same shape as the inputs", "scalar").replace(
                "each the input shape", "each a scalar"
            )
            for line in lines
        ]
    lines += [
        "% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,",
        "% [out, err] returns [] and error details on a C error; err is [] on success.",
        "%",
        f"% {COPYRIGHT}",
        "",
        f"  [out, err] = ricemath_sections_call('{name}', nargout{call});",
        "end",
        "",
    ]
    return "\n".join(lines)


VERSION_M = f"""function out = version()
% VERSION Version text of the C library (rm_sections_version).
%
%   out = ricemath.sections.version()
%
% Output: out, the version text, equal to the package version of Cargo.toml.
%
% {COPYRIGHT}

  out = ricemath_sections_call('version', nargout);
end
"""


def build() -> tuple[dict[str, str], dict[str, tuple[Inputs, str]], list[str]]:
    """All generated files as text, keyed by their path under matlab/generated."""
    bound, skipped, fields = parse()
    files = {
        "ricemath_sections_mex_table.h": c_table(bound, fields),
        "miss_hit.cfg": "enable: false\n",
        f"{WRAPPERS}/version.m": VERSION_M,
    }
    for name, entry in bound.items():
        files[f"{WRAPPERS}/{name}.m"] = wrapper(name, entry, fields)
    return files, bound, skipped


def check(files: dict[str, str]) -> int:
    """Print a diff for each changed, missing or stale file; return 1 if any."""
    bad = 0
    for rel, text in files.items():
        path = OUT / rel
        old = path.read_text() if path.exists() else ""
        if old != text:
            bad = 1
            sys.stdout.writelines(
                difflib.unified_diff(
                    old.splitlines(keepends=True),
                    text.splitlines(keepends=True),
                    f"a/{rel}",
                    f"b/{rel}",
                ),
            )
    for path in sorted((OUT / WRAPPERS).glob("*.m")):
        if f"{WRAPPERS}/{path.name}" not in files:
            bad = 1
            sys.stdout.write(f"stale file: {path.relative_to(ROOT)}\n")
    return bad


def main(argv: list[str]) -> int:
    """Command line entry."""
    files, bound, skipped = build()
    if "--list" in argv:
        sys.stdout.write("".join(f"{n}\n" for n in bound))
    elif "--list-skipped" in argv:
        sys.stdout.write("".join(f"{n}\n" for n in skipped))
    elif "--check" in argv:
        return check(files)
    else:
        for rel, text in files.items():
            path = OUT / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
