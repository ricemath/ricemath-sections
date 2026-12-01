"""Check public function rustdoc sections using only the standard library.

Run with python3 -I tools/lint/check_fn_docs.py [root]. The optional root is for
isolated behavioral tests. Only src/**/*.rs is checked, not workspace bindings.
Rust comments and strings are tokenized so examples cannot become function items.
Literal documentation supplied to accessor macros is checked at each invocation.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

LEXEME = re.compile(
    r'//[^\n]*|/\*|(?:br|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|b?"(?:\\[\s\S]|[^"\\])*"|b?\'(?:\\.|[^\'\\\n])\''
    r"|[A-Za-z_][A-Za-z_0-9]*|[^\s]"
)
HEADINGS = ("# Usage", "# Examples", "# See also")


class Token(NamedTuple):
    """A source token, retaining its offset for diagnostics."""

    text: str
    offset: int
    kind: str = "code"


def tokens(source: str) -> list[Token]:
    """Tokenize Rust, including nested block comments and raw strings."""
    result, end = [], 0
    for match in LEXEME.finditer(source):
        if match.start() < end:
            continue
        text = match.group()
        kind = "code"
        if text == "/*":
            depth = 1
            for comment in re.finditer(r"/\*|\*/", source[match.end() :]):
                depth += 1 if comment.group() == "/*" else -1
                if depth == 0:
                    end = match.end() + comment.end()
                    break
            else:
                end = len(source)
            continue
        if text.startswith("///") and not text.startswith("////"):
            text, kind = text[3:], "doc"
        elif text.startswith("//"):
            continue
        elif '"' in text:
            kind = "string"
            if text.startswith(("r", "br")):
                first, last = text.index('"'), text.rindex('"')
                text = text[first + 1 : last]
            else:
                text = text[text.index('"') + 1 : -1]
                text = re.sub(
                    r'\\([nrt"\\])',
                    lambda m: {"n": "\n", "r": "\r", "t": "\t", '"': '"', "\\": "\\"}[m[1]],
                    text,
                )
        result.append(Token(text, match.start(), kind))
    return result


def close(items: list[Token], start: int) -> int:
    """Find a balanced token group, ignoring delimiters inside literals."""
    pairs = {"(": ")", "[": "]", "{": "}"}
    stack = []
    for index in range(start, len(items)):
        token = items[index]
        if token.kind != "code":
            continue
        if token.text in pairs:
            stack.append(pairs[token.text])
        elif stack and token.text == stack[-1]:
            stack.pop()
            if not stack:
                return index
    return len(items) - 1


def documentation(items: list[Token], start: int) -> tuple[str, bool]:
    """Collect the attached line docs and doc attributes before an item."""
    docs, dynamic = [], False
    index = start - 1
    while index >= 0:
        token = items[index]
        if token.kind == "doc":
            docs.insert(0, token.text)
            index -= 1
        elif token.text == "]":
            begin = index - 1
            depth = 1
            while begin >= 0 and depth:
                if items[begin].kind == "code":
                    depth += (items[begin].text == "]") - (items[begin].text == "[")
                begin -= 1
            if begin < 0 or items[begin].text != "#":
                break
            attribute = items[begin + 2 : index]
            if attribute and attribute[0].text == "doc":
                docs[:0] = [t.text for t in attribute if t.kind == "string"]
                dynamic |= any(t.text == "$" for t in attribute)
            index = begin - 1
        else:
            break
    return "\n".join(docs), dynamic


def missing_sections(doc: str, required: tuple[str, ...]) -> list[str]:
    """Require headings outside fenced examples, not incidental mentions."""
    headings, fenced = set(), False
    for raw_line in doc.splitlines():
        line = raw_line.strip()
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced:
            headings.add(line.rstrip("# "))
    return [heading for heading in required if heading not in headings]


def required_sections(items: list[Token], index: int) -> tuple[str, ...]:
    """Find the required headings for a public function, or skip other items."""
    token = items[index]
    if token.kind != "code" or token.text != "pub":
        return ()
    function = index + 1
    while function < len(items) and items[function].text in {"const", "async", "unsafe"}:
        function += 1
    if function >= len(items) or items[function].text != "fn":
        return ()
    # Skip parameters before examining the return type (which may span lines).
    params = function + 1
    while params < len(items) and items[params].text != "(":
        params += 1
    end = close(items, params) + 1
    signature = []
    while end < len(items) and items[end].text not in {"{", ";", "where"}:
        signature.append(items[end].text)
        end += 1
    return HEADINGS + (("# Errors",) if "Result" in signature else ())


def macro_doc_literals(
    items: list[Token], macros: list[tuple[str, int, int]], index: int
) -> list[Token]:
    """Collect literal docs at calls to the macro containing a function."""
    owner = next((m for m in macros if m[1] < index < m[2]), None)
    literals = []
    if owner:
        for call, candidate in enumerate(items[:-2]):
            if (
                candidate.text == owner[0]
                and items[call + 1].text == "!"
                and not owner[1] <= call <= owner[2]
            ):
                last = close(items, call + 2)
                literals.extend(t for t in items[call + 2 : last] if t.kind == "string")
    return literals


def failures(source: str) -> list[tuple[int, list[str]]]:
    """Return missing sections for public functions and accessor macro docs."""
    items = tokens(source)
    macros = [
        (items[index + 2].text, index + 3, close(items, index + 3))
        for index, token in enumerate(items[:-3])
        if token.text == "macro_rules" and items[index + 1].text == "!"
    ]
    faults = []
    for index, token in enumerate(items):
        required = required_sections(items, index)
        if not required:
            continue
        doc, dynamic = documentation(items, index)
        if not dynamic:
            missing = missing_sections(doc, required)
            if missing:
                faults.append((token.offset, missing))
            continue
        # A doc metavariable is checked through every literal at its macro calls.
        literals = macro_doc_literals(items, macros, index)
        if not literals:
            faults.append((token.offset, list(required)))
        for literal in literals:
            missing = missing_sections(doc + "\n" + literal.text, required)
            if missing:
                faults.append((literal.offset, missing))
    return sorted(faults)


def main() -> int:
    """Print stable path:line diagnostics and return a failing exit status."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
    paths = sorted((root / "src").rglob("*.rs"))
    if not paths:
        print(f"{root / 'src'}: no Rust sources found")
        return 1
    count = 0
    for path in paths:
        source = path.read_text(encoding="utf-8")
        for offset, missing in failures(source):
            line = source.count("\n", 0, offset) + 1
            print(f"{path.relative_to(root)}:{line}: missing {', '.join(missing)}")
            count += 1
    return int(count != 0)


if __name__ == "__main__":
    sys.exit(main())
