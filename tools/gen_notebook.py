# Copyright (c) 2026 Kevin J. Rice
"""Generate the executed first-steps notebook using only the Python standard library.

Paragraphs between Python fences form Markdown cells. Each Python fence forms a
code cell. Cell ids depend on source text, not output or the local environment.
Only stdout and the repr of a non-None final expression are stored. A notebook
picture is optional in Jupyter; the plain runner disables matplotlib imports so
no backend, display hook, image or environment-dependent output is stored.
"""

import argparse
import ast
import builtins
import contextlib
import hashlib
import io
import json
import sys
from collections.abc import Mapping, Sequence
from pathlib import Path
from types import FunctionType, ModuleType
from typing import Any
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks/first_steps.md"
NOTEBOOK = ROOT / "notebooks/first_steps.ipynb"


def cells(text: str) -> list[tuple[str, str]]:
    """Split ordinary paragraphs and Python fences, rejecting incomplete fences."""
    result = []
    lines = []
    code = False
    for line in text.splitlines(keepends=True):
        if line.rstrip() == ("```" if code else "```python"):
            if lines and "".join(lines).strip():
                result.append(("code" if code else "markdown", "".join(lines).strip() + "\n"))
            lines = []
            code = not code
        else:
            lines.append(line)
    if code:
        message = "unclosed Python fence"
        raise ValueError(message)
    if lines and "".join(lines).strip():
        result.append(("markdown", "".join(lines).strip() + "\n"))
    return result


def execute(source: str, namespace: dict[str, Any], filename: str) -> list[dict[str, Any]]:
    """Execute one trusted repository cell, returning stdout then its last value."""
    source = "".join(line for line in source.splitlines(keepends=True) if not line.startswith("%"))
    tree = ast.parse(source, filename=filename)
    last_statement = tree.body[-1] if tree.body else None
    expression = last_statement if isinstance(last_statement, ast.Expr) else None
    if expression is not None:
        tree.body.pop()
    output = io.StringIO()
    original_import = builtins.__import__

    def plain_import(
        name: str,
        global_namespace: dict[str, Any] | None = None,
        local_namespace: Mapping[str, object] | None = None,
        fromlist: Sequence[str] = (),
        level: int = 0,
    ) -> ModuleType:
        if name == "matplotlib" or name.startswith("matplotlib."):
            message = "optional notebook picture is disabled in the plain runner"
            raise ImportError(message)
        return original_import(name, global_namespace, local_namespace, fromlist, level)

    with patch("builtins.__import__", plain_import), contextlib.redirect_stdout(output):
        FunctionType(compile(tree, filename, "exec"), namespace)()
        value = None
        if expression is not None:
            value = FunctionType(
                compile(ast.Expression(expression.value), filename, "eval"), namespace
            )()
        # A final function call can print as well as return a value.
        printed = output.getvalue()
    outputs = []
    if printed:
        outputs.append(
            {"output_type": "stream", "name": "stdout", "text": printed.splitlines(keepends=True)}
        )
    if value is not None:
        outputs.append(
            {
                "output_type": "execute_result",
                "metadata": {},
                "data": {"text/plain": [repr(value)]},
            }
        )
    return outputs


def build(text: str) -> dict[str, Any]:
    """Execute cells in one namespace and create an nbformat 4.5 document."""
    namespace = {"__name__": "__main__"}
    result = []
    count = 0
    for index, (kind, source) in enumerate(cells(text), 1):
        digest = hashlib.sha256(source.encode()).hexdigest()[:10]
        cell_id = f"cell-{index:02d}-{digest}"
        cell = {
            "cell_type": kind,
            "id": cell_id,
            "metadata": {},
            "source": source.splitlines(keepends=True),
        }
        if kind == "code":
            count += 1
            outputs = execute(source, namespace, cell_id)
            for output in outputs:
                if output["output_type"] == "execute_result":
                    output["execution_count"] = count
            cell.update(execution_count=count, outputs=outputs)
        result.append(cell)
    return {
        "cells": result,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }


def render() -> bytes:
    """Return deterministic UTF-8 JSON bytes, including executed text outputs."""
    return (
        json.dumps(build(SOURCE.read_text(encoding="utf-8")), ensure_ascii=False, indent=1) + "\n"
    ).encode()


def main() -> int:
    """Write the notebook or fail if its committed bytes are stale."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    content = render()
    if args.check:
        if not NOTEBOOK.is_file() or NOTEBOOK.read_bytes() != content:
            print("gen_notebook: notebooks/first_steps.ipynb is stale", file=sys.stderr)
            return 1
        print("gen_notebook: bytes match")
    else:
        NOTEBOOK.write_bytes(content)
    return 0


if __name__ == "__main__":
    sys.exit(main())
