"""Generate the PHP FFI package from the C headers.

Run: python3 -I tools/gen_php.py [--check]
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import NoReturn

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_pages import alternatives, norm, plain_of

START = "<!-- php-functions:start -->"
END = "<!-- php-functions:end -->"
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
WIDTHS = {"triangles": 3, "xy": 2, "segments": 2, "nodes": 2}
CELL = str.maketrans({"|": "/", "\n": " "})
PHP_CLASS = {
    "rm_sections_section": "Section",
    "rm_sections_section_f32": "SectionF32",
    "rm_sections_plastic": "Plastic",
    "rm_sections_plastic_f32": "PlasticF32",
    "rm_sections_moments": "Moments",
    "rm_sections_moments_f32": "MomentsF32",
    "struct rm_sections_principal": "Principal",
    "struct rm_sections_principal_f32": "PrincipalF32",
    "rm_sections_shear_areas": "ShearAreas",
    "rm_sections_shear_areas_f32": "ShearAreasF32",
}
MEASURED_FIELDS = {
    "rm_sections_moments_u": ("MomentsU", ("ixx", "iyy", "ixy")),
    "rm_sections_moments_u_f32": ("MomentsU", ("ixx", "iyy", "ixy")),
    "rm_sections_principal_uout": ("PrincipalU", ("i1", "i2", "theta")),
    "rm_sections_principal_uout_f32": ("PrincipalU", ("i1", "i2", "theta")),
}
FUNC_RE = re.compile(
    r"^(int32_t|const char \*)\s*(rm_sections_[A-Za-z0-9_]+)\((.*)\);$"
)
SHAPE_RE = re.compile(r"^#define\s+RM_SECTIONS_SHAPE_([A-Z0-9_]+)\s+(\d+)\s*$", re.MULTILINE)
SUFFIXES = ("_f32_propagate", "_propagate", "_f32_u", "_u", "_f32")


@dataclass(frozen=True)
class Arg:
    """One C parameter."""

    ctype: str
    name: str
    pointer: bool


@dataclass(frozen=True)
class CFunc:
    """One C function."""

    name: str
    short: str
    result: str
    args: tuple[Arg, ...]


def stop(text: str) -> NoReturn:
    """Stop the generator with text."""
    raise SystemExit(text)


def camel(text: str) -> str:
    """Return text with underscores turned into inner capitals."""
    parts = text.split("_")
    head = parts[0]
    tail = "".join(part[:1].upper() + part[1:] for part in parts[1:])
    return head + tail


def prepare(text: str) -> str:
    """Drop comments and preprocessor lines from a header."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", "", text)
    kept: list[str] = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("#") or stripped in {'extern "C" {', "}"}:
            continue
        kept.append(line)
    return "\n".join(kept)


def split_statements(text: str) -> list[str]:
    """Split C text on semicolons that are outside braces."""
    out: list[str] = []
    depth = 0
    start = 0
    for index, char in enumerate(text):
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
        elif char == ";" and depth == 0:
            piece = " ".join(text[start : index + 1].split())
            if piece and piece != ";":
                out.append(piece)
            start = index + 1
    return out


def type_key(statement: str) -> str | None:
    """Return a dedupe key for a typedef or a struct, or None."""
    if statement.startswith("typedef "):
        match = re.search(r"([A-Za-z_][A-Za-z0-9_]*)\s*;$", statement)
        if match is None:
            return None
        return "t:" + match.group(1)
    match = re.match(r"struct\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{", statement)
    if match is None:
        return None
    return "s:" + match.group(1)


def parse_args(param_list: str) -> tuple[Arg, ...]:
    """Parse a C parameter list."""
    if param_list.strip() == "void":
        return ()
    args: list[Arg] = []
    for raw in param_list.split(","):
        text = raw.strip()
        match = re.search(r"([A-Za-z_][A-Za-z0-9_]*)\s*$", text)
        if match is None:
            message = "unparsed parameter " + text
            stop(message)
        name = match.group(1)
        ctype = text[: match.start()].strip()
        args.append(Arg(ctype, name, "*" in text))
    return tuple(args)


def parse_header(text: str) -> tuple[list[str], list[CFunc]]:
    """Return typedef statements and functions from one header."""
    types: list[str] = []
    funcs: list[CFunc] = []
    seen: set[str] = set()
    for statement in split_statements(prepare(text)):
        match = FUNC_RE.match(statement)
        if match is not None:
            name = match.group(2)
            funcs.append(
                CFunc(
                    name,
                    name.removeprefix("rm_sections_"),
                    match.group(1),
                    parse_args(match.group(3)),
                )
            )
            continue
        key = type_key(statement)
        if key is None or key in seen:
            continue
        seen.add(key)
        types.append(statement)
    return types, funcs


def struct_fields(statement: str) -> list[str]:
    """Return the field names of a struct statement."""
    body = statement[statement.find("{") + 1 : statement.rfind("}")]
    names: list[str] = []
    types = {
        "double",
        "float",
        "int32_t",
        "uint32_t",
        "uint64_t",
        "int",
        "char",
        "unsigned",
        "size_t",
        "rm_measured",
        "rm_measured_f32",
        "rm_measured_out",
        "rm_measured_out_f32",
    }
    for part in body.split(";"):
        for token in part.replace(",", " ").split():
            name = token.split("[", 1)[0].replace("*", "")
            if name and name not in types:
                names.append(name)
    return names


def index_structs(statements: list[str]) -> dict[str, list[str]]:
    """Map a struct or typedef name to its field names."""
    found: dict[str, list[str]] = {}
    for statement in statements:
        if "{" not in statement:
            continue
        fields = struct_fields(statement)
        match = re.match(r"(?:typedef\s+)?struct\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{", statement)
        if match is not None:
            found[match.group(1)] = fields
            found["struct " + match.group(1)] = fields
        tail = re.search(r"([A-Za-z_][A-Za-z0-9_]*)\s*;$", statement)
        if tail is not None:
            found[tail.group(1)] = fields
    return found


def is_detail(arg: Arg) -> bool:
    """Return whether the parameter is the error detail."""
    return arg.name == "detail" or "error_detail" in arg.ctype


def is_out(arg: Arg) -> bool:
    """Return whether the parameter is a caller-owned output."""
    return arg.pointer and (arg.name == "out" or arg.name.startswith("out_"))


def is_count(arg: Arg) -> bool:
    """Return whether the parameter is a size_t count."""
    base = arg.ctype.replace("const", "").replace("*", "").strip()
    return base == "size_t" and not arg.pointer


def is_array(arg: Arg) -> bool:
    """Return whether the parameter is an input array."""
    return arg.pointer and not is_out(arg) and not is_detail(arg)


def is_measured_value(arg: Arg) -> bool:
    """Return whether the parameter is a measured number by value."""
    return "rm_measured" in arg.ctype and not arg.pointer


def pointee(arg: Arg) -> str:
    """Return the C type a pointer parameter addresses."""
    return arg.ctype.replace("const", "").replace("*", "").strip()


def family(short: str) -> str:
    """Return the plain function name of a float or uncertain variant."""
    for suffix in SUFFIXES:
        if short.endswith(suffix):
            return short[: -len(suffix)]
    return short


def kind_of(func: CFunc) -> str:
    """Return the PHP emission kind of a function."""
    if func.short.endswith("_propagate"):
        return "propagate"
    if func.result == "const char *":
        return "string"
    if any(is_measured_value(arg) for arg in func.args):
        return "measured"
    if func.result == "int32_t" and not any(is_out(arg) for arg in func.args):
        return "integer"
    return "plain"


def php_param(arg: Arg) -> str:
    """Return the PHP parameter declaration of a user-facing argument."""
    if is_array(arg):
        return "array $" + arg.name
    if not arg.pointer and arg.ctype.replace("const", "").strip() in {"int32_t", "uint32_t", "int"}:
        return "int $" + arg.name
    if is_measured_value(arg):
        return "Measured $" + arg.name
    return "float $" + arg.name


def user_args(func: CFunc) -> list[Arg]:
    """Return arguments that the PHP method exposes."""
    hidden = (is_detail, is_out, is_count)
    return [arg for arg in func.args if not any(test(arg) for test in hidden)]


def emit_struct_class(php_name: str, fields: list[str]) -> str:
    """Return a readonly class for a numeric C struct."""
    props = "\n".join(f"        public float ${camel(field)}," for field in fields)
    reads = "\n".join(f"            (float) $out->{field}," for field in fields)
    values = ", ".join(f"$this->{camel(field)}" for field in fields)
    head = (
        f"readonly class {php_name}\n{{\n"
        f"    public function __construct(\n{props}\n    ) {{}}\n\n"
    )
    from_c = "    public static function fromC(\\FFI\\CData $out): self\n    {\n"
    body = f"        return new self(\n{reads}\n        );\n    }}\n\n"
    values_fn = "    /** @return list<float> */\n    public function values(): array\n"
    tail = f"    {{\n        return [{values}];\n    }}\n}}\n"
    return head + from_c + body + values_fn + tail


def fixed_classes() -> str:
    """Return the PHP classes that are not one C numeric struct."""
    return r"""readonly class Point
{
    public function __construct(public float $x, public float $y) {}

    /** @return list<float> */
    public function values(): array
    {
        return [$this->x, $this->y];
    }
}

readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
        if (!($stdDev >= 0.0) || is_infinite($stdDev)) {
            $reason = 'std_dev must be finite and not negative, found ' . $stdDev;
            throw new SectionsException(
                Kind::BAD_STD_DEV,
                Kind::BAD_STD_DEV->value,
                0,
                0,
                0,
                0,
                0.0,
                0.0,
                'std_dev',
                $reason,
            );
        }
    }

    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}

readonly class MeasuredOut
{
    /** @param list<float> $gradient @param list<string> $names */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public array $gradient,
        public array $names,
    ) {}

    public static function fromC(\FFI\CData $out, array $names): self
    {
        $note = (int) $out->note;
        $text = $note === 0 ? '' : Sections::noteText($note);
        return new self((float) $out->value, (float) $out->std_dev, $note, $text, [], $names);
    }

    /** @param list<float> $gradient @param list<string> $names */
    public static function fromParts(
        float $value,
        float $stdDev,
        int $note,
        array $gradient,
        array $names,
        string $noteText,
    ): self {
        return new self($value, $stdDev, $note, $noteText, $gradient, $names);
    }

    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }

    /** @return list<string> */
    public function warnings(): array
    {
        if (($this->note & 255) !== 1) {
            return [];
        }
        $position = $this->note >> 8;
        $name = '';
        if ($position > 0 && $position <= count($this->names)) {
            $name = ': input ' . $this->names[$position - 1];
        }
        return ['near_limit' . $name . ': ' . $this->noteText];
    }

   
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 33316 bytes)
