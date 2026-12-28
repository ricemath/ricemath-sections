"""Write the Kotlin wrapper files and the function table of the Kotlin page.

The wrapper is a thin layer over the Java classes. This tool reads the Java source of
the class Sections and writes Kotlin source files. It also writes the function table
and the function sections of kotlin/README.md between two marker comments.

Use: python3 -I tools/gen_kotlin.py          write the files
     python3 -I tools/gen_kotlin.py --check  fail when a file differs
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/sections/Sections.java"
FUNCS = ROOT / "docs/pages/functions.md"
PAGE = ROOT / "kotlin/README.md"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/sections/kotlin"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PLAIN = "**In plain words:**"
SCALARS = {"double": "Double", "float": "Float", "int": "Int", "long": "Long", "String": "String"}
ARRAYS = {
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "long[]": "LongArray",
    "double[][]": "Array<DoubleArray>",
}
PLAIN_OWN = {
    "errorKind": "Turns the code of an error into its kind.",
    "errorKindName": "Gives the name of the kind of an error code.",
    "statusName": "Gives the name of a status code.",
    "version": "Gives the version of the native library.",
}
PART_INPUTS = (
    "`shape`: shape number, `params`: lengths, `dx`, `dy`: lengths, "
    "`angle`: radians, `weight`: number"
)
FLAGS = re.MULTILINE


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str
    body: str


def norm(name: str) -> str:
    """Return a name in lower case, with only letters and digits."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def alternatives(name: str) -> set[str]:
    """Return the normalized spellings of a function name of functions.md."""
    owner, _, method = name.rpartition("::")
    if not owner:
        return {norm(method)}
    alts = {norm(owner + method), norm(method + owner), norm("new" + owner + method)}
    if method == "new":
        alts |= {norm(owner), norm("new" + owner)}
    return alts


def kotlin_type(java: str, *, nullable: bool = False) -> str:
    """Map a Java type name to a Kotlin type name."""
    java = java.strip()
    if java in SCALARS:
        return SCALARS[java]
    if java in ARRAYS:
        text = ARRAYS[java]
        return text + "?" if nullable and java == "double[][]" else text
    if java.endswith("[]"):
        return f"Array<{kotlin_type(java[:-2])}>"
    return "ErrorKind" if java == "SectionsException.Kind" else java


def parse_params(text: str) -> list[tuple[str, str]]:
    """Split the parameter list of a Java method into (type, name) pairs."""
    pairs = []
    for item in [p.strip() for p in text.split(",") if p.strip()]:
        kind, _, name = item.rpartition(" ")
        pairs.append((kind.strip(), name))
    return pairs


def parse_methods(text: str) -> list[Method]:
    """Read the public static methods, with their doc comments."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*"
        r"\{(?:([^\n]*\})(?=\n)|(.*?)\n    \})",
        re.DOTALL,
    )
    out = []
    for doc, ret, name, params, one, body in pattern.findall(text):
        out.append(Method(name, ret, parse_params(params), doc, one or body))
    return out


def parse_constants(text: str) -> list[tuple[str, str, str]]:
    """Read the public int constants as (doc, name, value)."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*public static final int (\w+) = (\d+);", re.DOTALL
    )
    return [(d, n, v) for d, n, v in pattern.findall(text)]


def parse_records(text: str) -> list[tuple[str, str, str]]:
    """Read the nested records as (doc, name, component names)."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*public record (\w+)\(([^)]*)\)", re.DOTALL
    )
    out = []
    for doc, name, comps in pattern.findall(text):
        names = [c.strip().split(" ")[-1] for c in comps.split(",")]
        out.append((doc, name, ", ".join(names)))
    return out


def clean_doc(raw: str, *, keep_params: bool = True) -> list[str]:
    """Turn a Javadoc body into KDoc lines."""
    lines = []
    for line in raw.strip().splitlines():
        text = re.sub(r"^\s*\*? ?", "", line).rstrip()
        text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
        text = re.sub(r"\{@link #?([^}]*)\}", r"[\1]", text)
        if not keep_params and text.startswith("@param"):
            continue
        lines.append(text)
    return lines


def kdoc(lines: list[str], indent: str) -> str:
    """Format KDoc lines as a comment."""
    body = "".join(f"{indent} * {x}\n".replace(" * \n", " *\n") for x in lines)
    return f"{indent}/**\n{body}{indent} */\n"


def c_names(method: Method) -> list[str]:
    """Return the C function names that a method calls."""
    names = re.findall(r"\{@code (rm_sections_\w+)\}", method.doc)
    literals = re.findall(r'Native\.(?:string|integer)\("(\w+)"', method.body)
    names += [f"rm_sections_{n}" for n in literals]
    return list(dict.fromkeys(names))


def form_of(method: Method) -> str:
    """Name the form of a method: Double, Float, Measured or Propagate."""
    kinds = " ".join(t for t, _ in method.params)
    if method.name.endswith("Propagate"):
        return "Propagate"
    if "Measured" in kinds:
        return "Measured"
    if re.search(r"float|F32", kinds) or method.ret.endswith("F32"):
        return "Float"
    return "Double"


def emit_function(method: Method) -> str:
    """Write the Kotlin source of one wrapper function."""
    lines = clean_doc(method.doc)
    names = c_names(method)
    if names:
        lines = [*lines, "", "C functions: " + ", ".join(f"`{n}`" for n in names)]
    args = []
    for kind, name in method.params:
        text = f"{name}: {kotlin_type(kind, nullable=True)}"
        args.append(text + (" = null" if kind == "double[][]" else ""))
    call = ", ".join(n for _, n in method.params)
    head = f"    fun {method.name}({', '.join(args)}): {kotlin_type(method.ret)} ="
    code = f"    @JvmStatic\n{head} J.{method.name}({call})\n"
    return kdoc(lines, "    ") + code + "\n"


def emit_types(records: list[tuple[str, str, str]]) -> str:
    """Write Types.kt: the type aliases of the results."""
    out = [HEADER, "package com.ricemath.sections.kotlin\n\n"]
    out.append("import com.ricemath.sections.Sections as J\n\n")
    for doc, name, comps in records:
        lines = [*clean_doc(doc, keep_params=False), "", f"Fields: {comps}."]
        out.append(kdoc(lines, "") + f"typealias {name} = J.{name}\n\n")
    pkg = "com.ricemath.sections."
    extra = [
        ("Measured", "Measured", "A measured number: a value and its standard deviation."),
        ("UncertainResult", "UncertainResult", "One output of an uncertain call."),
        ("UncertainMoments", "UncertainMoments", "Uncertain moments."),
        ("SectionsException", "SectionsException", "The error of a calculation."),
        ("ErrorKind", "SectionsException.Kind", "The kind of an error."),
    ]
    for name, target, doc in extra:
        out.append(f"/** {doc} */\ntypealias {name} = {pkg}{target}\n\n")
    return "".join(out)


def emit_sections(methods: list[Method], consts: list[tuple[str, str, str]]) -> str:
    """Write Sections.kt: the object with one function for each Java method."""
    out = [HEADER, "package com.ricemath.sections.kotlin\n\n"]
    out.append("import com.ricemath.sections.Sections as J\n\n")
    out.append("/** The calls of ricemath-sections. Each call goes to the Java class. */\n")
    out.append("object Sections {\n")
    for doc, name, value in consts:
        out.append(kdoc(clean_doc(doc), "    ") + f"    const val {name}: Int = {value}\n\n")
    out.extend(emit_function(method) for method in methods)
    out.append(PART_HELPERS)
    out.append("}\n")
    return "".join(out)


PART_HELPERS = """    /** Make a composite part with default values.
     * @param shape shape identifier, one of the `SHAPE_` constants
     * @param params up to six dimensions
     * @param dx horizontal translation, default 0
     * @param dy vertical translation, default 0
     * @param angle rotation in radians, default 0
     * @param weight signed area multiplier, default 1
     */
    @JvmStatic
    fun part(
        shape: Int,
        params: DoubleArray,
        dx: Double = 0.0,
        dy: Double = 0.0,
        angle: Double = 0.0,
        weight: Double = 1.0,
    ): Part = Part(shape, params, dx, dy, angle, weight)

    /** Make a float composite part with default values.
     * @param shape shape identifier, one of the `SHAPE_` constants
     * @param params up to six dimensions
     * @param dx horizontal translation, default 0
     * @param dy vertical translation, default 0
     * @param angle rotation in radians, default 0
     * @param weight signed area multiplier, default 1
     */
    @JvmStatic
    fun partF32(
        shape: Int,
        params: FloatArray,
        dx: Float = 0.0f,
        dy: Float = 0.0f,
        angle: Float = 0.0f,
        weight: Float = 1.0f,
    ): PartF32 = PartF32(shape, params, dx, dy, angle, weight)
"""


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
    """Tell whether a functions.md section allows Kotlin."""
    match = re.search(r"\*\*Availability:\*\* ([^\n]+)", body)
    return match is None or "Kotlin" in match[1]


def build_page(methods: list[Method]) -> str:
    """Write the text between the markers of the page."""
    md = md_sections(FUNCS.read_text(encoding="utf-8"))
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(re.sub(r"Propagate$", "", method.name), []).append(method)
    rows = ["| Function | Inputs, with units | Result, with unit | Forms |", "|---|---|---|---|"]
    details = []
    used: set[str] = set()
    for name, items in groups.items():
        base = items[0]
        found = next((b for t, b in md if norm(name) in alternatives(t)), None)
        if found is not None:
            used |= {t for t, b in md if b is found}
        plain, units, result = md_info(found) if found else (PLAIN_OWN.get(name, ""), {}, "")
        ins = ", ".join(f"`{n}`: {units.get(norm(n), 'number')}" for _, n in base.params) or "none"
        forms = ", ".join(dict.fromkeys(form_of(m) for m in items))
        out = result or kotlin_type(base.ret)
        rows.append(f"| `{name}` | {ins} | {out} | {forms} |")
        details.append(f"### {name}\n\n{PLAIN} {plain}\n")
    for name, kind in (("part", "Double"), ("partF32", "Float")):
        rows.append(f"| `{name}` | {PART_INPUTS} | `{kind}` part of a composite | {kind} |")
        details.append(f"### {name}\n\n{PLAIN} Makes one part of a composite section.\n")
    omitted = [
        t for t, b in md if t not in used and available(b) and not t.startswith("Shape::")
    ] + ["Shape::section"]
    tail = "Not in this language: " + ", ".join(omitted) + "\n"
    return "\n".join(rows) + "\n\n" + "\n".join(details) + "\n" + tail


def build_all() -> dict[Path, str]:
    """Return the text of every generated file."""
    text = JAVA.read_text(encoding="utf-8")
    methods = parse_methods(text)
    files = {
        OUT / "Types.kt": emit_types(parse_records(text)),
        OUT / "Sections.kt": emit_sections(methods, parse_constants(text)),
    }
    page = PAGE.read_text(encoding="utf-8")
    start, stop = page.index(BEGIN) + len(BEGIN), page.index(END)
    files[PAGE] = page[:start] + "\n\n" + build_page(methods) + "\n" + page[stop:]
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
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs from the generator output")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
