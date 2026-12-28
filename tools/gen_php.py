"""Generate the PHP FFI package from the C headers.

Run: python3 -I tools/gen_php.py [--check]
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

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
PAIR_NAMES = {"xy", "segments", "nodes"}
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


def stop(text: str) -> None:
    """Stop the generator with text."""
    raise SystemExit(text)


def norm(name: str) -> str:
    """Return a name in lower case, with only letters and digits."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def camel(text: str) -> str:
    """Return text with underscores turned into inner capitals."""
    parts = text.split("_")
    head = parts[0]
    tail = "".join(part[:1].upper() + part[1:] for part in parts[1:])
    return head + tail


def php_field(name: str) -> str:
    """Return a C field name as a PHP property."""
    return camel(name)


def alternatives(name: str) -> set[str]:
    """Return the normalized spellings that a page may use for a function."""
    owner, _, method = name.rpartition("::")
    if not owner:
        return {norm(method)}
    alts = {norm(owner + method), norm(method + owner), norm("new" + owner + method)}
    if method == "new":
        alts |= {norm(owner), norm("new" + owner)}
    return alts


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


def is_int_scalar(arg: Arg) -> bool:
    """Return whether the parameter is an integer scalar."""
    base = arg.ctype.replace("const", "").strip()
    return (not arg.pointer) and base in {"int32_t", "uint32_t", "int"}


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


def width_of(name: str) -> int:
    """Return how many PHP values form one C group."""
    if name == "triangles":
        return 3
    if name in PAIR_NAMES:
        return 2
    return 1


def php_param(arg: Arg) -> str:
    """Return the PHP parameter declaration of a user-facing argument."""
    if is_array(arg):
        return "array $" + arg.name
    if is_int_scalar(arg):
        return "int $" + arg.name
    if is_measured_value(arg):
        return "Measured $" + arg.name
    return "float $" + arg.name


def user_args(func: CFunc) -> list[Arg]:
    """Return arguments that the PHP method exposes."""
    hidden = (is_detail, is_out, is_count)
    return [arg for arg in func.args if not any(test(arg) for test in hidden)]


def quote_list(names: list[str] | tuple[str, ...]) -> str:
    """Return a PHP list of single-quoted names."""
    return "[" + ", ".join("'" + name + "'" for name in names) + "]"


def emit_struct_class(php_name: str, fields: list[str]) -> str:
    """Return a readonly class for a numeric C struct."""
    props = "\n".join(f"        public float ${php_field(field)}," for field in fields)
    reads = "\n".join(f"            (float) $out->{field}," for field in fields)
    values = ", ".join(f"$this->{php_field(field)}" for field in fields)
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

    public function __toString(): string
    {
        if (!$this->isAvailable()) {
            $text = 'unavailable (' . $this->noteText . ')';
        } else {
            $text = $this->value . ' +/- ' . $this->stdDev;
        }
        $warnings = $this->warnings();
        if ($warnings === []) {
            return $text;
        }
        return $text . ' ' . implode(' ', $warnings);
    }
}

readonly class MomentsU
{
    public function __construct(
        public MeasuredOut $ixx,
        public MeasuredOut $iyy,
        public MeasuredOut $ixy,
    ) {}
}

readonly class PrincipalU
{
    public function __construct(
        public MeasuredOut $i1,
        public MeasuredOut $i2,
        public MeasuredOut $theta,
    ) {}
}

readonly class Part
{
    /** @param list<float> $params */
    public function __construct(
        public int $shape,
        public array $params,
        public float $dx,
        public float $dy,
        public float $angle,
        public float $weight,
    ) {}
}
"""


def emit_shape(shapes: list[tuple[str, str]]) -> str:
    """Return the shape-code class."""
    lines = ["final class Shape", "{"]
    for name, value in shapes:
        lines.append(f"    public const {name} = {value};")
    lines.append("}")
    return "\n".join(lines) + "\n"


def array_prep(func: CFunc, arg: Arg, *, single: bool) -> list[str]:
    """Return PHP lines that fill one input array."""
    php = camel(func.short)
    if "part" in pointee(arg):
        struct = "rm_sections_part_f32" if single else "rm_sections_part"
        kind = "Part"
        lines = [
            f"${arg.name}N = count(${arg.name});",
            f"${arg.name}Buf = $ffi->new('{struct}[' . max(1, ${arg.name}N) . ']');",
            f"foreach (${arg.name} as $index => $part) {{",
            f"    if (!$part instanceof {kind}) {{",
            f"        $message = '{php} requires Part values';",
            "        throw new \\InvalidArgumentException($message);",
            "    }",
            "    if (count($part->params) !== 6) {",
            f"        $message = '{php} requires 6 params';",
            "        throw new \\InvalidArgumentException($message);",
            "    }",
            "    ${0}Buf[$index]->shape = $part->shape;".replace("{0}", arg.name),
        ]
        if single:
            lines.append(
                f"    for ($k = 0; $k < 6; $k++) {{ ${arg.name}Buf[$index]->params[$k] = "
                "$ffi->cast('float', $part->params[$k])->cdata; }"
            )
            lines.extend(
                f"    ${arg.name}Buf[$index]->{field} = "
                f"$ffi->cast('float', $part->{field})->cdata;"
                for field in ("dx", "dy", "angle", "weight")
            )
        else:
            lines.append(
                f"    for ($k = 0; $k < 6; $k++) {{ "
                f"${arg.name}Buf[$index]->params[$k] = $part->params[$k]; }}"
            )
            lines.extend(
                f"    ${arg.name}Buf[$index]->{field} = $part->{field};"
                for field in ("dx", "dy", "angle", "weight")
            )
        lines.append("}")
        return lines
    width = width_of(arg.name)
    element = pointee(arg)
    if single and element == "double":
        element = "float"
    lines = [f"${arg.name}N = count(${arg.name});"]
    if width > 1:
        lines.append(f"if (${arg.name}N % {width} !== 0) {{")
        lines.append(f"    $message = '{php} requires groups of {width}';")
        lines.append("    throw new \\InvalidArgumentException($message);")
        lines.append("}")
    lines.append(f"${arg.name}Buf = $ffi->new('{element}[' . max(1, ${arg.name}N) . ']');")
    lines.append(f"foreach (${arg.name} as $index => $item) {{")
    if element == "float":
        lines.append(f"    ${arg.name}Buf[$index] = $ffi->cast('float', $item)->cdata;")
    else:
        lines.append(f"    ${arg.name}Buf[$index] = $item;")
    lines.append("}")
    return lines


def out_bits(func: CFunc) -> tuple[str, str, str]:
    """Return output preparation, the call expression, and the return expression."""
    out = next(arg for arg in func.args if is_out(arg))
    kind = pointee(out)
    if kind in {"double", "float"}:
        count = 2 if "shear_centre" in func.name else 1
        prep = f"$out = $ffi->new('{kind}[{count}]');"
        expr = f"$ffi->cast('{kind}*', $out)"
        if count == 2:
            ret = "return new Point((float) $out[0], (float) $out[1]);"
        else:
            ret = "return (float) $out[0];"
        return prep, expr, ret
    if kind not in PHP_CLASS:
        message = "no PHP class for " + kind
        stop(message)
    prep = f"$out = $ffi->new('{kind}');"
    expr = "\\FFI::addr($out)"
    ret = f"return {PHP_CLASS[kind]}::fromC($out);"
    return prep, expr, ret


def php_return_plain(func: CFunc) -> str:
    """Return the PHP return type of a plain function."""
    out = next(arg for arg in func.args if is_out(arg))
    kind = pointee(out)
    if kind in {"double", "float"}:
        if "shear_centre" in func.name:
            return "Point"
        return "float"
    if kind not in PHP_CLASS:
        message = "no PHP class for " + kind
        stop(message)
    return PHP_CLASS[kind]


def count_expr(func: CFunc, arg: Arg, last_array: str | None) -> str:
    """Return the PHP expression for a C count argument."""
    known = {"node_count": "nodes", "triangle_count": "triangles"}
    source = known.get(arg.name, last_array)
    if source is None:
        message = "count without an array in " + func.name
        stop(message)
    width = width_of(source)
    if width == 1:
        return f"${source}N"
    return f"intdiv(${source}N, {width})"


def array_cast(arg: Arg, *, single: bool) -> str:
    """Return the PHP cast of one input buffer."""
    element = pointee(arg)
    if single and element == "double":
        element = "float"
    return f"$ffi->cast('{element}*', ${arg.name}Buf)"


def scalar_expr(arg: Arg, *, single: bool) -> str:
    """Return the PHP expression of one scalar argument."""
    if is_int_scalar(arg) or not single:
        return f"${arg.name}"
    return f"$ffi->cast('float', ${arg.name})"


def call_expr(
    func: CFunc,
    arg: Arg,
    last_array: str | None,
    *,
    single: bool,
) -> tuple[str, str | None]:
    """Return one call expression and the array that this argument updates."""
    if is_detail(arg):
        return "\\FFI::addr($detail)", last_array
    if is_out(arg):
        return "OUT", last_array
    if is_count(arg):
        return count_expr(func, arg, last_array), last_array
    if is_array(arg):
        return array_cast(arg, single=single), arg.name
    return scalar_expr(arg, single=single), last_array


def emit_plain(func: CFunc) -> str:
    """Return a PHP method for a plain C function."""
    single = "_f32" in func.short
    params = ", ".join(php_param(arg) for arg in user_args(func))
    prep = ["    $ffi = Library::ffi();", "    $detail = $ffi->new('rm_sections_error_detail');"]
    last: str | None = None
    exprs: list[str] = []
    out_prep, out_expr, ret = out_bits(func)
    prep.append("    " + out_prep)
    for arg in func.args:
        if is_array(arg):
            prep.extend("    " + line for line in array_prep(func, arg, single=single))
        expr, last = call_expr(func, arg, last, single=single)
        exprs.append(out_expr if expr == "OUT" else expr)
    call = ",\n        ".join(exprs)
    body = "\n".join(prep)
    return (
        f"    public static function {camel(func.short)}({params}): {php_return_plain(func)}\n"
        f"    {{\n{body}\n        $status = $ffi->{func.name}(\n        {call}\n        );\n"
        f"        Library::raiseIfError($ffi, $status, $detail);\n        {ret}\n    }}\n"
    )


def emit_string(func: CFunc) -> str:
    """Return a PHP method that copies a static C string."""
    params = ", ".join(php_param(arg) for arg in func.args)
    passed = ", ".join("$" + arg.name for arg in func.args)
    return (
        f"    public static function {camel(func.short)}({params}): string\n"
        "    {\n"
        "        $ffi = Library::ffi();\n"
        f"        $value = $ffi->{func.name}({passed});\n"
        "        if (is_string($value)) {\n"
        "            return $value;\n"
        "        }\n"
        "        return \\FFI::string($value);\n"
        "    }\n"
    )


def emit_integer(func: CFunc) -> str:
    """Return a PHP method for a status integer."""
    params = ", ".join(php_param(arg) for arg in func.args)
    passed = ", ".join("$" + arg.name for arg in func.args)
    return (
        f"    public static function {camel(func.short)}({params}): Kind\n    {{\n"
        f"        $ffi = Library::ffi();\n        $value = $ffi->{func.name}({passed});\n"
        f"        return Kind::tryFrom($value) ?? Kind::UNKNOWN_ERROR;\n    }}\n"
    )


def measured_assign(name: str, field: str, source: str, *, single: bool) -> str:
    """Return one assignment into a measured C struct."""
    prop = "stdDev" if field == "std_dev" else "value"
    if single:
        cast = f"$ffi->cast('float', ${source}->{prop})->cdata"
        return f"        ${name}C->{field} = {cast};"
    return f"        ${name}C->{field} = ${source}->{prop};"


def emit_measured(func: CFunc) -> str:
    """Return a PHP method for an _u function."""
    single = "_f32" in func.short
    names = [arg.name for arg in func.args if is_measured_value(arg)]
    params = ", ".join(f"Measured ${name}" for name in names)
    out = next(arg for arg in func.args if is_out(arg))
    kind = pointee(out)
    lines = [
        "        $ffi = Library::ffi();",
        "        $detail = $ffi->new('rm_sections_error_detail');",
    ]
    exprs: list[str] = []
    for arg in func.args:
        if is_measured_value(arg):
            ctype = arg.ctype.strip()
            lines.append(f"        ${arg.name}C = $ffi->new('{ctype}');")
            lines.append(measured_assign(arg.name, "value", arg.name, single=single))
            lines.append(measured_assign(arg.name, "std_dev", arg.name, single=single))
            exprs.append(f"${arg.name}C")
        elif is_out(arg):
            lines.append(f"        $out = $ffi->new('{kind}');")
            exprs.append("\\FFI::addr($out)")
        elif is_detail(arg):
            exprs.append("\\FFI::addr($detail)")
    listed = quote_list(names)
    if kind in {"rm_measured_out", "rm_measured_out_f32"}:
        ret_type = "MeasuredOut"
        ret = f"return MeasuredOut::fromC($out, {listed});"
    else:
        if kind not in MEASURED_FIELDS:
            message = "no measured output for " + kind
            stop(message)
        ret_type, fields = MEASURED_FIELDS[kind]
        pieces = [f"MeasuredOut::fromC($out->{field}, {listed})" for field in fields]
        built = ",\n            ".join(pieces)
        ret = f"return new {ret_type}(\n            {built}\n        );"
    call = ",\n            ".join(exprs)
    body = "\n".join(lines)
    return (
        f"    public static function {camel(func.short)}({params}): {ret_type}\n    {{\n{body}\n"
        f"        $status = $ffi->{func.name}(\n            {call}\n        );\n"
        f"        Library::raiseIfError($ffi, $status, $detail);\n        {ret}\n    }}\n"
    )


def emit_propagate(func: CFunc, plain: CFunc) -> str:
    """Return a PHP method for a _propagate function."""
    single = "_f32" in func.short
    base = family(func.short)
    names = [arg.name for arg in plain.args if not arg.pointer and not is_detail(arg)]
    out_arg = next(arg for arg in plain.args if is_out(arg))
    out_kind = pointee(out_arg)
    outputs = 3 if "moments" in out_kind or "principal" in out_kind else 1
    element = "float" if single else "double"
    flag = "true" if single else "false"
    if "principal" in base:
        ret_type = "PrincipalU"
        fields = ("i1", "i2", "theta")
    elif outputs == 3:
        ret_type = "MomentsU"
        fields = ("ixx", "iyy", "ixy")
    else:
        ret_type = "MeasuredOut"
        fields = ()
    n = len(names)
    listed = quote_list(names)
    lines = [
        "        $ffi = Library::ffi();",
        f"        if (count($value) !== {n} || count($stdDev) !== {n}) {{",
        f"            $message = '{base} requires {n} values and {n} standard deviations';",
        "            throw new \\InvalidArgumentException($message);",
        "        }",
        "        foreach ($stdDev as $dev) {",
        "            new Measured(0.0, $dev);",
        "        }",
        f"        if ($corr !== null && count($corr) !== {n}) {{",
        f"            $message = 'correlation matrix must be {n} x {n}';",
        "            throw new \\InvalidArgumentException($message);",
        "        }",
        "        $flat = null;",
        "        if ($corr !== null) {",
        "            $flat = [];",
        "            foreach ($corr as $row) {",
        f"                if (count($row) !== {n}) {{",
        f"                    $message = 'correlation matrix must be {n} x {n}';",
        "                    throw new \\InvalidArgumentException($message);",
        "                }",
        "                foreach ($row as $cell) { $flat[] = $cell; }",
        "            }",
        "        }",
        f"        $pv = Library::numberBuffer($ffi, $value, {flag});",
        f"        $ps = Library::numberBuffer($ffi, $stdDev, {flag});",
        "        $pc = null;",
        "        if ($flat !== null) {",
        f"            $pc = Library::numberBuffer($ffi, $flat, {flag});",
        "        }",
        "        $detail = $ffi->new('rm_sections_error_detail');",
        f"        $outValue = $ffi->new('{element}[{outputs}]');",
        f"        $outStd = $ffi->new('{element}[{outputs}]');",
        f"        $outNote = $ffi->new('int32_t[{outputs}]');",
        f"        $outGrad = $ffi->new('{element}[{outputs * n}]');",
        f"        $status = $ffi->{func.name}(",
        f"            $ffi->cast('{element}*', $pv),",
        f"            $ffi->cast('{element}*', $ps),",
        f"            $pc === null ? null : $ffi->cast('{element}*', $pc),",
        f"            $ffi->cast('{element}*', $outValue),",
        f"            $ffi->cast('{element}*', $outStd),",
        "            $ffi->cast('int32_t*', $outNote),",
        f"            $ffi->cast('{element}*', $outGrad),",
        "            \\FFI::addr($detail)",
        "        );",
        "        Library::raiseIfError($ffi, $status, $detail);",
        "        $items = [];",
        f"        for ($o = 0; $o < {outputs}; $o++) {{",
        "            $grad = [];",
        f"            for ($i = 0; $i < {n}; $i++) {{",
        f"                $grad[] = (float) $outGrad[$o * {n} + $i];",
        "            }",
        "            $note = (int) $outNote[$o];",
        "            $text = $note === 0 ? '' : Sections::noteText($note);",
        (
            "            $items[] = MeasuredOut::fromParts("
            "(float) $outValue[$o], (float) $outStd[$o], "
            f"$note, $grad, {listed}, $text);"
        ),
        "        }",
        "        $alive = false;",
        "        foreach ($items as $item) {",
        "            if ($item->isAvailable()) { $alive = true; }",
        "        }",
        "        if (!$alive) {",
        "            $reason = $items[0]->noteText;",
        (
            "            throw new SectionsException("
            "Kind::UNAVAILABLE, Kind::UNAVAILABLE->value, "
            "0, 0, 0, 0, 0.0, 0.0, "
            f"'{base}', $reason);"
        ),
        "        }",
    ]
    if ret_type == "MeasuredOut":
        lines.append("        return $items[0];")
    else:
        built = ", ".join(f"$items[{index}]" for index in range(len(fields)))
        lines.append(f"        return new {ret_type}({built});")
    body = "\n".join(lines)
    title = camel(func.short)
    return (
        f"    public static function {title}(\n"
        f"        array $value, array $stdDev, ?array $corr\n"
        f"    ): {ret_type}\n"
        f"    {{\n{body}\n    }}\n"
    )


def emit_method(func: CFunc, by_name: dict[str, CFunc]) -> str:
    """Return the PHP method for one C function."""
    kind = kind_of(func)
    if kind == "string":
        return emit_string(func)
    if kind == "integer":
        return emit_integer(func)
    if kind == "measured":
        return emit_measured(func)
    if kind == "propagate":
        plain = by_name.get("rm_sections_" + family(func.short))
        if plain is None:
            message = "no plain function for " + func.name
            stop(message)
        return emit_propagate(func, plain)
    return emit_plain(func)


def declarations(types: list[str], funcs: list[CFunc]) -> str:
    """Return declarations.h."""
    lines = ["/* DO NOT EDIT. tools/gen_php.py writes this file. */"]
    lines.extend(types)
    for func in funcs:
        args = ", ".join(f"{arg.ctype} {arg.name}".replace("  ", " ") for arg in func.args)
        lines.append(f"{func.result} {func.name}({args});")
    return "\n".join(lines) + "\n"


def php_source(
    shapes: list[tuple[str, str]],
    structs: dict[str, list[str]],
    funcs: list[CFunc],
) -> str:
    """Return Sections.php."""
    by_name = {func.name: func for func in funcs}
    classes = [emit_shape(shapes), fixed_classes()]
    emitted: set[str] = set()
    for key, php_name in PHP_CLASS.items():
        if php_name in emitted or key.startswith("struct "):
            continue
        fields = structs.get(key)
        if not fields:
            message = "missing fields for " + key
            stop(message)
        classes.append(emit_struct_class(php_name, fields))
        emitted.add(php_name)
    methods = [emit_method(func, by_name) for func in funcs]
    body = "\n".join(classes) + "\nfinal class Sections\n{\n" + "\n".join(methods) + "}\n"
    header = (
        "<?php\n\ndeclare(strict_types=1);\n\n"
        "// DO NOT EDIT. tools/gen_php.py writes this file.\n\n"
        "namespace RiceMath\\Sections;\n\n"
    )
    return header + body


def public_functions(root: Path) -> list[str]:
    """Return the crate functions check_pages requires a page to name."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for block in re.findall(r"^pub use [a-z_]+::(\{[^}]*\}|\w+);", lib, re.MULTILINE):
        names += re.findall(r"\w+", block)
    found = ["Shape::section"] + [name for name in names if name[0].islower()]
    texts = [path.read_text(encoding="utf-8") for path in sorted((root / "src").glob("*.rs"))]
    for name in [item for item in names if item[0].isupper()]:
        pattern = rf"^impl<T: Float> {name}<T> \{{\n(.*?)^\}}"
        for text in texts:
            for body in re.findall(pattern, text, re.MULTILINE | re.DOTALL):
                for method in re.findall(r"^    pub fn (\w+)", body, re.MULTILINE):
                    qual = f"{name}::{method}"
                    if qual not in found:
                        found.append(qual)
    batch = (root / "src/batch.rs").read_text(encoding="utf-8")
    found.extend(re.findall(r"^pub fn (\w+)", batch, re.MULTILINE))
    unique: list[str] = []
    seen: set[str] = set()
    for name in found:
        if name not in seen:
            seen.add(name)
            unique.append(name)
    return unique


def md_sections(text: str) -> dict[str, str]:
    """Map each ### title in functions.md to the body under it."""
    parts = re.split(r"^### +(.*)$", text, flags=re.MULTILINE)
    out: dict[str, str] = {}
    for index in range(1, len(parts) - 1, 2):
        out[parts[index].replace("`", "").strip()] = parts[index + 1]
    return out


def plain_of(body: str) -> str:
    """Return the In plain words paragraph."""
    marker = "**In plain words:**"
    if marker not in body:
        return ""
    return body.split(marker, 1)[1].split("\n\n", 1)[0].strip()


def labeled(body: str, label: str) -> str:
    """Return one labeled paragraph as a single line."""
    marker = f"**{label}:**"
    if marker not in body:
        return ""
    rest = body.split(marker, 1)[1]
    nxt = re.search(r"\n\*\*", rest)
    chunk = rest[: nxt.start()] if nxt else rest
    return " ".join(chunk.split())


def for_php(body: str) -> bool:
    """Return whether functions.md offers this function to PHP."""
    match = re.search(r"\*\*Availability:\*\* ([^\n]+)", body)
    if match is None:
        return True
    return "PHP" in match.group(1).rstrip(".").split(", ")


def match_rust(base: str, funcs: list[str]) -> str | None:
    """Return the Rust function a C family documents."""
    if base == "composite":
        return "Composite::section" if "Composite::section" in funcs else None
    want = {norm(camel(base)), norm(base)}
    hits = [func for func in funcs if alternatives(func) & want]
    if not hits:
        return None
    for func in hits:
        if func.endswith("::new") and norm(func.split("::", 1)[0]) in want:
            return func
        if norm(func) in want or norm(func.replace("::", "")) in want:
            return func
    return hits[0]


UNITS = {
    "angle": "radians",
    "half_angle": "radians",
    "theta": "radians",
    "area": "unit^2",
    "enclosed_area": "unit^2",
    "ixx": "unit^4",
    "iyy": "unit^4",
    "ixy": "unit^4",
    "slope": "no unit",
    "weight": "no unit",
    "poisson_ratio": "no unit",
    "sides": "no unit",
    "xy": "length pairs",
    "nodes": "length pairs",
    "segments": "length and thickness pairs",
    "triangles": "node index triples",
    "parts": "parts",
}


def unit_of(name: str) -> str:
    """Return the unit words of one C argument."""
    return UNITS.get(name, "length")


def synth_inputs(func: CFunc) -> str:
    """Return an input cell built from C argument names."""
    parts = [f"`{arg.name}` ({unit_of(arg.name)})" for arg in user_args(func)]
    if not parts:
        return "No numeric input."
    return ", ".join(parts) + "."


def result_sentence(func: CFunc) -> str:
    """Return the sentence for a numeric output, or empty."""
    out = next((arg for arg in func.args if is_out(arg)), None)
    if out is None:
        return ""
    kind = pointee(out)
    table = (
        ("shear_centre" in func.name, "Shear centre coordinates, in length."),
        ("warping" in func.name, "Warping constant, in unit^6."),
        (kind in {"double", "float"}, "Torsion constant, in unit^4."),
        ("plastic" in kind, "Plastic moduli in unit^3 and neutral axes in length."),
        ("shear" in kind, "Shear areas in unit^2 and coefficients with no unit."),
        ("moments" in kind, "Moments, in unit^4."),
        ("principal" in kind, "Principal moments in unit^4 and an angle in radians."),
    )
    for flag, sentence in table:
        if flag:
            return sentence
    return "Section: area unit^2, centroid length, moments unit^4, moduli unit^3."


def synth_result(func: CFunc) -> str:
    """Return a result cell built from the C output type."""
    if func.result == "const char *":
        return "Text."
    if kind_of(func) == "integer":
        return "A status code."
    text = result_sentence(func)
    if text == "":
        return "No numeric result."
    return text


def cell(text: str) -> str:
    """Return text safe inside a markdown table cell."""
    return text.replace("|", "/").replace("\n", " ")


def representative(group: list[CFunc]) -> CFunc:
    """Return the plain double function of a family, or the first member."""
    for func in group:
        if family(func.short) == func.short:
            return func
    return group[0]


def group_funcs(funcs: list[CFunc]) -> list[list[CFunc]]:
    """Group float and uncertain forms onto the plain function."""
    order: list[str] = []
    groups: dict[str, list[CFunc]] = {}
    for func in funcs:
        key = family(func.short)
        if key not in groups:
            order.append(key)
            groups[key] = []
        groups[key].append(func)
    return [groups[key] for key in order]


def frame(text: str) -> tuple[str, str]:
    """Return the Languages line and the footer of the current page."""
    languages = ""
    for line in text.splitlines():
        if line.startswith("**Languages:**"):
            languages = line
            break
    marker = "\n---\n**[justanyone.com]"
    start = text.find(marker)
    if languages == "" or start < 0:
        message = "php/README.md is missing the Languages line or the footer"
        stop(message)
    footer = text[start + 1 :]
    if not footer.endswith("\n"):
        footer += "\n"
    return languages, footer


def prose() -> str:
    """Return the hand-written part of the PHP page."""
    return """This package calls the C library from PHP.
It gives the area, the centroid and the second moments of a flat cross section.
It gives the elastic moduli and the plastic moduli.
It also gives torsion constants.
For a triangle mesh it gives torsion, warping and shear results.
These numbers are geometry.
They do not check a design and they do not choose a material.

Use one length unit for every input.
Area uses unit^2.
Moduli use unit^3.
Second moments and torsion constants use unit^4.
A warping constant uses unit^6.
Angles use radians.

## Install

Copy the `php/` folder.
Build the C library from the repository root.

```sh
cargo build --release -p ricemath-sections-capi
```

Point Composer at that folder with a path repository.
Put this in the `composer.json` of your program.

```json
{
  "repositories": [
    {"type": "path", "url": "php"}
  ],
  "require": {
    "ricemath/sections": "*"
  }
}
```

Run `composer update` in your program.
The package name in that file is `ricemath/sections`.

The program needs the FFI extension.
For a command-line program, enable FFI for the run.

```sh
php -d ffi.enable=1 example.php
```

You can also set `ffi.enable=true` in `php.ini`.

A web server must load the library before it serves a request.
Set `ffi.enable=preload`.
Set `opcache.preload` to a PHP file.
That file requires `php/src/bootstrap.php`.
It calls one function, for example `RiceMath\\Sections\\Sections::version`.
The preload runs once.
Each worker keeps the library.

The loader checks three places, in this order.
It reads the environment variable `RICEMATH_SECTIONS_LIB`.
Then it reads `php/lib/`.
Then it uses the system library search.
If every place fails, the exception names each place that it tried.

The library file is `libricemath_sections_capi.so` on Linux.
It is `libricemath_sections_capi.dylib` on macOS.
It is `ricemath_sections_capi.dll` on Windows.

## Example

Save this program as `example.php` in the repository root.

```php
<?php
declare(strict_types=1);
require 'php/src/bootstrap.php';

use RiceMath\\Sections\\Sections;
use RiceMath\\Sections\\SectionsException;

$beam = Sections::rectangle(100.0, 200.0);
printf(
    "area: %.1f\\nixx: %.1f\\nzxTop: %.1f\\nzpx: %.1f\\n",
    $beam->area,
    $beam->ixx,
    $beam->zxTop,
    $beam->zpx
);
try {
    Sections::rectangle(-100.0, 200.0);
} catch (SectionsException $error) {
    echo 'kind: ' . $error->kind->name . "\\n";
    echo 'field: ' . $error->field . "\\n";
    echo 'reason: ' . $error->reason . "\\n";
}
```

Run the program from the repository root.

```sh
php -d ffi.enable=1 example.php
```

Output:

```text
area: 20000.0
ixx: 66666666.7
zxTop: 666666.7
zpx: 1000000.0
kind: INVALID_INPUT
field: width
reason: must be finite and greater than 0
```

## How to read an error

`SectionsException` is the calculation exception.
`kind` is an enum.
`field` is the core name of the input or the result.
`reason` explains the failure.
`code` is the encoded C diagnostic.
`argumentPosition()` is the zero-based C argument, or -1 when no argument applies.
The count includes output arguments.
`set` holds presence flags: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.
`expected`, `found` and `index` are unsigned counts.
`expectedValue` and `foundValue` are numbers.
A bad PHP array raises `InvalidArgumentException` before the call.

## A result with a standard deviation

Some torsion and axis calls take a measured number.
A measured number has a value and a standard deviation.
The standard deviation uses the unit of the value.
A standard deviation of 0 is an exact input.
A standard deviation that is negative, infinite or not a number is an error.
The error names `std_dev`.

The result has the same value bits as the plain call.
It also has a standard deviation and a note.
Read the note of every output.
A status of 0 does not mean that the note is 0.

A note of 0 means there is nothing to report.
A note of kind 1 is `near_limit`.
The result is valid, and the named input is within 2 standard deviations of a limit.
A note of kind 2 is `unavailable`.
That value and its standard deviation are not numbers.
The other outputs stay valid.
`Sections::noteText` returns the static text of a note.
`warnings()` names each `near_limit` input.
The propagate form also returns the gradient, one partial derivative for each input.
"""


def section_block(title: str, body: str, php_line: str) -> str:
    """Return one ### section with the plain words from functions.md."""
    plain = plain_of(body)
    if plain == "":
        message = "no In plain words for " + title
        stop(message)
    inputs = labeled(body, "Inputs")
    result = labeled(body, "Result")
    lines = [f"### {title}", "", php_line, "", f"**In plain words:** {plain}", ""]
    if inputs:
        lines.append(f"**Inputs:** {inputs}")
        lines.append("")
    if result:
        lines.append(f"**Result:** {result}")
        lines.append("")
    return "\n".join(lines)


def function_region(funcs: list[CFunc], root: Path) -> str:
    """Return the generated function table and sections."""
    pages = md_sections((root / "docs/pages/functions.md").read_text(encoding="utf-8"))
    catalog = public_functions(root)
    required = [name for name in catalog if for_php(pages.get(name, ""))]
    rows = [
        "| Function | Inputs | Result |",
        "| --- | --- | --- |",
    ]
    blocks: list[str] = []
    covered: set[str] = set()
    for group in group_funcs(funcs):
        base = family(group[0].short)
        plain = representative(group)
        rust = match_rust(base, catalog)
        body = pages.get(rust or "", "")
        inputs = labeled(body, "Inputs") if body else ""
        result = labeled(body, "Result") if body else ""
        if inputs == "":
            inputs = synth_inputs(plain)
        if result == "":
            result = synth_result(plain)
        if len(group) > 1:
            result = result + " The float form and the uncertain form share this row."
        php_names = ", ".join(f"`Sections::{camel(func.short)}`" for func in group)
        c_names = ", ".join(f"`{func.name}`" for func in group)
        rows.append(f"| {cell(php_names)} | {cell(inputs)} | {cell(result)} |")
        if rust is not None and rust not in covered:
            blocks.append(section_block(rust, pages[rust], f"{php_names}. C: {c_names}."))
            covered.add(rust)
            continue
        header = camel(base)
        crash = [name for name in required if norm(header) in alternatives(name)]
        if crash:
            message = header + " collides with " + ", ".join(crash)
            stop(message)
        sentence = result.rstrip(".") + "."
        blocks.append(
            f"### {header}\n\n{php_names}. C: {c_names}.\n\n"
            f"**In plain words:** {sentence}\n"
        )
    for name in required:
        if name in covered or ("batch" not in name and "bulk" not in name):
            continue
        note = "This call has no C function in this package."
        blocks.append(section_block(name, pages[name], note))
        inputs = labeled(pages[name], "Inputs")
        result = labeled(pages[name], "Result")
        rows.append(f"| `{name}` | {cell(inputs)} | {cell(result)} |")
        covered.add(name)
    omitted = [name for name in required if name not in covered]
    parts = ["\n".join(rows), ""]
    parts.extend(blocks)
    if omitted:
        parts.append("Not in this language: " + ", ".join(omitted))
    return "\n".join(parts).rstrip() + "\n"


def render_readme(current: str, region: str) -> str:
    """Return the full PHP page."""
    languages, footer = frame(current)
    text = (
        "# PHP: ricemath-sections\n\n"
        + languages
        + "\n\n"
        + prose()
        + "\n## Functions\n\n"
        + START
        + "\n"
        + region
        + END
        + "\n\n## Release notes\n\nNo release yet.\n\n"
        + footer
    )
    for word in BANNED:
        if word in text.split("## Technical notes", 1)[0]:
            message = "banned page text: " + word
            stop(message)
    return text


def build(root: Path) -> dict[str, str]:
    """Return the generated file contents."""
    main = (root / "capi/include/ricemath_sections.h").read_text(encoding="utf-8")
    other = (root / "capi/include/ricemath_sections_uncertain.h").read_text(encoding="utf-8")
    shapes = SHAPE_RE.findall(main)
    types, funcs = parse_header(main)
    more_types, more_funcs = parse_header(other)
    seen = {type_key(item) for item in types}
    for item in more_types:
        key = type_key(item)
        if key not in seen:
            types.append(item)
            seen.add(key)
    funcs.extend(more_funcs)
    if not funcs:
        message = "the headers have no functions"
        stop(message)
    structs = index_structs(types)
    page = (root / "php/README.md").read_text(encoding="utf-8")
    return {
        "php/src/declarations.h": declarations(types, funcs),
        "php/src/Sections.php": php_source(shapes, structs, funcs),
        "php/README.md": render_readme(page, function_region(funcs, root)),
    }


def main(argv: list[str]) -> int:
    """Write the generated files, or fail when they differ."""
    root = Path(__file__).resolve().parent.parent
    files = build(root)
    check = "--check" in argv
    stale: list[str] = []
    for rel, content in files.items():
        path = root / rel
        old = path.read_text(encoding="utf-8") if path.is_file() else ""
        if old != content:
            stale.append(rel)
            if not check:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding="utf-8")
    if check and stale:
        message = "gen_php: out of date: " + ", ".join(stale)
        stop(message)
    print("gen_php: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
