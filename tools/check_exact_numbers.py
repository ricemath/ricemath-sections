# Exact numbers use integers/fractions; cited marks measurements, exact-ok marks limits/constants.
"""Check decimal Rust literals without rounding their decimal values to binary floats."""

import argparse
import re
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r"(?P<space>\s+)|(?P<comment>//[^\n]*)|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)\#*")'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<ident>[^\W\d]\w*)"
    r"|(?P<number>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[a-zA-Z]\w*)?"
    r"|[0-9][0-9_]*(?:\.(?:[0-9][0-9_]*|(?![.\w])))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[a-zA-Z]\w*)?)"
    r"|(?P<range>\.\.=?)"
    r"|(?P<other>.)",
    re.DOTALL,
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


@dataclass(frozen=True)
class Token:
    """Keep a Rust token's spelling, kind and source line."""

    kind: str
    text: str
    line: int


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while depth and position < len(text):
        if text.startswith("/*", position):
            depth += 1
            position += 2
        elif text.startswith("*/", position):
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def token_end(text: str, match: re.Match[str]) -> int:
    """Extend block comments and raw strings to their closing delimiter."""
    if match.lastgroup == "block":
        return block_end(text, match.start())
    if match.lastgroup == "raw":
        closing = '"' + "#" * match.group().count("#")
        end = text.find(closing, match.end())
        return len(text) if end == -1 else end + len(closing)
    return match.end()


def lex(text: str) -> list[Token]:
    """Read Rust tokens, stopping at a standalone test configuration line."""
    tokens: list[Token] = []
    position, line = 0, 1
    lines = text.splitlines()
    while position < len(text):
        match = TOKEN.match(text, position)
        assert match is not None
        if match.group() == "#" and lines[line - 1].strip() == "#[cfg(test)]":
            break
        end = token_end(text, match)
        kind = match.lastgroup or "other"
        if kind not in {"space", "block"}:
            tokens.append(Token(kind, text[position:end], line))
        line += text[position:end].count("\n")
        position = end
    return tokens


def marked_lines(tokens: list[Token], path: str) -> tuple[set[int], list[str]]:
    """Validate line-comment marks and record the lines they permit."""
    active: set[str] = set()
    allowed: set[int] = set()
    errors: list[str] = []
    comments = {token.line: token.text[2:].strip() for token in tokens if token.kind == "comment"}
    last_line = max((token.line for token in tokens), default=0)
    for line in range(1, last_line + 1):
        permitted = bool(active)
        mark = MARK.fullmatch(comments.get(line, ""))
        if mark:
            name, boundary, reason = mark.groups()
            if boundary == "-end":
                active.discard(name)
                permitted = bool(active)
            elif not reason or not reason.strip():
                errors.append(f"{path}:{line}: {name}{boundary or ''} mark needs text after colon")
            elif boundary == "-begin":
                active.add(name)
                permitted = True
            else:
                permitted = True
        if permitted:
            allowed.add(line)
    return allowed, errors


def is_inexact(literal: str) -> bool:
    """Test the exact decimal value, allowing only a power-of-two denominator."""
    if literal.startswith(("0x", "0o", "0b")):
        return False
    floating = literal.endswith(("f32", "f64"))
    number = re.sub(r"(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))$", "", literal)
    if not floating and "." not in number and "e" not in number.lower():
        return False
    denominator = Fraction(number.replace("_", "")).denominator
    return denominator & (denominator - 1) != 0


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked non-exact literals in Rust source."""
    tokens = lex(text)
    allowed, errors = marked_lines(tokens, path)
    previous = ""
    for token in tokens:
        if token.kind == "comment":
            continue
        if (
            token.kind == "number"
            and previous != "."
            and token.line not in allowed
            and is_inexact(token.text)
        ):
            errors.append(
                f"{path}:{token.line}: literal {token.text} is not exact; use a fraction or mark"
            )
        previous = token.text
    return errors


def passing_cases() -> tuple[str, ...]:
    """Supply each required passing form and additional lexical boundaries."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'a'; b'0'; '\\n'; '\\u{0031}'; '\\x31'",
        'br###"0.1 "# 0.2"###; b"0.1"; c"0.1"; cr"0.1"',
        '"escaped \\"0.1"; /* /* nested */ */ 1.0',
        "0x1e7_u64 + 0o7_u8 + 0b1_u32 + 7usize",
        "1. + 1.e3 + 0.125_f64 + 1E+3",
        "// cited-begin: x\n0.1\n// cited-end\n0.5",
    )


def failing_cases() -> tuple[str, ...]:
    """Supply each required failure and mark and token boundary regressions."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: x\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok:",
        "// cited:   ",
        "// exact-ok-begin: x\n0.1\n// exact-ok-end\n0.1",
        '"// cited: x"; 0.1',
        "/* // cited: x */ 0.1",
        'r#"#[cfg(test)]"#;\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "pair.0 + 0.1",
        "1..2; 0.1",
        "0.0..0.1",
        "..0.1",
        "0.0..=0.1",
        "1.max(2); 0.1",
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
    )


def self_test() -> None:
    """Exercise passing forms, failures, and exact diagnostic positions in memory."""
    for source in passing_cases():
        assert not check_text(source, "case.rs"), source
    for source in failing_cases():
        assert check_text(source, "case.rs"), source
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333\n}", "case.rs") == [expected]
    assert not check_text("fn f() {\n1.0 / 3.0\n}", "case.rs")
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Read each scope path relative to the repository root and check its source."""
    errors: list[str] = []
    for entry in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = ROOT / entry
        if not path.is_file():
            return [f"{entry}: scope path is not a file"]
        errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run the in-memory tests or the configured scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="test Rust forms in memory")
    if parser.parse_args().self_test:
        self_test()
        return 0
    try:
        errors = check_scope()
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
