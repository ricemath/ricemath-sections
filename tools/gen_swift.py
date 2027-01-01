"""Write the Swift wrapper files and the function table of the Swift page.

This tool reads the two C headers of the C library. It writes the Swift source files in
swift/Sources/RiceMathSections/, the replay table of the tests, and the function table
and the function sections of swift/README.md between two marker comments.

Use: python3 -I tools/gen_swift.py          write the files
     python3 -I tools/gen_swift.py --check  fail when a file differs
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_pages import alternatives, norm
from gen_kotlin import md_info, md_sections

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [
    ROOT / "capi/include/ricemath_sections.h",
    ROOT / "capi/include/ricemath_sections_uncertain.h",
]
FUNCS = ROOT / "docs/pages/functions.md"
PAGE = ROOT / "swift/README.md"
OUT = ROOT / "swift/Sources/RiceMathSections"
REPLAY = ROOT / "swift/tests/RiceMathSectionsTests/GeneratedReplay.swift"
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
HEADER = (
    "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
    "// Change the headers or the tool, then run the tool again.\n\n"
)
PLAIN = "**In plain words:**"
UTILITY = {
    "error_kind",
    "error_kind_name",
    "status_name",
    "version",
    "note_text",
}
HAND_STRUCTS = {
    "rm_ratio",
    "rm_sections_error_detail",
    "rm_sections_part",
    "rm_sections_part_f32",
    "rm_measured",
    "rm_measured_out",
    "rm_measured_f32",
    "rm_measured_out_f32",
}
SCALARS = {"double": "Double", "float": "Float", "uint32_t": "UInt32", "size_t": "Int"}
MEASURED = {"rm_measured": "Measured", "rm_measured_f32": "MeasuredF32"}
MEASURED_OUT = {"rm_measured_out": "MeasuredOut", "rm_measured_out_f32": "MeasuredOutF32"}
GROUPS = {"xy": 2, "segments": 2, "nodes": 2, "triangles": 3}
PLAIN_OWN = {
    "version": "Gives the version of the C library.",
    "errorKind": "Turns the code of an error into its kind.",
    "errorKindName": "Gives the name of the kind of an error code.",
    "statusName": "Gives the name of a status code.",
    "noteText": "Gives the text of the note of an uncertain result.",
}
OWN_ROWS = [
    ("version", "none", "text"),
    ("errorKind", "`code`: error code", "`ErrorKind`"),
    ("errorKindName", "`code`: error code", "text"),
    ("statusName", "`status`: status code", "text"),
    ("noteText", "`note`: note of a result", "text"),
]
FROM_C = {"double": "Double", "float": "Float"}


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str


@dataclass
class Func:
    """One C function of the headers."""

    cname: str
    params: list[Param]

    @property
    def short(self) -> str:
        """Return the name without the prefix."""
        return self.cname.removeprefix("rm_sections_")

    @property
    def f32(self) -> bool:
        """Tell whether this is a float form."""
        return "_f32" in self.short

    @property
    def form(self) -> str:
        """Name the form: plain, measured or propagate."""
        if self.short.endswith("_propagate"):
            return "propagate"
        return "measured" if self.short.endswith("_u") else "plain"

    @property
    def base(self) -> str:
        """Return the name of the calculation, with no form ending."""
        return re.sub(r"(_propagate|_u)$", "", self.short).replace("_f32", "")

    @property
    def swift(self) -> str:
        """Return the Swift name of the function."""
        return camel(self.base) + ("Propagate" if self.form == "propagate" else "")


def camel(text: str) -> str:
    """Turn a snake_case name into lowerCamelCase."""
    first, *rest = text.split("_")
    return first + "".join(x[:1].upper() + x[1:] for x in rest)


def pascal(text: str) -> str:
    """Turn a snake_case name into UpperCamelCase."""
    return "".join(x[:1].upper() + x[1:] for x in text.split("_"))


def strip_comments(text: str) -> str:
    """Remove the C comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def parse_params(text: str) -> list[Param]:
    """Split the parameter list of a C function."""
    out = []
    for item in [p.strip() for p in text.split(",")]:
        if item in ("", "void"):
            continue
        match = re.match(r"^(.*?)(\w+)$", item)
        if match:
            out.append(Param(match[1].strip(), match[2]))
    return out


def parse_funcs(text: str) -> list[Func]:
    """Read the function declarations of the headers."""
    found = re.findall(r"(?:int32_t|const char \*)\s*(rm_sections_\w+)\(([^)]*)\);", text)
    # The number forms of this language come with their own task.
    names = {name for name, _ in found}
    return [
        Func(name, parse_params(args)) for name, args in found
        if not (name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in names)
    ]


@dataclass
class CStruct:
    """One struct type of the headers."""

    cname: str
    fields: list[tuple[str, str]]

    @property
    def swift(self) -> str:
        """Return the Swift name of the struct."""
        return pascal(self.cname.removeprefix("rm_sections_"))


def parse_structs(text: str) -> list[CStruct]:
    """Read the struct types: typedef names, or tags with no typedef."""
    out = []
    pattern = r"(?:typedef )?struct (\w+)? ?\{([^}]*)\}\s*(\w+)?;"
    for tag, body, alias in re.findall(pattern, text):
        name = alias or tag
        fields = []
        for line in [x.strip() for x in body.split(";") if x.strip()]:
            kind, _, names = line.partition(" ")
            fields += [(kind, n.strip()) for n in names.split(",") if "[" not in n]
        if name and name not in HAND_STRUCTS:
            out.append(CStruct(name, fields))
    return out


def field_type(kind: str) -> str:
    """Map the C type of a struct field to a Swift type."""
    return SCALARS.get(kind) or MEASURED_OUT.get(kind) or pascal(kind)


def emit_structs(structs: list[CStruct]) -> str:
    """Write Types.swift: the result structs."""
    out = [HEADER, "import CRiceMathSections\n\n"]
    for item in structs:
        out.extend((
            f"/// A result of the C type `{item.cname}`.\n",
            f"public struct {item.swift}: Sendable {{\n",
        ))
        out += [f"    public let {camel(n)}: {field_type(k)}\n" for k, n in item.fields]
        out.append(f"\n    init(_ c: {item.cname}) {{\n")
        out += [
            f"        {camel(n)} = {field_type(k)}(c.{n})\n"
            if k in MEASURED_OUT
            else f"        {camel(n)} = c.{n}\n"
            for k, n in item.fields
        ]
        out.append("    }\n")
        if all(k in FROM_C for k, _ in item.fields):
            values = ", ".join(f"Double({camel(n)})" for _, n in item.fields)
            out.extend((
                "\n    /// All the fields, as `Double`, in the order of the C struct.\n",
                f"    public var fields: [Double] {{ [{values}] }}\n",
            ))
        out.append("}\n\n")
    return "".join(out)


def out_info(func: Func) -> tuple[str, str, str]:
    """Return (Swift result type, declaration of out, return expression)."""
    out = next(p for p in func.params if p.name == "out")
    kind = re.sub(r"\s*\*$", "", out.ctype).replace("struct ", "").strip()
    if kind in ("double", "float"):
        swift = SCALARS[kind]
        if func.base == "fem_shear_centre":
            decl = f"var out = [{swift}](repeating: 0, count: 2)"
            return f"(x: {swift}, y: {swift})", decl, "(x: out[0], y: out[1])"
        return swift, f"var out: {swift} = 0", "out"
    if kind in MEASURED_OUT:
        return MEASURED_OUT[kind], f"var out = {kind}()", f"{MEASURED_OUT[kind]}(out)"
    swift = pascal(kind.removeprefix("rm_sections_"))
    return swift, f"var out = {kind}()", f"{swift}(out)"


def input_arrays(func: Func) -> list[tuple[Param, Param]]:
    """Return the (pointer, count) pairs of the input arrays."""
    ins = [p for p in func.params if p.name not in ("out", "detail")]
    return [(a, ins[i + 1]) for i, a in enumerate(ins) if "const" in a.ctype and "*" in a.ctype]


def elem_type(param: Param) -> str:
    """Return the Swift element type of an input array."""
    kind = param.ctype.replace("const", "").replace("*", "").strip()
    if kind.startswith("rm_sections_part"):
        return pascal(kind.removeprefix("rm_sections_"))
    return SCALARS[kind]


def emit_plain(func: Func) -> str:
    """Write the Swift source of a plain function."""
    ins = [p for p in func.params if p.name not in ("out", "detail")]
    arrays = {a.name: c for a, c in input_arrays(func)}
    counts = {c.name for c in arrays.values()}
    decl, pre, call = [], [], []
    for p in ins:
        name = camel(p.name)
        if p.name in counts:
            continue
        if p.name in arrays:
            kind = elem_type(p)
            decl.append(f"{name}: [{kind}]")
            group = GROUPS.get(p.name, 1)
            pre.append(f'let {name}Count = try groupCount({name}.count, {group}, "{p.name}")')
            if kind.startswith("Part"):
                pre.append(f"let {name}C = try {name}.map {{ try $0.cValue() }}")
                call += [f"{name}C", f"{name}Count"]
            else:
                call += [name, f"{name}Count"]
        else:
            decl.append(f"{name}: {SCALARS[p.ctype]}")
            call.append(name)
    swift, out_decl, ret = out_info(func)
    body = [*pre, out_decl, "var detail = rm_sections_error_detail()"]
    args = ", ".join([*call, "&out", "&detail"])
    body += [f"let code = {func.cname}({args})", "try check(code, detail)", f"return {ret}"]
    return emit_function(func, decl, swift, body)


def emit_function(func: Func, decl: list[str], swift: str, body: list[str]) -> str:
    """Write one public static function in an extension of Sections."""
    lines = [f"    /// Calls the C function `{func.cname}`.\n"]
    lines.append(f"    public static func {func.swift}({', '.join(decl)}) throws -> {swift} {{\n")
    lines += [f"        {x}\n" for x in body]
    lines.append("    }\n\n")
    return "".join(lines)


def emit_measured(func: Func) -> str:
    """Write the Swift source of a function with measured inputs."""
    ins = [p for p in func.params if p.name not in ("out", "detail")]
    decl = [f"{camel(p.name)}: {MEASURED[p.ctype]}" for p in ins]
    call = [f"{camel(p.name)}.c" for p in ins]
    swift, out_decl, ret = out_info(func)
    body = [out_decl, "var detail = rm_sections_error_detail()"]
    args = ", ".join([*call, "&out", "&detail"])
    body += [f"let code = {func.cname}({args})", "try check(code, detail)", f"return {ret}"]
    return emit_function(func, decl, swift, body)


def emit_propagate(func: Func, inputs: int, outputs: int) -> str:
    """Write the Swift source of a propagate function."""
    kind = "Float" if func.f32 else "Double"
    result = "PropagationF32" if func.f32 else "Propagation"
    decl = [f"value: [{kind}]", f"stdDev: [{kind}]", f"corr: [{kind}]? = nil"]
    zero = f"[{kind}](repeating: 0, count: "
    check_args = f'(value.count, stdDev.count, corr?.count), inputs: {inputs}, "{func.base}"'
    body = [
        f"try checkPropagate({check_args})",
        f"var outValue = {zero}{outputs})",
        f"var outStdDev = {zero}{outputs})",
        f"var outNote = [Int32](repeating: 0, count: {outputs})",
        f"var outGrad = {zero}{outputs * inputs})",
        "var detail = rm_sections_error_detail()",
        f"let code = {func.cname}(value, stdDev, corr, &outValue, &outStdDev,",
        "    &outNote, &outGrad, &detail)",
        "try check(code, detail)",
        f"return {result}(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)",
    ]
    return emit_function(func, decl, result, body)


def emit_functions(funcs: list[Func]) -> tuple[str, str]:
    """Write Functions.swift and Uncertain.swift."""
    plain = [HEADER, "import CRiceMathSections\n\nextension Sections {\n"]
    uncertain = [HEADER, "import CRiceMathSections\n\nextension Sections {\n"]
    sizes = {f.base: len([p for p in f.params if p.name not in ("out", "detail")])
             for f in funcs if f.form == "measured" and not f.f32}
    for
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 6309 bytes)
