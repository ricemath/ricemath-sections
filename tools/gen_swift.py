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
FLAGS = re.MULTILINE
UTILITY = {
    "error_kind",
    "error_kind_name",
    "status_name",
    "version",
    "note_text",
}
HAND_STRUCTS = {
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
        text = re.sub(r"(_propagate|_u)$", "", self.short)
        return text.replace("_f32", "")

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
    return [Func(name, parse_params(args)) for name, args in found]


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
        out.append(f"/// A result of the C type `{item.cname}`.\n")
        out.append(f"public struct {item.swift}: Sendable {{\n")
        out += [f"    public let {camel(n)}: {field_type(k)}\n" for k, n in item.fields]
        ctype = f"struct {item.cname}" if item.cname == "rm_sections_principal" else item.cname
        out.append(f"\n    init(_ c: {ctype}) {{\n")
        out += [
            f"        {camel(n)} = {field_type(k)}(c.{n})\n"
            if k in MEASURED_OUT
            else f"        {camel(n)} = c.{n}\n"
            for k, n in item.fields
        ]
        out.append("    }\n")
        if all(k in FROM_C for k, _ in item.fields):
            values = ", ".join(f"Double({camel(n)})" for _, n in item.fields)
            out.append("\n    /// All the fields, as `Double`, in the order of the C struct.\n")
            out.append(f"    public var fields: [Double] {{ [{values}] }}\n")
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
    for func in funcs:
        if func.short in UTILITY:
            continue
        if func.form == "plain":
            plain.append(emit_plain(func))
        elif func.form == "measured":
            uncertain.append(emit_measured(func))
        else:
            outputs = 3 if func.base in ("shift", "rotate", "principal") else 1
            uncertain.append(emit_propagate(func, sizes[func.base], outputs))
    return "".join([*plain, "}\n"]), "".join([*uncertain, "}\n"])


def replay_case(func: Func) -> str | None:
    """Write the replay case of a plain function, or None."""
    if func.form != "plain" or func.short in UTILITY or len(input_arrays(func)) > 1:
        return None
    ins = [p for p in func.params if p.name not in ("out", "detail")]
    counts = {c.name for _, c in input_arrays(func)}
    args, index = [], 0
    for p in ins:
        if p.name in counts:
            continue
        name = camel(p.name)
        if "*" in p.ctype:
            kind = elem_type(p)
            helper = {"Double": "Array(a[{i}...])", "Float": "a[{i}...].map { Float($0) }",
                      "Part": "partsOf(a)", "PartF32": "partsF32Of(a)"}[kind]
            args.append(f"{name}: " + helper.replace("{i}", str(index)))
        elif p.ctype == "uint32_t":
            args.append(f"{name}: u32(a[{index}])")
            index += 1
        else:
            text = f"a[{index}]" if p.ctype == "double" else f"Float(a[{index}])"
            args.append(f"{name}: {text}")
            index += 1
    swift, _, _ = out_info(func)
    call = f"try Sections.{func.swift}({', '.join(args)})"
    if swift == "Float":
        call = f"[Double({call})]"
    elif swift == "Double":
        call = f"[{call}]"
    else:
        call += ".fields"
    return f'    case ("{func.base}", {"true" if func.f32 else "false"}): return {call}\n'


def emit_replay(funcs: list[Func]) -> str:
    """Write GeneratedReplay.swift: one case for each plain function with replay data."""
    out = [HEADER, "@testable import RiceMathSections\n\n"]
    out.append("/// Call a plain function by its C name. Return nil for an unknown name.\n")
    out.append("func replayCall(_ item: String, f32: Bool, _ a: [Double]) throws -> [Double]? {\n")
    out.append("    switch (item, f32) {\n")
    out += [c for c in map(replay_case, funcs) if c]
    out.append("    default: return nil\n    }\n}\n\n")
    names = [f.base for f in funcs if replay_case(f) and not f.f32]
    out.append("/// The names that `replayCall` knows.\n")
    out.append("let replayNames: Set<String> = [\n")
    out += [f'    "{n}",\n' for n in names]
    out.append("]\n")
    return "".join(out)


def md_sections(text: str) -> list[tuple[str, str]]:
    """Return (title, body) of each ### section of functions.md."""
    parts = re.split(r"^### +(.*)$", text, flags=FLAGS)
    return [(parts[i].strip(), parts[i + 1]) for i in range(1, len(parts) - 1, 2)]


def first_sentence(text: str) -> str:
    """Return the first sentence of a text, at most 110 characters."""
    one = re.sub(r"\s+", " ", text).strip()
    return (one.split(". ")[0].rstrip(".")[:110]).replace("|", "/")


def md_info(body: str) -> tuple[str, dict[str, str], str]:
    """Read plain words, input units and result text from a functions.md body."""
    plain = ""
    if PLAIN in body:
        plain = body.split(PLAIN, 1)[1].split("\n\n", 1)[0].strip()
    units: dict[str, str] = {}
    block = body.split("**Inputs:**", 1)[1].split("\n\n", 1)[0] if "**Inputs:**" in body else ""
    for name, text in re.findall(r"- `(\w+)`: ([^\n]*)", block):
        unit = re.search(r";\s*([^.;]*)\.", text)
        units[norm(name)] = unit.group(1).strip() if unit else "number"
    result = ""
    if "**Result:**" in body:
        result = first_sentence(body.split("**Result:**", 1)[1].split("\n\n", 1)[0])
    return plain, units, result


def available(body: str) -> bool:
    """Tell whether a functions.md section allows Swift."""
    match = re.search(r"\*\*Availability:\*\* ([^\n]+)", body)
    return match is None or "Swift" in match[1]


def input_text(func: Func, units: dict[str, str]) -> str:
    """Write the input cell of a function row."""
    items = []
    for p in func.params:
        if p.name in ("out", "detail") or p.name.endswith("count"):
            continue
        items.append(f"`{camel(p.name)}`: {units.get(norm(camel(p.name)), 'number')}")
    return ", ".join(items) or "none"


def build_page(funcs: list[Func]) -> str:
    """Write the text between the markers of the page."""
    md = md_sections(FUNCS.read_text(encoding="utf-8"))
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        if func.short not in UTILITY:
            groups.setdefault(camel(func.base), []).append(func)
    rows = ["| Function | Inputs, with units | Result, with unit | Forms |", "|---|---|---|---|"]
    details = []
    used: set[str] = set()
    for name, items in groups.items():
        base = items[0]
        found = next((b for t, b in md if norm(name) in alternatives(t)), None)
        if found is not None:
            used |= {t for t, b in md if b is found}
        plain, units, result = md_info(found) if found else ("", {}, "")
        swift = out_info(base)[0]
        forms = ", ".join(dict.fromkeys(form_name(f) for f in items))
        rows.append(f"| `{name}` | {input_text(base, units)} | {result or swift} | {forms} |")
        details.append(f"### {name}\n\n{PLAIN} {plain}\n")
    for name, ins, res in OWN_ROWS:
        rows.append(f"| `{name}` | {ins} | {res} | Double |")
        details.append(f"### {name}\n\n{PLAIN} {PLAIN_OWN[name]}\n")
    omitted = [
        t for t, b in md if t not in used and available(b) and not t.startswith("Shape::")
    ] + ["Shape::section"]
    tail = "Not in this language: " + ", ".join(omitted) + "\n"
    return "\n".join(rows) + "\n\n" + "\n".join(details) + "\n" + tail


def form_name(func: Func) -> str:
    """Name the form of a function for the table."""
    if func.form == "propagate":
        return "Propagate (Double, Float)"
    if func.form == "measured":
        return "Measured (Double, Float)"
    return "Float" if func.f32 else "Double"


def build_all() -> dict[Path, str]:
    """Return the text of every generated file."""
    text = "\n".join(strip_comments(h.read_text(encoding="utf-8")) for h in HEADERS)
    funcs = parse_funcs(text)
    structs = parse_structs(text)
    plain, uncertain = emit_functions(funcs)
    files = {
        OUT / "Types.swift": emit_structs(structs),
        OUT / "Functions.swift": plain,
        OUT / "Uncertain.swift": uncertain,
        REPLAY: emit_replay(funcs),
    }
    page = PAGE.read_text(encoding="utf-8")
    start, stop = page.index(BEGIN) + len(BEGIN), page.index(END)
    files[PAGE] = page[:start] + "\n\n" + build_page(funcs) + "\n" + page[stop:]
    return files


def main(argv: list[str]) -> int:
    """Write the files, or check them with --check."""
    files = build_all()
    check = "--check" in argv
    bad = 0
    for path, text in files.items():
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old == text:
            continue
        if check:
            print(f"gen_swift: {path.relative_to(ROOT)} differs from the generator output")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
